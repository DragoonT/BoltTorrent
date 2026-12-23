//! What a server does for itself where an init system or a desktop does it for other programs: it is
//! the first process of a container, and runs for users who have no home.

#[cfg(target_os = "linux")]
use std::{mem::zeroed, ptr::null_mut};

/// The rights new files are made without: `022` is what most systems have, `002` lets the group
/// change them too.
pub fn set_umask(mode: u32) {
    // SAFETY: only sets a number of this process.
    unsafe { libc::umask(mode as libc::mode_t) };
}

/// glibc gives every thread a heap of its own, up to eight for each processor, and what one thread has given back another
/// does not use. With 1000 torrents that was 164 MB instead of 95 on a computer with 32 processors. Called before there
/// are other threads.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub fn keep_memory_together() {
    // SAFETY: only sets a number of the allocator.
    unsafe { libc::mallopt(libc::M_ARENA_MAX, 2) };
}

/// The first process of a container (PID 1) has two duties, and the kernel drops every signal it
/// does not answer itself: it passes signals on, and it buries what other programs leave behind (the
/// user's own, run when a download is done). So the server starts itself once more: that one goes on
/// from here, this one does the duties and ends as the server ended. Anywhere else nothing happens.
/// Called while the program has one thread.
#[cfg(target_os = "linux")]
pub fn stand_behind_if_first() {
    if std::process::id() == 1 {
        stand_behind();
    }
}

#[cfg(target_os = "linux")]
fn stand_behind() {
    // SAFETY: plain calls on values of this function; no other thread is there to be lost in `fork`.
    unsafe {
        let mut all: libc::sigset_t = zeroed();
        let mut before: libc::sigset_t = zeroed();
        libc::sigfillset(&raw mut all);
        // From before the fork: a signal between the two waits instead of being lost.
        libc::sigprocmask(libc::SIG_SETMASK, &raw const all, &raw mut before);
        let server = libc::fork();
        if server > 0 {
            std::process::exit(keep_house(server, &all));
        }
        // The server, or no second process could be made: then this one goes on alone.
        libc::sigprocmask(libc::SIG_SETMASK, &raw const before, null_mut());
    }
}

/// Until `server` has ended; its exit code.
#[cfg(target_os = "linux")]
fn keep_house(server: libc::pid_t, all: &libc::sigset_t) -> i32 {
    loop {
        // SAFETY: both live through the calls, and every signal of `all` is blocked.
        let (signal, info) = unsafe {
            let mut info: libc::siginfo_t = zeroed();
            (libc::sigwaitinfo(all, &raw mut info), info)
        };
        if signal == libc::SIGCHLD {
            loop {
                let mut how = 0;
                // SAFETY: `how` lives through the call.
                let ended = unsafe { libc::waitpid(-1, &raw mut how, libc::WNOHANG) };
                if ended <= 0 {
                    break;
                }
                if ended == server {
                    return if libc::WIFEXITED(how) {
                        libc::WEXITSTATUS(how)
                    } else {
                        128 + libc::WTERMSIG(how)
                    };
                }
            }
        } else if signal > 0 && info.si_code != libc::SI_KERNEL {
            // One of the kernel is a key in the terminal (Ctrl+C), and the server has it already.
            // SAFETY: the server is not buried yet, so the number is still its own.
            unsafe { libc::kill(server, signal) };
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::{
        io::{BufRead as _, BufReader},
        process::{Command, Stdio},
        time::{Duration, Instant},
    };

    use super::*;

    /// Not a test of its own: the program the others start, a PID 1 in all but the number.
    #[test]
    fn helper() {
        let Some(script) = std::env::var_os("BT_TEST_INIT") else {
            return;
        };
        // SAFETY: the process made here has one thread, as the server has at its start; the harness
        // around this test only waits for it.
        unsafe {
            let first = libc::fork();
            if first > 0 {
                let mut how = 0;
                libc::waitpid(first, &raw mut how, 0);
                std::process::exit(libc::WEXITSTATUS(how));
            }
            // As in a container, what loses its parent comes to this process.
            libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1);
        }
        println!("\nfirst {}", std::process::id());
        stand_behind();
        let e = std::os::unix::process::CommandExt::exec(Command::new("/bin/sh").arg("-c").arg(script));
        panic!("{e}");
    }

    fn init(script: &str) -> Command {
        let mut cmd = Command::new(std::env::current_exe().unwrap());
        cmd.args(["--exact", "server_mode::unix::tests::helper", "--nocapture", "--test-threads=1"])
            .env("BT_TEST_INIT", script)
            .stdin(Stdio::null())
            .stdout(Stdio::piped());
        cmd
    }

    #[test]
    fn the_first_process_ends_as_the_server_did() {
        assert_eq!(init("exit 7").output().unwrap().status.code(), Some(7));
        assert_eq!(init("kill -9 $$").output().unwrap().status.code(), Some(128 + 9));
    }

    #[test]
    fn signals_reach_the_server_and_orphans_are_buried() {
        // `( … & )` leaves a program without a parent, and it ends at once.
        let script = "trap 'echo bye; exit 3' TERM; (sh -c 'echo orphan $$' &); \
                      echo server $$; while :; do sleep 0.05; done";
        let mut run = init(script).spawn().unwrap();
        let mut lines = BufReader::new(run.stdout.take().unwrap()).lines().map_while(Result::ok);
        let (mut first, mut orphan, mut server) = (None, None, None);
        while first.is_none() || orphan.is_none() || server.is_none() {
            let line = lines.next().expect("it runs");
            if let Some((who, pid)) = line.split_once(' ')
                && let Ok(pid) = pid.parse::<libc::pid_t>()
            {
                match who {
                    "first" => first = Some(pid),
                    "orphan" => orphan = Some(pid),
                    "server" => server = Some(pid),
                    _ => {}
                }
            }
        }
        assert_ne!(first, server);
        let there = std::path::Path::new("/proc").join(orphan.unwrap().to_string());
        let until = Instant::now() + Duration::from_secs(10);
        while there.exists() {
            assert!(Instant::now() < until, "a zombie is left");
            std::thread::sleep(Duration::from_millis(20));
        }
        // SAFETY: that process is there until the script ends.
        unsafe { libc::kill(first.unwrap(), libc::SIGTERM) };
        assert!(lines.any(|l| l == "bye"), "the server heard it");
        assert_eq!(run.wait().unwrap().code(), Some(3));
    }
}
