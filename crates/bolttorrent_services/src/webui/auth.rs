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
    /// A client that sent Basic credentials: a digest of what it sent and of the stored hash,
    /// so the next request with the same credentials skips the slow PBKDF2 check.
    basic: Option<[u8; 32]>,
}

impl Session {
    fn new() -> Self {
        Self {
            last_seen: Instant::now(),
            memory: HashMap::new(),
            basic: None,
        }
    }
}

/// Who a request belongs to. A signed-in browser has a random session id from its cookie; a
/// client that needs no sign-in (bypass rules) or sends Basic credentials is known by its
/// address. The two never mix: no cookie value reaches an address-keyed entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionKey {
    Sid(String),
    Client(IpAddr),
}

#[derive(Default)]
struct Failures {
    count: u32,
    banned_until: Option<Instant>,
    /// The last failure: old entries are dropped first when the list is full.
    last: Option<Instant>,
}

/// How long an address-keyed entry lives without requests when the session timeout is 0
/// ("never"): it only holds sync data, so it must not stay forever.
const CLIENT_IDLE: Duration = Duration::from_secs(3600);
/// Most addresses remembered for failed sign-ins; the oldest go first.
const MAX_FAILURE_ENTRIES: usize = 4096;
/// Most PBKDF2 checks at once (each takes a core for a fraction of a second).
const MAX_VERIFY_AT_ONCE: usize = 2;

pub struct Auth {
    sessions: Mutex<HashMap<String, Session>>,
    /// Bypass and Basic-auth clients by address; never looked up by a cookie.
    clients: Mutex<HashMap<IpAddr, Session>>,
    failures: Mutex<HashMap<IpAddr, Failures>>,
    verify_slots: tokio::sync::Semaphore,
}

impl Default for Auth {
    fn default() -> Self {
        Self {
            sessions: Mutex::default(),
            clients: Mutex::default(),
            failures: Mutex::default(),
            verify_slots: tokio::sync::Semaphore::new(MAX_VERIFY_AT_ONCE),
        }
    }
}

/// A session id as `new_sid` makes it: 32 letters and digits. Anything else is never looked up.
pub fn is_sid(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// The address failed sign-ins are counted for: an IPv6 client is counted by its /64 (one
/// host usually owns the whole /64 and could change addresses at will inside it).
pub fn ban_key(ip: IpAddr) -> IpAddr {
    match canonical(ip) {
        IpAddr::V6(v6) => IpAddr::V6((u128::from(v6) & (u128::MAX << 64)).into()),
        v4 => v4,
    }
}

fn digest(parts: &[&str]) -> [u8; 32] {
    let mut ctx = aws_lc_rs::digest::Context::new(&aws_lc_rs::digest::SHA256);
    for p in parts {
        ctx.update(&(p.len() as u64).to_le_bytes());
        ctx.update(p.as_bytes());
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(ctx.finish().as_ref());
    out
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

/// An address-keyed entry is dropped after the session timeout, or after `CLIENT_IDLE` when
/// the timeout is 0.
fn client_expired(last: Instant, timeout_secs: u32) -> bool {
    if timeout_secs == 0 {
        last.elapsed() > CLIENT_IDLE
    } else {
        expired(last, timeout_secs)
    }
}

impl Auth {
    pub fn is_banned(&self, ip: IpAddr) -> bool {
        let key = ban_key(ip);
        let mut failures = self.failures.lock();
        let Some(f) = failures.get_mut(&key) else {
            return false;
        };
        match f.banned_until {
            Some(until) if Instant::now() < until => true,
            Some(_) => {
                failures.remove(&key);
                false
            }
            None => false,
        }
    }

    /// Counts a sign-in attempt before its password is checked, so attempts sent at the same
    /// time cannot get past the limit: the check and the count happen under one lock.
    fn begin_attempt(&self, ip: IpAddr, settings: &WebUiSettings) -> Result<(), LoginError> {
        let key = ban_key(ip);
        let now = Instant::now();
        let mut failures = self.failures.lock();
        if failures.len() >= MAX_FAILURE_ENTRIES && !failures.contains_key(&key) {
            // forget bans that ended and attempts long past, then the oldest entries
            failures.retain(|_, f| match f.banned_until {
                Some(until) => now < until,
                None => f.last.is_some_and(|l| {
                    now.duration_since(l) < Duration::from_secs(u64::from(settings.ban_secs.max(60)))
                }),
            });
            while failures.len() >= MAX_FAILURE_ENTRIES {
                let Some(oldest) = failures
                    .iter()
                    .filter(|(_, f)| f.banned_until.is_none())
                    .min_by_key(|(_, f)| f.last)
                    .or_else(|| failures.iter().min_by_key(|(_, f)| f.banned_until))
                    .map(|(k, _)| *k)
                else {
                    break;
                };
                failures.remove(&oldest);
            }
        }
        let f = failures.entry(key).or_default();
        match f.banned_until {
            Some(until) if now < until => return Err(LoginError::Banned),
            Some(_) => *f = Failures::default(),
            None => {}
        }
        if settings.max_auth_fail == 0 {
            if f.count == 0 && f.last.is_none() {
                failures.remove(&key);
            }
            return Ok(());
        }
        if f.count >= settings.max_auth_fail {
            f.banned_until = Some(now + Duration::from_secs(u64::from(settings.ban_secs.max(1))));
            return Err(LoginError::Banned);
        }
        f.count += 1;
        f.last = Some(now);
        Ok(())
    }

    /// The end of an attempt `begin_attempt` counted: a success forgets the address, a failure
    /// bans it once the limit is reached. True when it is banned now.
    fn end_attempt(&self, ip: IpAddr, settings: &WebUiSettings, ok: bool) -> bool {
        let key = ban_key(ip);
        let mut failures = self.failures.lock();
        if ok {
            failures.remove(&key);
            return false;
        }
        if settings.max_auth_fail == 0 {
            return false;
        }
        let f = failures.entry(key).or_default();
        f.last = Some(Instant::now());
        if f.count >= settings.max_auth_fail {
            if f.banned_until.is_none() {
                f.banned_until = Some(
                    Instant::now() + Duration::from_secs(u64::from(settings.ban_secs.max(1))),
                );
                tracing::warn!(
                    "Web UI: {key} is banned for {} s after {} failed sign-ins",
                    settings.ban_secs,
                    f.count
                );
            }
            return true;
        }
        false
    }

    /// Checks the name and password; never says which of them was wrong. The slow PBKDF2
    /// check runs on a blocking thread, at most `MAX_VERIFY_AT_ONCE` at a time.
    pub async fn check_credentials(
        &self,
        ip: IpAddr,
        settings: &WebUiSettings,
        username: &str,
        password: &str,
    ) -> Result<(), LoginError> {
        self.begin_attempt(ip, settings)?;
        let pass_ok = {
            let _slot = self.verify_slots.acquire().await;
            let (pass, stored) = (password.to_owned(), settings.password_hash.clone());
            // the hash runs even for a wrong name, so timing does not tell names apart
            tokio::task::spawn_blocking(move || super::password::verify(&pass, &stored))
                .await
                .unwrap_or(false)
        };
        let ok = pass_ok && username == settings.username;
        if ok {
            self.end_attempt(ip, settings, true);
            Ok(())
        } else if self.end_attempt(ip, settings, false) {
            Err(LoginError::Banned)
        } else {
            Err(LoginError::Wrong)
        }
    }

    /// Signs in and returns the new session id.
    pub async fn login(
        &self,
        ip: IpAddr,
        settings: &WebUiSettings,
        username: &str,
        password: &str,
    ) -> Result<String, LoginError> {
        self.check_credentials(ip, settings, username, password)
            .await?;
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
        sessions.insert(sid.clone(), Session::new());
        tracing::info!("Web UI: {ip} signed in");
        Ok(sid)
    }

    /// True for a live session; it counts as used now. Only a value shaped like a session id
    /// is looked up.
    pub fn touch(&self, sid: &str, timeout_secs: u32) -> bool {
        if !is_sid(sid) {
            return false;
        }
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

    /// The entry of a client that needs no sign-in (bypass rules): keyed by its address, so
    /// sync data still works for it.
    pub fn touch_bypass(&self, ip: IpAddr, timeout_secs: u32) -> SessionKey {
        let mut clients = self.clients.lock();
        if clients
            .get(&ip)
            .is_some_and(|s| client_expired(s.last_seen, timeout_secs))
        {
            clients.remove(&ip);
        }
        clients
            .entry(ip)
            .and_modify(|s| s.last_seen = Instant::now())
            .or_insert_with(Session::new);
        SessionKey::Client(ip)
    }

    /// Basic credentials: checked with PBKDF2 once, then remembered for this address (as a
    /// digest) until the entry expires, the password changes or other credentials come.
    pub async fn basic(
        &self,
        ip: IpAddr,
        settings: &WebUiSettings,
        username: &str,
        password: &str,
    ) -> Result<SessionKey, LoginError> {
        let seen = digest(&[username, password, &settings.username, &settings.password_hash]);
        {
            let mut clients = self.clients.lock();
            if let Some(s) = clients.get_mut(&ip)
                && !client_expired(s.last_seen, settings.session_timeout_secs)
                && s.basic.is_some_and(|d| {
                    aws_lc_rs::constant_time::verify_slices_are_equal(&d, &seen).is_ok()
                })
            {
                s.last_seen = Instant::now();
                return Ok(SessionKey::Client(ip));
            }
        }
        self.check_credentials(ip, settings, username, password)
            .await?;
        let mut clients = self.clients.lock();
        let s = clients.entry(ip).or_insert_with(Session::new);
        s.last_seen = Instant::now();
        s.basic = Some(seen);
        Ok(SessionKey::Client(ip))
    }

    pub fn logout(&self, sid: &str) {
        self.sessions.lock().remove(sid);
    }

    /// Everybody signs in again (new password, restart).
    pub fn clear(&self) {
        self.sessions.lock().clear();
        self.clients.lock().clear();
    }

    /// The bypass rules changed: clients let in by the old ones lose their entries.
    pub fn clear_clients(&self) {
        self.clients.lock().clear();
    }

    pub fn expire(&self, timeout_secs: u32) {
        self.sessions
            .lock()
            .retain(|_, s| !expired(s.last_seen, timeout_secs));
        self.clients
            .lock()
            .retain(|_, s| !client_expired(s.last_seen, timeout_secs));
    }

    #[cfg(test)]
    pub fn session_count(&self) -> usize {
        self.sessions.lock().len()
    }

    /// Runs `f` on a session's memory for `key`.
    pub fn with_memory<T>(
        &self,
        who: Option<&SessionKey>,
        key: &str,
        f: impl FnOnce(&mut Memory) -> T,
    ) -> T {
        match who {
            Some(SessionKey::Sid(sid)) => {
                let mut sessions = self.sessions.lock();
                match sessions.get_mut(sid) {
                    Some(s) => f(s.memory.entry(key.to_owned()).or_default()),
                    None => f(&mut Memory::default()),
                }
            }
            Some(SessionKey::Client(ip)) => {
                let mut clients = self.clients.lock();
                match clients.get_mut(ip) {
                    Some(s) => f(s.memory.entry(key.to_owned()).or_default()),
                    None => f(&mut Memory::default()),
                }
            }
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
    // Walk from the right (the hop the trusted proxy added) past the trusted proxies; the
    // first other hop is the client. Everything left of it was written by the client itself
    // and is never read. A hop that is not an address ends the walk at the last known one.
    let mut client = peer;
    for hop in header.split(',').map(str::trim).rev() {
        if hop.is_empty() {
            continue;
        }
        let Some(ip) = hop
            .parse::<IpAddr>()
            .ok()
            .or_else(|| hop.parse::<std::net::SocketAddr>().ok().map(|a| a.ip()))
            .map(canonical)
        else {
            return client;
        };
        client = ip;
        if !in_list(&settings.trusted_proxies, ip) {
            return ip;
        }
    }
    client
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

/// The Host header of a client let in without a password (localhost or the whitelist) must
/// name this computer: an IP address, `localhost`, or a server domain written out in full.
/// A wildcard (the default `*` included) never counts here, so a page on another site whose
/// name was pointed at this computer (DNS rebinding) cannot use the bypass. Signed-in clients
/// are checked as qBittorrent does (`host_valid`).
pub fn bypass_host_ok(host: Option<&str>, domains: &str) -> bool {
    let Some((name, _)) = host.and_then(|h| split_host(h, 0)) else {
        return false;
    };
    if name.parse::<IpAddr>().is_ok() || name == "localhost" {
        return true;
    }
    split_list(domains)
        .filter(|d| !d.contains(['*', '?']))
        .any(|d| d.eq_ignore_ascii_case(&name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bypass_needs_a_host_naming_this_computer() {
        assert!(bypass_host_ok(Some("127.0.0.1:8080"), "*"));
        assert!(bypass_host_ok(Some("[::1]:8080"), "*"));
        assert!(bypass_host_ok(Some("localhost:8080"), "*"));
        assert!(bypass_host_ok(Some("192.168.1.10"), ""));
        // the default "*" and other wildcards never let a rebinding name in
        assert!(!bypass_host_ok(Some("evil.example:8080"), "*"));
        assert!(!bypass_host_ok(Some("a.example.org"), "*.example.org"));
        assert!(!bypass_host_ok(None, "*"));
        // a domain written out in full does
        assert!(bypass_host_ok(Some("Seed.Example.org:8080"), "x;seed.example.org"));
    }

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
        // a hop that is not an address: nothing left of it is believed
        assert_eq!(
            client_ip(ip("10.0.0.5"), Some("127.0.0.1, unknown"), &s),
            ip("10.0.0.5")
        );
        // several header lines joined in order: still the right-most hop
        assert_eq!(
            client_ip(ip("10.0.0.5"), Some("127.0.0.1,203.0.113.9"), &s),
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

    #[tokio::test]
    async fn bans_after_failures_and_sessions_expire() {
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
            auth.login(a, &settings, "admin", "wrong").await,
            Err(LoginError::Wrong)
        );
        assert_eq!(
            auth.login(a, &settings, "admin", "wrong").await,
            Err(LoginError::Banned)
        );
        // banned: even the right password is refused
        assert_eq!(
            auth.login(a, &settings, "admin", "rightpass").await,
            Err(LoginError::Banned)
        );
        let b = ip("203.0.113.2");
        let s1 = auth.login(b, &settings, "admin", "rightpass").await.unwrap();
        let s2 = auth.login(b, &settings, "admin", "rightpass").await.unwrap();
        assert!(auth.touch(&s1, 3600) && auth.touch(&s2, 3600));
        // the limit pushes out the least recently used one
        let s3 = auth.login(b, &settings, "admin", "rightpass").await.unwrap();
        assert!(!auth.touch(&s1, 3600));
        assert!(auth.touch(&s3, 3600));
        assert_eq!(auth.session_count(), 2);
        auth.logout(&s3);
        assert_eq!(auth.session_count(), 1);
        assert!(!auth.touch(&s3, 3600));
        assert_eq!(new_sid().len(), 32);
        assert!(is_sid(&new_sid()));
    }

    #[test]
    fn bypass_entries_are_never_reached_by_a_cookie() {
        let auth = Auth::default();
        let local = ip("127.0.0.1");
        assert_eq!(auth.touch_bypass(local, 3600), SessionKey::Client(local));
        for forged in ["bypass:127.0.0.1", "127.0.0.1", "bypass:::1", ""] {
            assert!(!auth.touch(forged, 3600), "{forged}");
        }
        // a lost bypass entry does not live forever with "no timeout"
        assert!(!client_expired(Instant::now(), 0));
        auth.clear_clients();
        assert!(auth.clients.lock().is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn attempts_at_once_cannot_pass_the_limit() {
        let auth = std::sync::Arc::new(Auth::default());
        let settings = WebUiSettings {
            password_hash: super::super::password::hash("rightpass"),
            max_auth_fail: 3,
            ban_secs: 60,
            ..Default::default()
        };
        let mut tasks = Vec::new();
        for i in 0..12u16 {
            let (auth, settings) = (auth.clone(), settings.clone());
            // one IPv6 host trying many addresses of its own /64
            let addr = ip(&format!("2001:db8:1:2::{:x}", i + 1));
            tasks.push(tokio::spawn(async move {
                auth.check_credentials(addr, &settings, "admin", "wrong").await
            }));
        }
        let mut wrong = 0;
        for t in tasks {
            if t.await.unwrap() == Err(LoginError::Wrong) {
                wrong += 1;
            }
        }
        // only max_auth_fail - 1 answers say "wrong"; every other one is refused unchecked
        assert!(wrong <= 2, "{wrong} attempts were checked");
        assert!(auth.is_banned(ip("2001:db8:1:2::ffff")));
        assert!(!auth.is_banned(ip("2001:db8:1:3::1")));
        assert_eq!(ban_key(ip("::ffff:10.0.0.1")), ip("10.0.0.1"));
    }

    #[test]
    fn the_failure_list_stays_bounded() {
        let auth = Auth::default();
        let settings = WebUiSettings {
            max_auth_fail: 5,
            ..Default::default()
        };
        for i in 0..(MAX_FAILURE_ENTRIES as u32 + 500) {
            let addr = IpAddr::V4(std::net::Ipv4Addr::from(0x0a00_0000 + i));
            auth.begin_attempt(addr, &settings).unwrap();
        }
        assert!(auth.failures.lock().len() <= MAX_FAILURE_ENTRIES);
    }
}
