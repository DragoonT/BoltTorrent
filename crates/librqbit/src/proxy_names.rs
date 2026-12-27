//! BoltTorrent (issue #132): the addresses of a SOCKS5 proxy that is given by its name.
//!
//! Every connection to a peer goes to the same proxy, so its name is asked once and kept for some
//! minutes: nobody tells us how long an answer holds. One question at a time, and whoever comes
//! meanwhile takes its answer. A proxy that does not answer may have moved: then the name is asked
//! before its time, though not by each of the hundred connections that fail together.

use std::{net::IpAddr, time::Duration};

use anyhow::Context;
use parking_lot::Mutex;
use tokio::time::Instant;
use tracing::debug;

const KEEP: Duration = Duration::from_secs(5 * 60);
/// After a connection that failed, or a question that had no answer.
const ASK_AGAIN: Duration = Duration::from_secs(10);

#[derive(Debug, Default)]
pub(crate) struct ProxyNames {
    known: Mutex<Known>,
    /// Held by the one who asks.
    asking: tokio::sync::Mutex<()>,
}

#[derive(Debug, Default)]
struct Known {
    ips: Vec<IpAddr>,
    /// Those of them that did not answer, the last one at the end: they are tried after the others.
    failed: Vec<IpAddr>,
    asked: Option<Instant>,
    until: Option<Instant>,
    /// How many questions have ended.
    questions: u64,
    /// What the last question ended with, when nothing is known from an earlier one either.
    error: String,
}

impl Known {
    fn holds(&self) -> bool {
        self.until.is_some_and(|until| Instant::now() < until)
    }

    fn answer(&self) -> anyhow::Result<Vec<IpAddr>> {
        if self.ips.is_empty() {
            anyhow::bail!("{}", self.error);
        }
        let mut ips = self.ips.clone();
        ips.sort_by_key(|ip| self.failed.iter().position(|f| f == ip).map_or(0, |at| at + 1));
        Ok(ips)
    }
}

impl ProxyNames {
    /// Connects to the proxy at `host`: `ask` finds the addresses of a name, `to` connects to one.
    pub(crate) async fn connect<S, A, C>(
        &self,
        host: &str,
        ask: impl Fn() -> A,
        to: impl Fn(IpAddr) -> C,
    ) -> anyhow::Result<S>
    where
        A: Future<Output = anyhow::Result<Vec<IpAddr>>>,
        C: Future<Output = anyhow::Result<S>>,
    {
        if let Ok(ip) = host.parse() {
            return to(ip).await;
        }
        let mut tried = Vec::new();
        let mut last_err = None;
        // The second time with the answer to a new question, if it is time for one.
        for _ in 0..2 {
            let ips = match self.addresses(&ask).await {
                Ok(ips) => ips,
                Err(e) => return Err(last_err.unwrap_or(e)),
            };
            for ip in ips {
                if tried.contains(&ip) {
                    continue;
                }
                tried.push(ip);
                // Whoever waits for the peer may give up before the proxy's address does.
                let attempt = Attempt { names: self, ip, works: false };
                match to(ip).await {
                    Ok(stream) => {
                        attempt.works();
                        return Ok(stream);
                    }
                    Err(e) => last_err = Some(e),
                }
            }
        }
        Err(last_err.context("no addresses to connect to")?).context("error connecting to the proxy")
    }

    async fn addresses<A>(&self, ask: &impl Fn() -> A) -> anyhow::Result<Vec<IpAddr>>
    where
        A: Future<Output = anyhow::Result<Vec<IpAddr>>>,
    {
        let questions = {
            let known = self.known.lock();
            if known.holds() {
                return known.answer();
            }
            known.questions
        };
        let _one = self.asking.lock().await;
        {
            let known = self.known.lock();
            if known.questions != questions {
                return known.answer();
            }
        }
        let answer = ask().await;
        let mut known = self.known.lock();
        let now = Instant::now();
        (known.questions, known.asked) = (questions + 1, Some(now));
        match answer {
            Ok(ips) if !ips.is_empty() => {
                known.failed.retain(|ip| ips.contains(ip));
                (known.ips, known.until) = (ips, Some(now + KEEP));
            }
            no => {
                known.error = no.err().map_or_else(|| "no addresses to connect to".to_owned(), |e| format!("{e:#}"));
                // The addresses of before are better than none.
                known.until = (!known.ips.is_empty()).then_some(now + ASK_AGAIN);
                debug!("the proxy's name was not found: {}", known.error);
            }
        }
        known.answer()
    }
}

/// A connection to one address of the proxy that is being made. Let go of before it `works`, it failed.
struct Attempt<'a> {
    names: &'a ProxyNames,
    ip: IpAddr,
    works: bool,
}

impl Attempt<'_> {
    fn works(mut self) {
        self.works = true;
    }
}

impl Drop for Attempt<'_> {
    fn drop(&mut self) {
        let mut known = self.names.known.lock();
        known.failed.retain(|ip| *ip != self.ip);
        if !self.works {
            known.failed.push(self.ip);
            let soon = known.asked.map(|asked| asked + ASK_AGAIN);
            known.until = known.until.min(soon);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    const OLD: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 1));
    const NEW: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 2));

    /// A name whose addresses can change, and the ones of them where the proxy is.
    #[derive(Default)]
    struct World {
        names: ProxyNames,
        dns: Mutex<Option<Vec<IpAddr>>>,
        proxy: Mutex<Vec<IpAddr>>,
        questions: AtomicUsize,
        calls: Mutex<Vec<IpAddr>>,
    }

    impl World {
        fn new(dns: &[IpAddr], proxy: &[IpAddr]) -> Self {
            let world = Self::default();
            world.is_now(Some(dns), proxy);
            world
        }

        fn is_now(&self, dns: Option<&[IpAddr]>, proxy: &[IpAddr]) {
            (*self.dns.lock(), *self.proxy.lock()) = (dns.map(<[_]>::to_vec), proxy.to_vec());
        }

        async fn connect(&self) -> anyhow::Result<IpAddr> {
            let ask = || async {
                self.questions.fetch_add(1, SeqCst);
                tokio::time::sleep(Duration::from_millis(50)).await;
                self.dns.lock().clone().context("the DNS is silent")
            };
            let to = |ip| async move {
                self.calls.lock().push(ip);
                // An address nobody is at does not refuse: it is silent.
                if !self.proxy.lock().contains(&ip) {
                    tokio::time::sleep(Duration::from_secs(60)).await;
                    anyhow::bail!("{ip} does not answer");
                }
                Ok(ip)
            };
            self.names.connect("proxy.test", ask, to).await
        }

        /// As a peer's connection is made: with a limit.
        async fn as_a_peer(&self) -> Option<IpAddr> {
            tokio::time::timeout(Duration::from_secs(8), self.connect()).await.ok()?.ok()
        }

        fn asked(&self) -> usize {
            self.questions.load(SeqCst)
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_hundred_connections_ask_once() {
        let world = World::new(&[OLD], &[OLD]);
        let all = futures::future::join_all((0..100).map(|_| world.connect())).await;
        assert!(all.into_iter().all(|to| to.unwrap() == OLD));
        world.connect().await.unwrap();
        assert_eq!(world.asked(), 1);
        tokio::time::advance(KEEP).await;
        world.connect().await.unwrap();
        assert_eq!(world.asked(), 2, "an answer does not hold for ever");
    }

    /// The old address is silent for longer than a peer is waited for: the peers that give up are
    /// what tells that the proxy has moved.
    #[tokio::test(start_paused = true)]
    async fn a_proxy_that_moved_is_found_again() {
        let world = World::new(&[OLD], &[OLD]);
        world.connect().await.unwrap();
        tokio::time::advance(ASK_AGAIN).await;
        world.is_now(Some(&[NEW]), &[NEW]);
        let lost = futures::future::join_all((0..100).map(|_| world.as_a_peer())).await;
        assert!(lost.iter().all(Option::is_none));
        assert_eq!(world.as_a_peer().await, Some(NEW));
        assert_eq!(world.asked(), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn its_other_address_is_tried_and_stays_first() {
        let world = World::new(&[OLD, NEW], &[NEW]);
        assert_eq!(world.connect().await.unwrap(), NEW);
        world.calls.lock().clear();
        for _ in 0..3 {
            tokio::time::advance(ASK_AGAIN).await;
            assert_eq!(world.connect().await.unwrap(), NEW);
        }
        assert_eq!(*world.calls.lock(), [NEW; 3], "the silent one is not tried first each time");
        assert_eq!(world.asked(), 2, "once more after the failure");
    }

    #[tokio::test(start_paused = true)]
    async fn a_silent_dns_takes_nothing_away() {
        let world = World::new(&[OLD], &[OLD]);
        world.connect().await.unwrap();
        world.is_now(None, &[OLD]);
        tokio::time::advance(KEEP).await;
        assert_eq!(world.connect().await.unwrap(), OLD);
        assert_eq!(world.connect().await.unwrap(), OLD);
        assert_eq!(world.asked(), 2);

        // Nothing known at all: said to everybody who waited, and asked again by the next.
        let world = World::default();
        let all = futures::future::join_all((0..100).map(|_| world.connect())).await;
        assert!(all.iter().all(|r| r.as_ref().unwrap_err().to_string().contains("the DNS is silent")));
        assert_eq!(world.asked(), 1);
        world.is_now(Some(&[OLD]), &[OLD]);
        assert_eq!(world.connect().await.unwrap(), OLD);
    }

    /// The proxy is away: it is not asked for by each connection.
    #[tokio::test(start_paused = true)]
    async fn a_proxy_that_is_away_is_not_looked_up_all_the_time() {
        let world = World::new(&[OLD], &[]);
        for _ in 0..10 {
            assert_eq!(world.as_a_peer().await, None);
        }
        assert!(world.asked() <= 1 + 80 / 10, "{} questions in 80 s", world.asked());
        let before = world.asked();
        let _ = futures::future::join_all((0..100).map(|_| world.as_a_peer())).await;
        assert!(world.asked() <= before + 1);
    }
}
