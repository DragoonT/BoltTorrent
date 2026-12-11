//! The Web UI's listener: HTTP/1.1 over plain TCP or TLS, the checks every request goes
//! through, the security headers, and the static files of the built-in or an alternative UI.

use std::{
    convert::Infallible,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    path::{Component, Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use anyhow::Context as _;
use http_body_util::{BodyExt as _, Full, Limited};
use hyper::{
    Request, Response, StatusCode,
    body::{Bytes, Incoming},
    header::{self, HeaderMap, HeaderValue},
    server::conn::http1,
    service::service_fn,
};
use hyper_util::rt::TokioIo;
use tokio::{net::TcpListener, task::JoinHandle};

use super::{api, auth, settings::WebUiSettings};
use crate::state::AppState;

/// Largest request body (a batch of .torrent files).
const MAX_BODY: usize = 64 * 1024 * 1024;
/// The body of `auth/login` (a name and a password), read before the client is known.
const MAX_LOGIN_BODY: usize = 64 * 1024;
/// How long a body may take to arrive.
const BODY_TIMEOUT: Duration = Duration::from_secs(300);
const LOGIN_BODY_TIMEOUT: Duration = Duration::from_secs(10);
/// Most connections at once, and from one address.
const MAX_CONNECTIONS: usize = 64;
const MAX_CONNECTIONS_PER_IP: usize = 16;

const INDEX_HTML: &str = include_str!("assets/index.html");
const APP_JS: &str = include_str!("assets/app.js");
const APP_CSS: &str = include_str!("assets/app.css");
const ICON_SVG: &str = include_str!("assets/icon.svg");

/// The listener while it runs. Stopping it ends every connection too.
pub struct Running {
    tasks: Vec<JoinHandle<()>>,
    addrs: Vec<SocketAddr>,
}

impl Running {
    pub fn addresses(&self) -> Vec<SocketAddr> {
        self.addrs.clone()
    }

    pub async fn stop(self) {
        for t in &self.tasks {
            t.abort();
        }
        for t in self.tasks {
            let _ = t.await;
        }
        // let Windows release the port before it is taken again
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

fn tls_acceptor(settings: &WebUiSettings) -> anyhow::Result<tokio_rustls::TlsAcceptor> {
    use rustls_pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject as _};
    use tokio_rustls::rustls;
    let certs: Vec<CertificateDer<'static>> = CertificateDer::pem_file_iter(&settings.cert_path)
        .with_context(|| format!("Could not read the certificate {}", settings.cert_path))?
        .collect::<Result<_, _>>()
        .with_context(|| format!("{} is not a PEM certificate", settings.cert_path))?;
    anyhow::ensure!(
        !certs.is_empty(),
        "{} has no certificate in it",
        settings.cert_path
    );
    let key = PrivateKeyDer::from_pem_file(&settings.key_path)
        .with_context(|| format!("Could not read the key {}", settings.key_path))?;
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let mut config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .context("The certificate and the key do not fit together")?;
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(tokio_rustls::TlsAcceptor::from(Arc::new(config)))
}

/// Binds the configured address (both IPv4 and IPv6 for "*") and starts serving.
pub async fn start(state: Arc<AppState>, settings: &WebUiSettings) -> anyhow::Result<Running> {
    let tls = if settings.https {
        Some(tls_acceptor(settings)?)
    } else {
        None
    };
    let any = settings.address == "*";
    let binds: Vec<SocketAddr> = if any {
        vec![
            SocketAddr::from((Ipv4Addr::UNSPECIFIED, settings.port)),
            SocketAddr::from((Ipv6Addr::UNSPECIFIED, settings.port)),
        ]
    } else {
        let ip: IpAddr = settings
            .address
            .parse()
            .with_context(|| format!("\"{}\" is not an IP address", settings.address))?;
        vec![SocketAddr::from((ip, settings.port))]
    };
    let mut running = Running {
        tasks: Vec::new(),
        addrs: Vec::new(),
    };
    let limits = Arc::new(ConnLimits::default());
    for (i, addr) in binds.into_iter().enumerate() {
        let listener = match TcpListener::bind(addr).await {
            Ok(l) => l,
            // IPv6 may be switched off: IPv4 is enough then
            Err(_) if any && i > 0 => continue,
            Err(e) => {
                running.stop().await;
                return Err(anyhow::anyhow!(
                    "Port {} is not available: {e}",
                    settings.port
                ));
            }
        };
        running.addrs.push(listener.local_addr()?);
        running.tasks.push(tokio::spawn(accept_loop(
            listener,
            state.clone(),
            tls.clone(),
            any,
            limits.clone(),
        )));
    }
    Ok(running)
}

/// Connections open now, in all and by the client's address (the socket's, not a header's).
#[derive(Default)]
struct ConnLimits {
    by_ip: parking_lot::Mutex<std::collections::HashMap<IpAddr, usize>>,
}

/// One open connection's place; it is given back when the connection ends.
struct ConnSlot {
    limits: Arc<ConnLimits>,
    ip: IpAddr,
}

impl ConnLimits {
    fn take(self: &Arc<Self>, ip: IpAddr) -> Option<ConnSlot> {
        let ip = auth::ban_key(ip);
        let mut by_ip = self.by_ip.lock();
        let total: usize = by_ip.values().sum();
        let mine = by_ip.get(&ip).copied().unwrap_or(0);
        if total >= MAX_CONNECTIONS || mine >= MAX_CONNECTIONS_PER_IP {
            return None;
        }
        *by_ip.entry(ip).or_default() += 1;
        Some(ConnSlot {
            limits: self.clone(),
            ip,
        })
    }
}

impl Drop for ConnSlot {
    fn drop(&mut self) {
        let mut by_ip = self.limits.by_ip.lock();
        if let Some(n) = by_ip.get_mut(&self.ip) {
            *n -= 1;
            if *n == 0 {
                by_ip.remove(&self.ip);
            }
        }
    }
}

async fn accept_loop(
    listener: TcpListener,
    state: Arc<AppState>,
    tls: Option<tokio_rustls::TlsAcceptor>,
    any: bool,
    limits: Arc<ConnLimits>,
) {
    let mut conns = tokio::task::JoinSet::new();
    loop {
        while conns.try_join_next().is_some() {}
        let Ok((stream, peer)) = listener.accept().await else {
            tokio::time::sleep(Duration::from_millis(50)).await;
            continue;
        };
        let Ok(local) = stream.local_addr() else {
            continue;
        };
        let Some(slot) = limits.take(peer.ip()) else {
            tracing::debug!("Web UI: too many connections, refused {peer}");
            continue;
        };
        // "All addresses" never includes Air's adapter: its traffic is for Air alone
        if any && state.webui.arrived_on_air(&state, local) {
            tracing::debug!("Web UI: refused {peer} on Air's adapter address {local}");
            continue;
        }
        let ctx = Arc::new(Conn {
            state: state.clone(),
            peer,
            local,
            https: tls.is_some(),
        });
        let tls = tls.clone();
        conns.spawn(async move {
            let _slot = slot;
            let _ = stream.set_nodelay(true);
            match tls {
                Some(acceptor) => {
                    let Ok(Ok(stream)) =
                        tokio::time::timeout(Duration::from_secs(10), acceptor.accept(stream))
                            .await
                    else {
                        return;
                    };
                    serve(TokioIo::new(stream), ctx).await;
                }
                None => serve(TokioIo::new(stream), ctx).await,
            }
        });
    }
}

async fn serve<I>(io: I, ctx: Arc<Conn>)
where
    I: hyper::rt::Read + hyper::rt::Write + Unpin + Send + 'static,
{
    let service = service_fn(move |req: Request<Incoming>| {
        let ctx = ctx.clone();
        async move { Ok::<_, Infallible>(handle(&ctx, req).await) }
    });
    let _ = http1::Builder::new()
        .timer(hyper_util::rt::TokioTimer::new())
        .keep_alive(true)
        .header_read_timeout(Duration::from_secs(30))
        .serve_connection(io, service)
        .await;
}

/// One connection's addresses.
pub struct Conn {
    pub state: Arc<AppState>,
    pub peer: SocketAddr,
    pub local: SocketAddr,
    pub https: bool,
}

/// A reply before the common headers are added.
pub struct Reply {
    pub status: StatusCode,
    pub ctype: &'static str,
    pub body: Bytes,
    pub headers: Vec<(header::HeaderName, String)>,
}

impl Reply {
    pub fn new(status: StatusCode, ctype: &'static str, body: impl Into<Bytes>) -> Self {
        Self {
            status,
            ctype,
            body: body.into(),
            headers: Vec::new(),
        }
    }

    pub fn text(status: StatusCode, text: impl Into<String>) -> Self {
        Self::new(status, "text/plain; charset=UTF-8", text.into())
    }

    pub fn ok() -> Self {
        Self::text(StatusCode::OK, "")
    }

    pub fn json(v: &impl serde::Serialize) -> Self {
        Self::new(
            StatusCode::OK,
            "application/json",
            serde_json::to_vec(v).unwrap_or_default(),
        )
    }
}

fn header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

fn cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v.trim().to_owned())
}

fn basic_auth(headers: &HeaderMap) -> Option<(String, String)> {
    use base64::Engine as _;
    let value = header(headers, "authorization")?;
    let (scheme, data) = value.trim().split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("basic") {
        return None;
    }
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(data.trim())
        .ok()?;
    let text = String::from_utf8(decoded).ok()?;
    let (u, p) = text.split_once(':')?;
    Some((u.to_owned(), p.to_owned()))
}

/// Who is asking, after the checks.
pub struct Caller {
    pub ip: IpAddr,
    /// Who it is when signed in (or bypassed, or Basic auth); None otherwise.
    pub session: Option<auth::SessionKey>,
}

async fn handle(conn: &Conn, req: Request<Incoming>) -> Response<Full<Bytes>> {
    let settings = conn.state.webui.settings.lock().clone();
    let (parts, body) = req.into_parts();
    let headers = &parts.headers;
    // every X-Forwarded-For line, in order: a proxy may add its hop as a line of its own
    let forwarded: Vec<&str> = headers
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .collect();
    let forwarded = (!forwarded.is_empty()).then(|| forwarded.join(","));
    let ip = auth::client_ip(conn.peer.ip(), forwarded.as_deref(), &settings);
    let path = parts.uri.path().to_owned();
    let is_api = path.starts_with("/api/");
    let builtin = !settings.alt_webui_enabled;

    let reply = 'reply: {
        let host = header(headers, "host");
        if settings.host_validation && !auth::host_valid(host, conn.local.ip(), &settings.domains) {
            tracing::warn!(
                "Web UI: refused a request from {ip} with Host \"{}\"",
                host.unwrap_or("")
            );
            break 'reply Reply::text(StatusCode::UNAUTHORIZED, "Unauthorized");
        }
        if conn.state.webui.auth.is_banned(ip) {
            break 'reply Reply::text(
                StatusCode::FORBIDDEN,
                "Your IP address has been banned after too many failed authentication attempts.",
            );
        }
        if settings.csrf
            && is_api
            && !auth::same_origin(
                host,
                header(headers, "origin"),
                header(headers, "referer"),
                header(headers, "sec-fetch-site"),
                conn.https,
            )
        {
            tracing::warn!("Web UI: refused a cross-site request from {ip} to {path}");
            break 'reply Reply::text(StatusCode::UNAUTHORIZED, "Unauthorized");
        }
        let web = &conn.state.webui;
        let bypass = auth::bypassed(ip, &settings) && auth::bypass_allows(ip, host, &settings);
        if auth::bypassed(ip, &settings) && !bypass {
            // a page on another site whose name now points here (DNS rebinding) gets no
            // free pass: the bypass needs a Host that names this computer or the local network
            tracing::warn!(
                "Web UI: no bypass for {ip} with Host \"{}\" (not an address, this computer's name, a local network name or a listed domain)",
                host.unwrap_or("")
            );
        }
        let session = if let Some(sid) = cookie(headers, auth::COOKIE)
            .filter(|sid| web.auth.touch(sid, settings.session_timeout_secs))
        {
            Some(auth::SessionKey::Sid(sid))
        } else if bypass {
            Some(web.auth.touch_bypass(ip, settings.session_timeout_secs))
        } else if let Some((u, p)) = basic_auth(headers) {
            match web.auth.basic(ip, &settings, &u, &p).await {
                Ok(key) => Some(key),
                Err(auth::LoginError::Banned) => {
                    break 'reply Reply::text(
                        StatusCode::FORBIDDEN,
                        "Your IP address has been banned after too many failed authentication attempts.",
                    );
                }
                Err(auth::LoginError::Wrong) => {
                    let mut r = Reply::text(StatusCode::UNAUTHORIZED, "Unauthorized");
                    r.headers.push((
                        header::WWW_AUTHENTICATE,
                        "Basic realm=\"BoltTorrent\"".to_owned(),
                    ));
                    break 'reply r;
                }
            }
        } else {
            None
        };
        let caller = Caller { ip, session };
        if let Some(rest) = path.strip_prefix("/api/v2/") {
            let ctype = header(headers, "content-type").map(str::to_owned);
            // nobody may make the server read a body before signing in: only the sign-in
            // itself gets a small one; the rest wait until the client is known
            let (limit, wait) = if caller.session.is_some() {
                (MAX_BODY, BODY_TIMEOUT)
            } else if rest.trim_end_matches('/') == "auth/login" {
                (MAX_LOGIN_BODY, LOGIN_BODY_TIMEOUT)
            } else {
                (0, Duration::ZERO)
            };
            let body = if limit == 0 {
                drop(body);
                Bytes::new()
            } else {
                match tokio::time::timeout(wait, Limited::new(body, limit).collect()).await {
                    Ok(Ok(b)) => b.to_bytes(),
                    Ok(Err(_)) => {
                        break 'reply Reply::text(
                            StatusCode::PAYLOAD_TOO_LARGE,
                            "Request too large",
                        );
                    }
                    Err(_) => {
                        break 'reply Reply::text(StatusCode::REQUEST_TIMEOUT, "Request Timeout");
                    }
                }
            };
            let params = super::form::Params::parse(parts.uri.query(), ctype.as_deref(), &body);
            break 'reply api::dispatch(conn, &settings, &caller, &parts.method, rest, params)
                .await;
        }
        if is_api {
            break 'reply Reply::text(StatusCode::NOT_FOUND, "Endpoint does not exist");
        }
        if parts.method != hyper::Method::GET && parts.method != hyper::Method::HEAD {
            break 'reply Reply::text(StatusCode::METHOD_NOT_ALLOWED, "Method Not Allowed");
        }
        if builtin {
            builtin_file(&path)
        } else {
            alt_file(&settings.alt_webui_path, &path, caller.session.is_some()).await
        }
    };
    finish(reply, &settings, is_api, builtin)
}

/// Adds the headers qBittorrent sends with every reply.
fn finish(
    reply: Reply,
    settings: &WebUiSettings,
    is_api: bool,
    builtin: bool,
) -> Response<Full<Bytes>> {
    let mut resp = Response::new(Full::new(reply.body));
    *resp.status_mut() = reply.status;
    let h = resp.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(reply.ctype));
    h.insert(
        "X-Content-Type-Options",
        HeaderValue::from_static("nosniff"),
    );
    h.insert(
        "X-XSS-Protection",
        HeaderValue::from_static("1; mode=block"),
    );
    h.insert("Referrer-Policy", HeaderValue::from_static("same-origin"));
    h.insert(
        "Cross-Origin-Opener-Policy",
        HeaderValue::from_static("same-origin"),
    );
    if settings.clickjacking {
        h.insert("X-Frame-Options", HeaderValue::from_static("SAMEORIGIN"));
    }
    if builtin && !is_api {
        let mut csp = "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; script-src 'self'; object-src 'none'; form-action 'self'; base-uri 'self'".to_owned();
        if settings.clickjacking {
            csp.push_str("; frame-ancestors 'self'");
        }
        if let Ok(v) = HeaderValue::from_str(&csp) {
            h.insert("Content-Security-Policy", v);
        }
    }
    if is_api {
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    for (name, value) in reply.headers {
        if let Ok(v) = HeaderValue::from_str(&value) {
            h.append(name, v);
        }
    }
    for (name, value) in settings.custom_header_pairs() {
        if let (Ok(n), Ok(v)) = (
            header::HeaderName::from_bytes(name.as_bytes()),
            HeaderValue::from_str(&value),
        ) {
            h.insert(n, v);
        }
    }
    resp
}

fn mime(path: &str) -> &'static str {
    let ext = path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
    match ext.as_deref() {
        Some("html" | "htm") => "text/html; charset=UTF-8",
        Some("js" | "mjs") => "text/javascript; charset=UTF-8",
        Some("css") => "text/css; charset=UTF-8",
        Some("json" | "map") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("avif") => "image/avif",
        Some("ico") => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("txt") => "text/plain; charset=UTF-8",
        Some("webmanifest") => "application/manifest+json",
        _ => "application/octet-stream",
    }
}

fn builtin_file(path: &str) -> Reply {
    let (ctype, body) = match path {
        "/" | "/index.html" | "/login.html" => (mime(".html"), INDEX_HTML),
        "/app.js" => (mime(".js"), APP_JS),
        "/app.css" => (mime(".css"), APP_CSS),
        "/favicon.ico" | "/icon.svg" | "/favicon.svg" => (mime(".svg"), ICON_SVG),
        _ => return Reply::text(StatusCode::NOT_FOUND, "Not Found"),
    };
    Reply::new(StatusCode::OK, ctype, body)
}

/// A path under `root`, or None when it would leave it.
fn safe_join(root: &Path, url_path: &str) -> Option<PathBuf> {
    let decoded = percent_decode(url_path.trim_start_matches('/'))?;
    let mut out = root.to_path_buf();
    for c in Path::new(&decoded).components() {
        match c {
            Component::Normal(p) => out.push(p),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(out)
}

/// Decodes `%xx`; a path with a backslash or a drive colon in it is refused.
fn percent_decode(s: &str) -> Option<String> {
    let mut out = Vec::with_capacity(s.len());
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let h = std::str::from_utf8(&b[i + 1..i + 3]).ok()?;
            out.push(u8::from_str_radix(h, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    let s = String::from_utf8(out).ok()?;
    (!s.contains('\\') && !s.contains(':')).then_some(s)
}

/// A file of an alternative Web UI (qBittorrent's layout: `public/` for everyone, `private/`
/// after sign-in; VueTorrent ships only `public/`).
async fn alt_file(root: &str, path: &str, signed_in: bool) -> Reply {
    let root = Path::new(root);
    let mut wanted: Vec<String> = Vec::new();
    if path == "/" || path.is_empty() {
        if signed_in {
            wanted.push("private/index.html".into());
        } else {
            wanted.push("public/login.html".into());
        }
        wanted.push("public/index.html".into());
        wanted.push("index.html".into());
    } else {
        if signed_in {
            wanted.push(format!("private{path}"));
        }
        wanted.push(format!("public{path}"));
    }
    for w in wanted {
        let Some(file) = safe_join(root, &w) else {
            return Reply::text(StatusCode::NOT_FOUND, "Not Found");
        };
        // never follow a link out of the folder
        let (Ok(canon_root), Ok(canon)) = (
            tokio::fs::canonicalize(root).await,
            tokio::fs::canonicalize(&file).await,
        ) else {
            continue;
        };
        if !canon.starts_with(&canon_root) || !canon.is_file() {
            continue;
        }
        if let Ok(bytes) = tokio::fs::read(&canon).await {
            return Reply::new(StatusCode::OK, mime(&w), bytes);
        }
    }
    Reply::text(StatusCode::NOT_FOUND, "Not Found")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_stay_in_the_folder() {
        let root = Path::new("C:\\ui");
        assert_eq!(
            safe_join(root, "/public/js/app.js").unwrap(),
            root.join("public").join("js").join("app.js")
        );
        assert!(safe_join(root, "/public/../../secret").is_none());
        assert!(safe_join(root, "/public/%2e%2e/%2e%2e/secret").is_none());
        assert!(safe_join(root, "/public/..%5c..%5csecret").is_none());
        assert!(safe_join(root, "/C:/Windows").is_none());
    }
}
