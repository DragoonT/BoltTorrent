//! One site is asked politely (issue #134): at most two feeds of it at a time, with a pause between their starts, and no
//! more while it says that it has had enough. Other sites are asked beside it.

use tokio::time::Instant;

use super::*;
use crate::feed::Failure;

/// Feeds of one site that are read at the same time.
const AT_ONCE: usize = 2;

/// The seconds between two feeds of one site, as in qBittorrent.
pub const DEFAULT_FETCH_DELAY: u32 = 2;

/// The longest such pause.
pub const MAX_FETCH_DELAY: u32 = 60;

/// How often a feed is asked in one round while its site answers that it is busy.
const TRIES: u32 = 3;

/// What a busy site gets that does not say how long to wait.
const BUSY_WAIT: Duration = Duration::from_secs(60);

/// A round waits for busy sites no longer than this after its start, so that "check all" ends.
pub(super) const ROUND_WAIT: Duration = Duration::from_secs(10 * 60);

#[derive(Default)]
struct Site {
    /// Feeds of it being read.
    open: usize,
    /// When the next may start.
    next: Option<Instant>,
    /// Until when it wants to be left alone, and what it said.
    closed: Option<(Instant, Failure)>,
    /// Feeds a person asked for one by one: they go before those of a round.
    by_hand: usize,
}

/// Whom a feed is asked of.
#[derive(Clone, Default)]
pub(super) struct Host {
    name: String,
    /// It hands on what others say, as Jackett and Prowlarr do: each feed of it is another site, and one that has had
    /// enough says nothing of the rest.
    of_many: bool,
}

impl Host {
    pub fn of(address: &str) -> Self {
        let name = host(address).to_lowercase();
        let Ok(url) = url::Url::parse(address) else { return Self { name, of_many: false } };
        let at_home = match url.host() {
            Some(url::Host::Ipv4(ip)) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
            Some(url::Host::Ipv6(ip)) => ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local(),
            // "localhost", or the name of a container.
            Some(url::Host::Domain(name)) => !name.contains('.'),
            None => false,
        };
        // Behind a name of their own they are told by the way they are asked (Torznab).
        let path = url.path().to_lowercase();
        let torznab = path.contains("/torznab") || path.ends_with("/api") && url.query_pairs().any(|(k, _)| k == "t");
        Self { name, of_many: at_home || torznab }
    }
}

/// The sites being asked, by host.
#[derive(Default)]
pub(super) struct Sites {
    all: Mutex<HashMap<String, Site>>,
    freed: Notify,
}

/// How a feed is asked for.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Asked {
    /// By itself or with all the others: it waits while its site is busy.
    Round,
    /// Alone, by a person who waits for the answer: whatever it is, it comes back at once.
    Alone,
}

/// A feed of the site is being read.
struct Turn<'a>(&'a Sites, &'a str);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.with(self.1, |s| s.open -= 1);
        self.0.freed.notify_waiters();
    }
}

/// Somebody waits for a feed of the site.
struct ByHand<'a>(&'a Sites, &'a str);

impl Drop for ByHand<'_> {
    fn drop(&mut self) {
        self.0.with(self.1, |s| s.by_hand -= 1);
        self.0.freed.notify_waiters();
    }
}

impl Sites {
    fn with<R>(&self, host: &str, f: impl FnOnce(&mut Site) -> R) -> R {
        f(self.all.lock().entry(host.to_owned()).or_default())
    }

    /// Waits for a place among the site's requests; what the site said when it is closed beyond `end`.
    async fn turn<'a>(&'a self, host: &'a str, asked: Asked, pause: Duration, end: Instant) -> Result<Turn<'a>, Failure> {
        let _first = (asked == Asked::Alone).then(|| {
            self.with(host, |s| s.by_hand += 1);
            ByHand(self, host)
        });
        loop {
            let mut freed = std::pin::pin!(self.freed.notified());
            freed.as_mut().enable();
            // None: a place has to become free first.
            let from = self.with(host, |s| {
                let now = Instant::now();
                s.closed.take_if(|(until, _)| *until <= now);
                let closed = s.closed.as_ref().filter(|_| asked == Asked::Round);
                if let Some((until, said)) = closed.filter(|(until, _)| *until > end) {
                    return Err(said.after(*until - now));
                }
                if s.open >= AT_ONCE || (asked == Asked::Round && s.by_hand > 0) {
                    return Ok(None);
                }
                let from = closed.map(|c| c.0).max(s.next).filter(|at| *at > now);
                if from.is_none() {
                    s.open += 1;
                    s.next = Some(now + pause);
                }
                Ok(Some(from))
            })?;
            match from {
                Some(None) => return Ok(Turn(self, host)),
                Some(Some(at)) => tokio::select! {
                    () = freed => {}
                    () = tokio::time::sleep_until(at) => {}
                },
                None => freed.await,
            }
        }
    }

    fn close(&self, host: &str, until: Instant, said: &Failure) {
        self.with(host, |s| {
            if s.closed.as_ref().is_none_or(|(before, _)| *before < until) {
                s.closed = Some((until, said.clone()));
            }
        });
    }

    /// Reads a feed of `host` with `read` when its turn comes. A site that is busy is asked again after the time it
    /// names, in the same round, if that is before `end`.
    pub(super) async fn read<T, Fut: Future<Output = anyhow::Result<T>>>(
        &self,
        host: &Host,
        asked: Asked,
        pause: Duration,
        end: Instant,
        read: impl Fn() -> Fut,
    ) -> anyhow::Result<T> {
        let Host { name: host, of_many } = host;
        let mut tries = 0;
        loop {
            let turn = self.turn(host, asked, pause, end).await?;
            let result = read().await;
            tries += 1;
            let Err(e) = result else { return result };
            let Some(said) = Failure::of(&e).filter(|f| f.busy) else { return Err(e) };
            let until = Instant::now() + said.wait.unwrap_or(BUSY_WAIT);
            // One feed in trouble (a 503 for one page) is not the whole site.
            if !of_many && (said.all || said.wait.is_some()) {
                self.close(host, until, said);
            }
            drop(turn);
            if asked == Asked::Alone || tries >= TRIES || until > end {
                return Err(e);
            }
            tokio::time::sleep_until(until).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{LazyLock, atomic::{AtomicUsize, Ordering::SeqCst}};

    const PAUSE: Duration = Duration::from_millis(5);

    fn busy(wait: Option<Duration>) -> anyhow::Error {
        Failure::busy_for_tests(wait).into()
    }

    static A: LazyLock<Host> = LazyLock::new(|| Host { name: "a".to_owned(), of_many: false });
    static B: LazyLock<Host> = LazyLock::new(|| Host { name: "b".to_owned(), of_many: false });

    #[test]
    fn who_hands_on_what_others_say() {
        for (address, of_many) in [
            ("http://127.0.0.1:9117/api/v2.0/indexers/one/results/torznab/?apikey=x&t=search", true),
            ("http://192.168.1.5:9696/3/api?apikey=x&t=search&q=", true),
            ("http://[::1]:9117/feed", true),
            ("http://prowlarr:9696/3/api?t=search", true),
            ("https://jackett.example.org/api/v2.0/indexers/one/results/torznab/api?t=search", true),
            ("https://home.example.org/prowlarr/3/api?apikey=x&t=search", true),
            ("https://tracker.example.org/rss.php?t=movies", false),
            ("https://example.org/api?q=1", false),
            ("https://8.8.8.8/feed", false),
            ("not an address", false),
        ] {
            assert_eq!(Host::of(address).of_many, of_many, "{address}");
        }
        assert_eq!(Host::of("https://User@Example.org:81/x").name, "example.org:81");
    }

    /// One indexer over its limit for an hour, and nine others of the same Jackett.
    #[tokio::test]
    async fn one_of_many_that_is_busy_holds_up_nobody_else() {
        let (sites, end) = (Sites::default(), Instant::now() + ROUND_WAIT);
        let jackett = Host::of("http://127.0.0.1:9117/torznab");
        let (sites, jackett) = (&sites, &jackett);
        let all = futures::future::join_all((0..10).map(|n| {
            let ask = move || async move { if n == 0 { Err(busy(Some(Duration::from_secs(3600)))) } else { Ok(n) } };
            sites.read(jackett, Asked::Round, PAUSE, end, ask)
        }))
        .await;
        assert_eq!(all.iter().filter(|r| r.is_ok()).count(), 9);
        assert!(Failure::of(all[0].as_ref().unwrap_err()).unwrap().wait.is_some(), "it waits by itself");
    }

    #[tokio::test]
    async fn two_of_a_site_at_a_time_and_other_sites_beside_it() {
        let sites = Sites::default();
        let begun = Instant::now();
        let end = begun + ROUND_WAIT;
        let (open, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let starts = Mutex::new(Vec::new());
        let slow = || async {
            starts.lock().push(Instant::now());
            most.fetch_max(open.fetch_add(1, SeqCst) + 1, SeqCst);
            tokio::time::sleep(PAUSE * 6).await;
            open.fetch_sub(1, SeqCst);
            Ok(())
        };
        let many = futures::future::join_all((0..12).map(|_| sites.read(&A, Asked::Round, PAUSE, end, slow)));
        let other = async {
            tokio::time::sleep(PAUSE).await;
            sites.read(&B, Asked::Round, PAUSE, end, || async { Ok(open.load(SeqCst)) }).await.unwrap()
        };
        let (all, beside) = tokio::join!(many, other);
        assert!(all.iter().all(Result::is_ok) && beside > 0);
        assert_eq!(most.load(SeqCst), 2);
        let starts = starts.lock();
        assert_eq!(starts.len(), 12);
        assert!((0..12).all(|n| starts[n as usize] - begun >= PAUSE * n), "{starts:?}");
    }

    #[tokio::test]
    async fn a_feed_asked_for_alone_goes_before_a_round_and_does_not_wait_for_a_busy_site() {
        let sites = Sites::default();
        let end = Instant::now() + ROUND_WAIT;
        let order = Mutex::new(Vec::new());
        let (sites, order) = (&sites, &order);
        let ask = |n: usize, asked| {
            sites.read(&A, asked, PAUSE, end, move || async move {
                order.lock().push(n);
                tokio::time::sleep(PAUSE * 4).await;
                Ok(())
            })
        };
        let round = futures::future::join_all((0..8).map(|n| ask(n, Asked::Round)));
        // The first of the round has its turn; then the one asked for alone comes, behind the seven others.
        let (_, r) = tokio::join!(round, ask(99, Asked::Alone));
        r.unwrap();
        assert_eq!(order.lock()[..2], [0, 99]);
        assert_eq!(order.lock().len(), 9);

        sites.close("a", Instant::now() + Duration::from_secs(300), &Failure::of(&busy(None)).unwrap().clone());
        let asked = AtomicUsize::new(0);
        let refuse = || async {
            asked.fetch_add(1, SeqCst);
            Err::<(), _>(busy(None))
        };
        assert!(sites.read(&A, Asked::Alone, PAUSE, end, refuse).await.is_err());
        assert_eq!(asked.load(SeqCst), 1);
    }

    #[tokio::test]
    async fn a_busy_site_is_left_alone_for_the_time_it_names() {
        let sites = Sites::default();
        let end = Instant::now() + ROUND_WAIT;
        let wait = Duration::from_millis(120);
        let asked = Mutex::new(Vec::new());
        let once = || async {
            let mut a = asked.lock();
            a.push(Instant::now());
            if a.len() == 1 { Err(busy(Some(wait))) } else { Ok(()) }
        };
        let all = futures::future::join_all((0..4).map(|_| sites.read(&A, Asked::Round, PAUSE * 4, end, once))).await;
        assert!(all.iter().all(Result::is_ok), "the refused one was asked again in the same round");
        let asked = std::mem::take(&mut *asked.lock());
        assert_eq!(asked.len(), 5);
        assert!(asked[1] - asked[0] >= wait, "{asked:?}");

        // Longer than a round lasts: nobody asks, each says what the site said, and for how long.
        let long = Duration::from_secs(3600);
        let n = AtomicUsize::new(0);
        let refuse = || async {
            n.fetch_add(1, SeqCst);
            Err::<(), _>(busy(Some(long)))
        };
        let all = futures::future::join_all((0..4).map(|_| sites.read(&B, Asked::Round, PAUSE, end, refuse))).await;
        assert_eq!(n.load(SeqCst), 1);
        for e in all.into_iter().map(Result::unwrap_err) {
            assert!(Failure::of(&e).unwrap().wait.unwrap() > long / 2, "{e:#}");
        }
    }

    #[tokio::test]
    async fn a_site_that_never_has_time_does_not_hold_a_round_for_ever() {
        let sites = Sites::default();
        let n = AtomicUsize::new(0);
        let refuse = || async {
            n.fetch_add(1, SeqCst);
            Err::<(), _>(busy(Some(PAUSE)))
        };
        assert!(sites.read(&A, Asked::Round, PAUSE, Instant::now() + ROUND_WAIT, refuse).await.is_err());
        assert_eq!(n.load(SeqCst), TRIES as usize);
        // The round's time is over: once, and no waiting.
        assert!(sites.read(&B, Asked::Round, PAUSE, Instant::now(), refuse).await.is_err());
        assert_eq!(n.load(SeqCst), TRIES as usize + 1);
    }
}
