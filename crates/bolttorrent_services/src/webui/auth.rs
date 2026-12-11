//! Who may use the Web UI: sessions behind the SID cookie, bans after failed sign-ins, the
//! bypass rules, and the checks qBittorrent 5.3 makes on every request (cross-site requests,
//! the Host header, the client's address behind a reverse proxy).

use std::{
    collections::HashMap,
    net::IpAddr,
    time::{Duration, Instant},
};

use aws_lc_rs::rand::SecureRandom as _;
use parking_lot::Mutex;

use super::settings::WebUiSettings;

/// The session cookie's name (qBittorrent 5's default).
pub const COOKIE: &str = "SID";

/// What a sync endpoint remembers for one client: the response id and the data it sent.
#[derive(Default)]
pub struct Memory {
    pub rid: u64,
    pub data: serde_json::Value,
}

pub struct Session {
    pub last_seen: Instant,
    /// "main" for `sync/maindata`, "peers:<hash>" for `sync/torrentPeers`.
    pub memory: HashMap<String, Memory>,
}

#[derive(Default)]
struct Failures {
    count: u32,
    banned_until: Option<Instant>,
}

#[derive(Default)]
pub struct Auth {
    sessions: Mutex<HashMap<String, Session>>,
    failures: Mutex<HashMap<IpAddr, Failures>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LoginError {
    /// Wrong name or password.
    Wrong,
    /// Too many failures from this address.
    Banned,
}

fn new_sid() -> String {
    const ALNUM: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let mut bytes = [0u8; 32];
    aws_lc_rs::rand::SystemRandom::new()
        .fill(&mut bytes)
        .expect("the system random generator works");
    bytes
        .iter()
        .map(|b| ALNUM[usize::from(*b) % ALNUM.len()] as char)
        .collect()
}

/// 32 random letters and digits.
pub fn random_token() -> String {
    new_sid()
}

fn expired(last: Instant, timeout_secs: u32) -> bool {
    timeout_secs > 0 && last.elapsed() > Duration::from_secs(u64::from(timeout_secs))
}

impl Auth {
    pub fn is_banned(&self, ip: IpAddr) -> bool {
        let mut failures = self.failures.lock();
        let Some(f) = failures.get_mut(&ip) else {
            return false;
        };
        match f.banned_until {
            Some(until) if Instant::now() < until => true,
            Some(_) => {
                failures.remove(&ip);
                false
            }
            None => false,
        }
    }

    /// Counts a failed sign-in; true when the address is banned now.
    fn fail(&self, ip: IpAddr, settings: &WebUiSettings) -> bool {
        if settings.max_auth_fail == 0 {
            return false;
        }
        let mut failures = self.failures.lock();
        let f = failures.entry(ip).or_default();
        f.count += 1;
        if f.count >= settings.max_auth_fail {
            f.banned_until =
                Some(Instant::now() + Duration::from_secs(u64::from(settings.ban_secs.max(1))));
            tracing::warn!(
                "Web UI: {ip} is banned for {} s after {} failed sign-ins",
                settings.ban_secs,
                f.count
            );
            return true;
        }
        false
    }

    /// Checks the name and password; never says which of them was wrong.
    pub fn check_credentials(
        &self,
        ip: IpAddr,
        settings: &WebUiSettings,
        username: &str,
        password: &str,
    ) -> Result<(), LoginError> {
        if self.is_banned(ip) {
            return Err(LoginError::Banned);
        }
        // the hash runs even for a wrong name, so timing does not tell names apart
        let pass_ok = super::password::verify(password, &settings.password_hash);
        if pass_ok && username == settings.username {
            self.failures.lock().remove(&ip);
            Ok(())
        } else if self.fail(ip, settings) {
            Err(LoginError::Banned)
        } else {
            Err(LoginError::Wrong)
        }
    }

    /// Signs in and returns the new session id.
    pub fn login(
        &self,
        ip: IpAddr,
        settings: &WebUiSettings,
        username: &str,
        password: &str,
    ) -> Result<String, LoginError> {
        self.check_credentials(ip, settings, username, password)?;
        let sid = new_sid();
        let mut sessions = self.sessions.lock();
        sessions.retain(|_, s| !expired(s.last_seen, settings.session_timeout_secs));
        let limit = settings.max_sessions as usize;
        while limit > 0 && sessions.len() >= limit {
            // the least recently used session makes room (qBittorrent 5.3)
            let Some(oldest) = sessions
                .iter()
                .min_by_key(|(_, s)| s.last_seen)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            sessions.remove(&oldest);
        }
        sessions.insert(
            sid.clone(),
            Session {
                last_seen: Instant::now(),

                memory: HashMap::new(),
            },
        );
        tracing::info!("Web UI: {ip} signed in");
        Ok(sid)
    }

    /// True for a live session; it counts as used now.
    pub fn touch(&self, sid: &str, timeout_secs: u32) -> bool {
        let mut sessions = self.sessions.lock();
        match sessions.get_mut(sid) {
            Some(s) if !expired(s.last_seen, timeout_secs) => {
                s.last_seen = Instant::now();
                true
            }
            Some(_) => {
                sessions.remove(sid);
                false
            }
            None => false,
        }
    }

    /// A session for a client that needs no sign-in (bypass rules, Basic auth): its key is
    /// its address, so sync data still works for it.
    pub fn touch_bypass(&self, ip: IpAddr) -> String {
        let key = format!("bypass:{ip}");
        self.sessions
            .lock()
            .entry(key.clone())
            .and_modify(|s| s.last_seen = Instant::now())
            .or_insert_with(|| Session {
                last_seen: Instant::now(),

                memory: HashMap::new(),
            });
        key
    }

    pub fn logout(&self, sid: &str) {
        self.sessions.lock().remove(sid);
    }

    /// Everybody signs in again (new password, restart).
    pub fn clear(&self) {
        self.sessions.lock().clear();
    }

    pub fn expire(&self, timeout_secs: u32) {
        self.sessions
            .lock()
            .retain(|_, s| !expired(s.last_seen, timeout_secs));
    }

    #[cfg(test)]
    pub fn session_count(&self) -> usize {
        self.sessions.lock().len()
    }

    /// Runs `f` on a session's memory for `key`.
    pub fn with_memory<T>(&self, sid: &str, key: &str, f: impl FnOnce(&mut Memory) -> T) -> T {
        let mut sessions = self.sessions.lock();
        match sessions.get_mut(sid) {
            Some(s) => f(s.memory.entry(key.to_owned()).or_default()),
            None => f(&mut Memory::default()),
        }
    }
}

// ---- subnets and lists ----------------------------------------------------------------------

/// Items of a list separated by commas, semicolons or new lines.
pub fn split_list(text: &str) -> impl Iterator<Item = &str> {
    text.split([',', ';', '\n', '\r'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// An address with a prefix length (a single address is a /32 or /128).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Subnet {
    addr: IpAddr,
    prefix: u8,
}

impl Subnet {
    pub fn parse(text: &str) -> Option<Self> {
        let (addr, prefix) = match text.trim().split_once('/') {
            Some((a, p)) => (
                a.trim().parse::<IpAddr>().ok()?,
                Some(p.trim().parse().ok()?),
            ),
            None => (text.trim().parse::<IpAddr>().ok()?, None),
        };
        let max = if addr.is_ipv4() { 32 } else { 128 };
        let prefix = prefix.unwrap_or(max);
        (prefix <= max).then_some(Self { addr, prefix })
    }

    pub fn contains(&self, ip: IpAddr) -> bool {
        let ip = canonical(ip);
        match (self.addr, ip) {
            (IpAddr::V4(net), IpAddr::V4(ip)) => {
                let mask = if self.prefix == 0 {
                    0
                } else {
                    u32::MAX << (32 - u32::from(self.prefix))
                };
                u32::from(net) & mask == u32::from(ip) & mask
            }
            (IpAddr::V6(net), IpAddr::V6(ip)) => {
                let mask = if self.prefix == 0 {
                    0
                } else {
                    u128::MAX << (128 - u32::from(self.prefix))
                };
                u128::from(net) & mask == u128::from(ip) & mask
            }
            _ => false,
        }
    }
}

/// An IPv4 address mapped into IPv6 (`::ffff:1.2.3.4`, from a dual-stack socket) as IPv4.
pub fn canonical(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(ip, IpAddr::V4),
        v4 => v4,
    }
}

pub fn in_list(list: &str, ip: IpAddr) -> bool {
    split_list(list)
        .filter_map(Subnet::parse)
        .any(|s| s.contains(ip))
}

/// The client's address. Behind a trusted reverse proxy it comes from `X-Forwarded-For`
/// (the right-most entry that is not a trusted proxy itself); from anyone else that header is
/// ignored, so a client can never pick its own address (qBittorrent 5.3's fix).
pub fn client_ip(peer: IpAddr, forwarded_for: Option<&str>, settings: &WebUiSettings) -> IpAddr {
    let peer = canonical(peer);
    if !settings.reverse_proxy || !in_list(&settings.trusted_proxies, peer) {
        return peer;
    }
    let Some(header) = forwarded_for else {
        return peer;
    };
    let hops: Vec<IpAddr> = header
        .split(',')
        .map(str::trim)
        .filter_map(|h| {
            h.parse::<IpAddr>()
                .ok()
                .or_else(|| h.parse::<std::net::SocketAddr>().ok().map(|a| a.ip()))
        })
        .map(canonical)
        .collect();
    if hops.is_empty() {
        return peer;
    }
    hops.iter()
        .rev()
        .find(|ip| !in_list(&settings.trusted_proxies, **ip))
        .or(hops.first())
        .copied()
        .unwrap_or(peer)
}

/// The sign-in is skipped for this client.
pub fn bypassed(ip: IpAddr, settings: &WebUiSettings) -> bool {
    let ip = canonical(ip);
    (settings.bypass_local_auth && ip.is_loopback())
        || (settings.bypass_whitelist_enabled && in_list(&settings.bypass_whitelist, ip))
}

// ---- cross-site requests and the Host header --------------------------------------------------

/// (host, port) of a `Host` header; the port defaults to the scheme's.
fn split_host(value: &str, default_port: u16) -> Option<(String, u16)> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let (host, port) = if let Some(rest) = value.strip_prefix('[') {
        let (h, tail) = rest.split_once(']')?;
        let port = match tail {
            "" => default_port,
            t => t.strip_prefix(':')?.parse().ok()?,
        };
        (h.to_owned(), port)
    } else {
        match value.rsplit_once(':') {
            Some((h, p)) if !h.contains(':') => (h.to_owned(), p.parse().ok()?),
            Some(_) => (value.to_owned(), default_port),
            None => (value.to_owned(), default_port),
        }
    };
    Some((host.to_ascii_lowercase(), port))
}

/// (host, port) of an `Origin` or `Referer` URL.
fn url_authority(value: &str) -> Option<(String, u16)> {
    let url = url::Url::parse(value.trim()).ok()?;
    let host = match url.host()? {
        url::Host::Domain(d) => d.to_ascii_lowercase(),
        url::Host::Ipv4(ip) => ip.to_string(),
        url::Host::Ipv6(ip) => ip.to_string(),
    };
    Some((host, url.port_or_known_default()?))
}

/// qBittorrent's CSRF protection: a browser request from another site is refused. `Origin`
/// and `Referer`, when sent, must name the same host and port as `Host`; `Sec-Fetch-Site`
/// (5.3) must not say the request came from another site. A client that sends none of them
/// (a program, not a page) passes.
pub fn same_origin(
    host: Option<&str>,
    origin: Option<&str>,
    referer: Option<&str>,
    fetch_site: Option<&str>,
    https: bool,
) -> bool {
    if let Some(site) = fetch_site
        && matches!(site.trim(), "cross-site" | "same-site")
    {
        return false;
    }
    let default_port = if https { 443 } else { 80 };
    let target = host.and_then(|h| split_host(h, default_port));
    for value in [origin, referer].into_iter().flatten() {
        if value.trim().is_empty() || value.trim() == "null" {
            if origin.is_some_and(|o| o.trim() == "null") {
                return false;
            }
            continue;
        }
        match (url_authority(value), &target) {
            (Some(a), Some(t)) if a.0 == t.0 && a.1 == t.1 => {}
            _ => return false,
        }
    }
    true
}

/// A domain pattern with `*` and `?`, matched against the whole name (5.3 anchors it: a
/// pattern never matches a longer name that merely contains it).
pub fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.trim().to_ascii_lowercase().chars().collect();
    let t: Vec<char> = text.to_ascii_lowercase().chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star, mut mark) = (None, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// The Host header names this server: the address the connection came in on, a loopback
/// name, or one of the server domains.
pub fn host_valid(host: Option<&str>, local: IpAddr, domains: &str) -> bool {
    let Some((name, _)) = host.and_then(|h| split_host(h, 0)) else {
        return false;
    };
    if let Ok(ip) = name.parse::<IpAddr>() {
        let ip = canonical(ip);
        if ip == canonical(local) || ip.is_loopback() {
            return true;
        }
    }
    if name == "localhost" {
        return true;
    }
    split_list(domains).any(|d| wildcard_match(d, &name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn subnets() {
        let s = Subnet::parse("192.168.1.0/24").unwrap();
        assert!(s.contains(ip("192.168.1.77")));
        assert!(!s.contains(ip("192.168.2.1")));
        assert!(s.contains(ip("::ffff:192.168.1.9")));
        assert!(Subnet::parse("10.0.0.1").unwrap().contains(ip("10.0.0.1")));
        assert!(!Subnet::parse("10.0.0.1").unwrap().contains(ip("10.0.0.2")));
        assert!(Subnet::parse("fd00::/8").unwrap().contains(ip("fd12::1")));
        assert!(Subnet::parse("0.0.0.0/0").unwrap().contains(ip("8.8.8.8")));
        assert!(Subnet::parse("10.0.0.0/33").is_none());
        assert!(Subnet::parse("nonsense").is_none());
    }

    #[test]
    fn forwarded_for_only_from_trusted_proxies() {
        let mut s = WebUiSettings {
            reverse_proxy: true,
            trusted_proxies: "10.0.0.5".into(),
            ..Default::default()
        };
        // from the proxy: the right-most address that is not the proxy
        assert_eq!(
            client_ip(ip("10.0.0.5"), Some("1.1.1.1, 203.0.113.9"), &s),
            ip("203.0.113.9")
        );
        assert_eq!(
            client_ip(ip("10.0.0.5"), Some("203.0.113.9, 10.0.0.5"), &s),
            ip("203.0.113.9")
        );
        // from anyone else the header is ignored
        assert_eq!(
            client_ip(ip("198.51.100.1"), Some("127.0.0.1"), &s),
            ip("198.51.100.1")
        );
        s.reverse_proxy = false;
        assert_eq!(
            client_ip(ip("10.0.0.5"), Some("127.0.0.1"), &s),
            ip("10.0.0.5")
        );
    }

    #[test]
    fn cross_site_requests() {
        let h = Some("localhost:8080");
        assert!(same_origin(h, None, None, None, false));
        assert!(same_origin(
            h,
            Some("http://localhost:8080"),
            Some("http://localhost:8080/index.html"),
            Some("same-origin"),
            false
        ));
        assert!(!same_origin(
            h,
            Some("http://evil.example"),
            None,
            None,
            false
        ));
        assert!(!same_origin(
            h,
            None,
            Some("http://localhost:8081/"),
            None,
            false
        ));
        assert!(!same_origin(h, None, None, Some("cross-site"), false));
        assert!(!same_origin(h, Some("null"), None, None, false));
        assert!(same_origin(
            Some("example.com"),
            Some("https://example.com"),
            None,
            None,
            true
        ));
    }

    #[test]
    fn host_header() {
        let local = ip("192.168.1.10");
        assert!(host_valid(Some("192.168.1.10:8080"), local, ""));
        assert!(host_valid(Some("localhost:8080"), local, ""));
        assert!(host_valid(Some("[::1]:8080"), local, ""));
        assert!(!host_valid(Some("evil.example:8080"), local, ""));
        assert!(host_valid(Some("evil.example:8080"), local, "*"));
        assert!(host_valid(
            Some("seed.example.org"),
            local,
            "*.example.org;other"
        ));
        // anchored: a pattern never matches a longer name that contains it
        assert!(!host_valid(
            Some("seed.example.org.evil.com"),
            local,
            "*.example.org"
        ));
        assert!(!host_valid(Some("myexample.org"), local, "example.org"));
        assert!(!host_valid(None, local, "*"));
    }

    #[test]
    fn bans_after_failures_and_sessions_expire() {
        let auth = Auth::default();
        let settings = WebUiSettings {
            password_hash: super::super::password::hash("rightpass"),
            max_auth_fail: 2,
            ban_secs: 60,
            max_sessions: 2,
            ..Default::default()
        };
        let a = ip("203.0.113.1");
        assert_eq!(
            auth.login(a, &settings, "admin", "wrong"),
            Err(LoginError::Wrong)
        );
        assert_eq!(
            auth.login(a, &settings, "admin", "wrong"),
            Err(LoginError::Banned)
        );
        // banned: even the right password is refused
        assert_eq!(
            auth.login(a, &settings, "admin", "rightpass"),
            Err(LoginError::Banned)
        );
        let b = ip("203.0.113.2");
        let s1 = auth.login(b, &settings, "admin", "rightpass").unwrap();
        let s2 = auth.login(b, &settings, "admin", "rightpass").unwrap();
        assert!(auth.touch(&s1, 3600) && auth.touch(&s2, 3600));
        // the limit pushes out the least recently used one
        let s3 = auth.login(b, &settings, "admin", "rightpass").unwrap();
        assert!(!auth.touch(&s1, 3600));
        assert!(auth.touch(&s3, 3600));
        assert_eq!(auth.session_count(), 2);
        auth.logout(&s3);
        assert_eq!(auth.session_count(), 1);
        assert!(!auth.touch(&s3, 3600));
        assert_eq!(new_sid().len(), 32);
    }
}
