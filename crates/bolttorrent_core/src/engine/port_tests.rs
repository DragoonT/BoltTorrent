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
