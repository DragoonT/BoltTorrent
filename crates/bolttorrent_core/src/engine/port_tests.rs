//! Issue #69: a session that starts again listens on the port it had.

use super::*;

/// Intake alone, with uTP: TCP and UDP on one port.
async fn intake(root: &Path) -> Engine {
    let engine = offline(root);
    {
        let mut store = engine.shared.store.lock();
        let s = &mut store.settings;
        (s.intake_dht, s.intake_lsd, s.intake_upnp, s.intake_utp) = (false, false, false, true);
    }
    engine.shared.start_intake().await;
    engine
}

fn port(engine: &Engine) -> u16 {
    match engine.shared.view.lock().intake_link {
        IntakeLink::Up { listen_port: Some(port) } => port,
        ref other => panic!("Intake is not listening: {other:?}"),
    }
}

/// A tracker that does not answer, a list that is still loading: work under way keeps the session
/// that is over, and it must not keep its port.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_port_is_not_lost_while_somebody_still_has_the_old_session() {
    let dir = tempfile::tempdir().unwrap();
    let engine = intake(dir.path()).await;
    let had = port(&engine);
    let old = engine.shared.session(Kind::Intake).unwrap();
    engine.shared.restart_session(Kind::Intake, "a test").await;
    assert_eq!(port(&engine), had);
    assert_eq!(engine.shared.store.lock().settings.intake_port_lost, None);
    drop(old);
    engine.shutdown().await;
}

/// An address that is not of this computer fits no port: that is said, not that the ports are taken.
#[test]
fn a_search_for_a_port_tells_why_there_is_none() {
    let nobodys = Ipv4Addr::new(192, 0, 2, 77).into();
    let e = super::sessions::port_free_for_tcp_and_udp(nobodys, &[]).unwrap_err();
    assert!(e.to_string().contains("on any port"), "{e:#}");
    assert!(e.chain().any(|c| c.is::<std::io::Error>()), "{e:#}");
}

/// Issue #117: a kernel without IPv6 (`ipv6.disable=1`), as a filter of this thread's system calls
/// makes it. The threads of the runtime begin here and have it too; other tests do not.
#[cfg(target_os = "linux")]
#[test]
fn downloads_start_on_a_system_without_ipv6() {
    fn no_ipv6() {
        const fn rule(code: u32, jt: u8, jf: u8, k: u32) -> libc::sock_filter {
            libc::sock_filter { code: code as u16, jt, jf, k }
        }
        let (load, equal, answer) = (
            libc::BPF_LD | libc::BPF_W | libc::BPF_ABS,
            libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K,
            libc::BPF_RET | libc::BPF_K,
        );
        let mut rules = [
            rule(load, 0, 0, 0), // the call's number
            rule(equal, 0, 3, libc::SYS_socket as u32),
            rule(load, 0, 0, 16), // its first argument
            rule(equal, 0, 1, libc::AF_INET6 as u32),
            rule(answer, 0, 0, libc::SECCOMP_RET_ERRNO | libc::EAFNOSUPPORT as u32),
            rule(answer, 0, 0, libc::SECCOMP_RET_ALLOW),
        ];
        let program = libc::sock_fprog { len: rules.len() as u16, filter: rules.as_mut_ptr() };
        // SAFETY: `program` and its rules outlive the calls, which change this thread alone.
        unsafe {
            assert_eq!(libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0), 0);
            assert_eq!(libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &raw const program), 0);
        }
    }
    let computer = std::thread::spawn(|| {
        no_ipv6();
        assert!(std::net::UdpSocket::bind("[::]:0").is_err());
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
        runtime.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let engine = intake(dir.path()).await;
            let there = SocketAddr::from((Ipv4Addr::LOCALHOST, port(&engine)));
            tokio::net::TcpStream::connect(there).await.unwrap();
            engine.shutdown().await;
        });
    });
    computer.join().unwrap();
}
