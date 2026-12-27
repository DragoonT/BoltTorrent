pub mod natpmp;

use anyhow::{Context, bail};
use bstr::BStr;
use futures::{StreamExt, TryFutureExt, future::BoxFuture, stream::FuturesUnordered};
use librqbit_dualstack_sockets::{BindDevice, UdpSocket};
use network_interface::{NetworkInterface, NetworkInterfaceConfig};
use reqwest::Client;
use serde_derive::Deserialize;
use std::{
    collections::HashSet,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4},
    sync::Arc,
    time::Duration,
};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tracing::{Instrument, Span, debug, debug_span, info, trace, warn};
use url::Url;

/// BoltTorrent (issue #130): the services that forward ports. All three take the same
/// `AddPortMapping`. A router that dials in (PPPoE) often has only the last one.
pub const WAN_SERVICE_TYPES: [&str; 3] = [
    "urn:schemas-upnp-org:service:WANIPConnection:1",
    "urn:schemas-upnp-org:service:WANIPConnection:2",
    "urn:schemas-upnp-org:service:WANPPPConnection:1",
];
const SSDP_MULTICAST_IP: SocketAddr =
    SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(239, 255, 255, 250), 1900));
pub const SSDP_SEARCH_ROOT_ST: &str = "upnp:rootdevice";

pub fn make_ssdp_search_request(kind: &str) -> String {
    format!(
        "M-SEARCH * HTTP/1.1\r\n\
            Host: 239.255.255.250:1900\r\n\
            Man: \"ssdp:discover\"\r\n\
            MX: 3\r\n\
            ST: {kind}\r\n\
            \r\n"
    )
}

pub fn get_local_ip_relative_to(
    local_dest: SocketAddr,
    interfaces: &[NetworkInterface],
) -> anyhow::Result<IpAddr> {
    fn masked_v4(ip: Ipv4Addr, mask: Ipv4Addr) -> u32 {
        ip.to_bits() & mask.to_bits()
    }

    fn masked_v6(ip: Ipv6Addr, mask: Ipv6Addr) -> u128 {
        ip.to_bits() & mask.to_bits()
    }

    for i in interfaces {
        for addr in i.addr.iter() {
            match (local_dest, addr.ip(), addr.netmask()) {
                // We are connecting to ourselves, return itself.
                (l, a, _) if l.ip() == a => return Ok(addr.ip()),
                // IPv4 masks match.
                (SocketAddr::V4(l), IpAddr::V4(a), Some(IpAddr::V4(m)))
                    if masked_v4(*l.ip(), m) == masked_v4(a, m) =>
                {
                    return Ok(addr.ip());
                }
                // Return IPv6 link-local addresses when source is link-local address and there's a scope_id set.
                (SocketAddr::V6(l), IpAddr::V6(a), _)
                    if l.ip().is_unicast_link_local() && l.scope_id() > 0 =>
                {
                    if a.is_unicast_link_local() && l.scope_id() == i.index {
                        return Ok(addr.ip());
                    }
                }
                // If V6 masks match, return.
                (SocketAddr::V6(l), IpAddr::V6(a), Some(IpAddr::V6(m)))
                    if masked_v6(*l.ip(), m) == masked_v6(a, m) =>
                {
                    return Ok(addr.ip());
                }
                // For IPv6 fallback to returning a random (first encountered) IPv6 address.
                (SocketAddr::V6(_), IpAddr::V6(_), None) => return Ok(addr.ip()),
                _ => continue,
            }
        }
    }
    bail!("couldn't find a local ip address")
}

pub trait UpnpHttp: Send + Sync {
    fn request(
        &self,
        request: reqwest::Request,
    ) -> BoxFuture<'static, anyhow::Result<(u16, String)>>;
}

/// BoltTorrent: the router is on the local network, reached straight: never through a proxy of
/// the environment (HTTP_PROXY), which reqwest would otherwise follow by itself.
fn lan_client() -> anyhow::Result<Client> {
    Client::builder()
        .no_proxy()
        .build()
        .context("error building the UPnP HTTP client")
}

async fn send_request(
    request: reqwest::RequestBuilder,
    http: Option<&dyn UpnpHttp>,
) -> anyhow::Result<(u16, String)> {
    if let Some(http) = http {
        return http.request(request.build()?).await;
    }
    let response = request.send().await.context("error sending UPnP request")?;
    let status = response.status().as_u16();
    let text = response
        .text()
        .await
        .context("error reading UPnP response")?;
    Ok((status, text))
}

/// BoltTorrent (issue #77): the router answers 500 to whatever it does not like, and why stands in
/// the body: `<errorCode>718</errorCode><errorDescription>ConflictInMappingEntry</errorDescription>`.
fn refusal(status: u16, body: &str) -> String {
    let code = tag(body, "errorCode");
    let words = tag(body, "errorDescription").or_else(|| tag(body, "faultstring"));
    let known = match code.as_deref() {
        Some("402") => Some("it did not understand the request"),
        Some("501" | "606") => Some("it did not do it, or does not let this computer do it"),
        Some("716" | "724") => Some("it cannot forward this port"),
        Some("718") => Some("the port is forwarded to another device already"),
        Some("725") => Some("it only makes forwardings without an end"),
        Some("728") => Some("its list of forwardings is full"),
        _ => None,
    };
    let mut why = vec![format!("HTTP {status}")];
    match (code, words) {
        (Some(code), Some(words)) => why.push(format!("error {code} {words}")),
        (Some(code), None) => why.push(format!("error {code}")),
        (None, Some(words)) => why.push(words),
        (None, None) => why.push("the router gave no reason".to_owned()),
    }
    why.extend(known.map(str::to_owned));
    why.join(", ")
}

/// The text of the first `<name>` in `xml`, in one line and not longer than a log can bear.
/// Routers write this XML by hand and not always well: a strict reader would lose the reason.
fn tag(xml: &str, name: &str) -> Option<String> {
    let mut rest = xml;
    loop {
        let (_, after) = rest.split_once('<')?;
        rest = after;
        // `<errorCode>`, `<u:errorCode>` or `<errorCode xmlns="…">`.
        let (open, inside) = after.split_once('>')?;
        let own = open.split_whitespace().next().unwrap_or_default();
        if own.rsplit(':').next() != Some(name) || own.starts_with('/') {
            continue;
        }
        let text = inside.split('<').next().unwrap_or_default();
        let text: Vec<&str> = text.split(|c: char| c.is_whitespace() || c.is_control())
            .filter(|w| !w.is_empty()).collect();
        let text: String = text.join(" ").chars().take(200).collect();
        return (!text.is_empty()).then_some(text);
    }
}

/// BoltTorrent (issue #77): when to ask a router again that refuses, and whether it is news. It was
/// asked every 30 seconds for as long as the program ran, with a warning each time.
#[derive(Debug, Default)]
struct Refused {
    times: u32,
    /// The reasons the log has already; an empty one stands for a router that does not answer.
    told: HashSet<String>,
}

impl Refused {
    const MOST: Duration = Duration::from_secs(60 * 60);

    /// How long to wait after this refusal, and whether the log has not said it yet.
    fn again(&mut self, why: &str, every: Duration) -> (Duration, bool) {
        let wait = every.saturating_mul(1u32 << self.times.min(16)).min(Self::MOST.max(every));
        self.times += 1;
        (wait, self.told.insert(why.to_owned()))
    }

    /// The router did not answer: it is off, starts again, or this computer is away from it. That
    /// is no refusal, and when it is back it is asked as if for the first time. True: news.
    fn silent(&mut self) -> bool {
        self.times = 0;
        self.told.insert(String::new())
    }
}

/// How long a router may think about a forwarding: one that goes off meanwhile never answers.
const ANSWER: Duration = Duration::from_secs(20);

/// The service of a router that forwards ports.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct WanService {
    control_url: Url,
    /// One of `WAN_SERVICE_TYPES`: what the router offers, and what it is asked by.
    kind: &'static str,
}

impl WanService {
    /// Asks for `action`, whose arguments are `inside`.
    async fn call(
        &self,
        action: &str,
        inside: &str,
        http: Option<&dyn UpnpHttp>,
    ) -> anyhow::Result<(u16, String)> {
        let kind = self.kind;
        let body = format!(
            r#"<?xml version="1.0"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/">
<s:Body><u:{action} xmlns:u="{kind}">{inside}</u:{action}></s:Body>
</s:Envelope>
"#
        );
        let request = lan_client()?
            .post(self.control_url.clone())
            .header("Content-Type", "text/xml")
            .header("SOAPAction", format!("\"{kind}#{action}\""))
            .body(body);
        send_request(request, http).await
    }

    /// Whether the router says that this is the connection it is on the internet by.
    async fn is_connected(&self, http: Option<&dyn UpnpHttp>) -> bool {
        match tokio::time::timeout(ANSWER, self.call("GetStatusInfo", "", http)).await {
            Ok(Ok((200..300, body))) => {
                tag(&body, "NewConnectionStatus").is_some_and(|s| s.eq_ignore_ascii_case("connected"))
            }
            _ => false,
        }
    }
}

/// Of the services of one router those to forward ports with: the connected ones, else all. One is
/// not asked about.
async fn connected_ones(services: Vec<WanService>, http: Option<&dyn UpnpHttp>) -> Vec<WanService> {
    if services.len() < 2 {
        return services;
    }
    let asked = services.iter().map(|s| s.is_connected(http));
    let connected = futures::future::join_all(asked).await;
    if !connected.contains(&true) {
        return services;
    }
    let mut connected = connected.into_iter();
    services.into_iter().filter(|_| connected.next().unwrap_or(false)).collect()
}

/// What the entry is called in the router's list (issue #156). Short and plain letters: some
/// routers cut longer texts, others refuse them.
fn entry_name(port: u16) -> String {
    format!("BoltTorrent (TCP {port})")
}

/// None: the port is forwarded. Some: why the router refused. An error: it did not answer.
async fn forward_port(
    service: &WanService,
    local_ip: IpAddr,
    port: u16,
    lease_duration: Duration,
    http: Option<&dyn UpnpHttp>,
) -> anyhow::Result<Option<String>> {
    let arguments = format!(
        "<NewRemoteHost></NewRemoteHost>\
         <NewExternalPort>{port}</NewExternalPort>\
         <NewProtocol>TCP</NewProtocol>\
         <NewInternalPort>{port}</NewInternalPort>\
         <NewInternalClient>{local_ip}</NewInternalClient>\
         <NewEnabled>1</NewEnabled>\
         <NewPortMappingDescription>{}</NewPortMappingDescription>\
         <NewLeaseDuration>{}</NewLeaseDuration>",
        entry_name(port),
        lease_duration.as_secs()
    );
    let (status, response_text) = service.call("AddPortMapping", &arguments, http).await?;

    trace!(status = %status, text=response_text, "AddPortMapping response");
    if !(200..300).contains(&status) {
        return Ok(Some(refusal(status, &response_text)));
    }
    debug!(%local_ip, port, "successfully port forwarded");
    Ok(None)
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct RootDesc {
    #[serde(rename = "device")]
    pub devices: Vec<Device>,
}

#[derive(Default, Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DeviceList {
    #[serde(rename = "device")]
    pub devices: Vec<Device>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Device {
    #[serde(rename = "deviceType")]
    pub device_type: String,
    #[serde(rename = "friendlyName", default)]
    pub friendly_name: String,
    #[serde(rename = "serviceList", default)]
    pub service_list: ServiceList,
    #[serde(rename = "deviceList", default)]
    pub device_list: DeviceList,
}

impl Device {
    pub fn iter_services(
        &self,
        parent: Span,
    ) -> Box<dyn Iterator<Item = (tracing::Span, &Service)> + '_> {
        let self_span = self.span(parent);
        let services = self.service_list.services.iter().map({
            let self_span = self_span.clone();
            move |s| (s.span(self_span.clone()), s)
        });
        Box::new(services.chain(self.device_list.devices.iter().flat_map({
            let self_span = self_span.clone();
            move |d| d.iter_services(self_span.clone())
        })))
    }

    pub fn span(&self, parent: tracing::Span) -> tracing::Span {
        debug_span!(parent: parent, "device", device = self.name())
    }
}

impl Device {
    pub fn name(&self) -> &str {
        if self.friendly_name.is_empty() {
            return &self.device_type;
        }
        &self.friendly_name
    }
}

#[derive(Clone, Debug, Deserialize, Default, PartialEq, Eq)]
pub struct ServiceList {
    #[serde(rename = "service", default)]
    pub services: Vec<Service>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Service {
    #[serde(rename = "serviceType")]
    pub service_type: String,
    #[serde(rename = "controlURL")]
    pub control_url: String,
    #[serde(rename = "SCPDURL")]
    pub scpd_url: String,
    #[serde(rename = "eventSubURL", default)]
    pub event_sub_url: Option<String>,
}

impl Service {
    pub fn span(&self, parent: tracing::Span) -> tracing::Span {
        debug_span!(parent: parent, "service", url = self.control_url)
    }
}

#[derive(Debug)]
struct UpnpEndpoint {
    discover_response: UpnpDiscoverResponse,
    data: RootDesc,
    nics: Vec<NetworkInterface>,
    /// Those that ports are forwarded with (`connected_ones`).
    services: Vec<WanService>,
}

impl UpnpEndpoint {
    fn location(&self) -> &Url {
        &self.discover_response.location
    }

    fn span(&self) -> tracing::Span {
        debug_span!("upnp_endpoint", location = %self.location())
    }

    fn iter_services(&self) -> impl Iterator<Item = (tracing::Span, &Service)> + '_ {
        let self_span = self.span();
        self.data
            .devices
            .iter()
            .flat_map(move |d| d.iter_services(self_span.clone()))
    }

    fn my_local_ip(&self) -> anyhow::Result<IpAddr> {
        let received_from = self.discover_response.received_from;
        let local_ip = get_local_ip_relative_to(received_from, &self.nics)
            .with_context(|| format!("can't determine local IP relative to {received_from}"))?;
        Ok(local_ip)
    }

    /// Where the ports are forwarded to.
    fn local(&self, ip: IpAddr, bound: bool) -> LocalIp {
        LocalIp {
            router: (!bound).then_some(self.discover_response.received_from),
            last: ip,
        }
    }

    /// Every service of the device that forwards ports.
    fn wan_services(&self) -> Vec<WanService> {
        let mut found: Vec<WanService> = Vec::new();
        for (_, s) in self.iter_services() {
            let Some(kind) = WAN_SERVICE_TYPES.into_iter().find(|k| *k == s.service_type.trim()) else {
                continue;
            };
            match self.location().join(&s.control_url) {
                Ok(control_url) => {
                    let service = WanService { control_url, kind };
                    if !found.contains(&service) {
                        found.push(service);
                    }
                }
                Err(e) => debug!("bad control url: {e:#}"),
            }
        }
        found
    }
}

/// BoltTorrent: this computer's address, asked again at each renewal: after a new DHCP lease, or a
/// cable in place of Wi-Fi, the router was told the old one until the restart.
#[derive(Clone, Copy, Debug)]
struct LocalIp {
    /// The router it is looked up for; None: bound to an adapter, the address is that one's.
    router: Option<SocketAddr>,
    last: IpAddr,
}

impl LocalIp {
    fn now(&mut self) -> IpAddr {
        if let Some(router) = self.router
            && let Ok(nics) = NetworkInterface::show()
            && let Ok(ip) = get_local_ip_relative_to(router, &nics)
            && ip != self.last
        {
            debug!(old = %self.last, new = %ip, "this computer's address changed");
            self.last = ip;
        }
        self.last
    }
}

#[derive(Debug)]
pub struct UpnpDiscoverResponse {
    pub received_from: SocketAddr,
    pub location: Url,
}

pub async fn discover_services(location: Url) -> anyhow::Result<RootDesc> {
    discover_services_with(location, None).await
}

async fn discover_services_with(
    location: Url,
    http: Option<&dyn UpnpHttp>,
) -> anyhow::Result<RootDesc> {
    let (_, response) = send_request(lan_client()?.get(location.clone()), http).await?;
    trace!("received from {location}: {response}");
    let root_desc: RootDesc = quick_xml::de::from_str(&response)
        .context("failed to parse response body as xml")
        .inspect_err(|e| {
            debug!("failed to parse this XML: {response}. Error: {e:#}");
        })?;
    Ok(root_desc)
}

pub fn parse_upnp_discover_response(
    buf: &[u8],
    received_from: SocketAddr,
) -> anyhow::Result<UpnpDiscoverResponse> {
    let mut headers = [httparse::EMPTY_HEADER; 16];
    let mut resp = httparse::Response::new(&mut headers);
    resp.parse(buf).context("error parsing response")?;

    trace!(?resp, "parsed SSDP response");
    match resp.code {
        Some(200) => {}
        other => anyhow::bail!("bad response code {other:?}, expected 200"),
    }
    let mut location = None;
    for header in resp.headers {
        match header.name {
            "location" | "LOCATION" | "Location" => {
                location = Some(
                    std::str::from_utf8(header.value).context("bad utf-8 in location header")?,
                )
            }
            _ => continue,
        }
    }
    let location = location.context("missing location header")?;
    let location =
        Url::parse(location).with_context(|| format!("failed parsing location {location}"))?;
    Ok(UpnpDiscoverResponse {
        location,
        received_from,
    })
}

/// Searches for every one of `kinds`. A device that answers several searches, or twice, is told once.
pub async fn discover_once(
    tx: &UnboundedSender<UpnpDiscoverResponse>,
    kinds: &[&str],
    timeout: Duration,
    bind_device: Option<&BindDevice>,
) -> anyhow::Result<()> {
    // TODO: do we need IPv6 support here? I can't test it, don't have the hardware for it (router / IPv6 provider).
    let socket = UdpSocket::bind_udp(
        (Ipv4Addr::UNSPECIFIED, 0).into(),
        librqbit_dualstack_sockets::BindOpts {
            device: bind_device,
            ..Default::default()
        },
    )?;

    if let Some(ip) = bind_device.and_then(BindDevice::ipv4) {
        let system = socket.socket().context("no router stands behind a network of our own")?;
        socket2::SockRef::from(system).set_multicast_if_v4(&ip)?;
    }

    for kind in kinds {
        let message = make_ssdp_search_request(kind);
        socket
            .send_to(message.as_bytes(), SSDP_MULTICAST_IP)
            .await
            .with_context(|| format!("failed to send SSDP search request to {SSDP_MULTICAST_IP}"))?;
    }

    let mut buffer = [0; 2048];

    let timeout = tokio::time::sleep(timeout);
    let mut timed_out = false;
    tokio::pin!(timeout);

    let mut discovered = HashSet::new();

    while !timed_out {
        tokio::select! {
            _ = &mut timeout, if !timed_out => {
                timed_out = true;
            }
            Ok((len, addr)) = socket.recv_from(&mut buffer), if !timed_out => {
                let response = &buffer[..len];
                match parse_upnp_discover_response(response, addr) {
                    Ok(r) => {
                        if discovered.insert(r.location.clone()) {
                            tx.send(r)?;
                        }
                    },
                    Err(e) => warn!(response=?BStr::new(response), "failed to parse SSDP response: {e:#}"),
                };
            },
        }
    }

    debug!("discovered {} endpoints", discovered.len());
    Ok(())
}

pub struct UpnpPortForwarderOptions {
    pub lease_duration: Duration,
    pub discover_interval: Duration,
    pub discover_timeout: Duration,
}

impl Default for UpnpPortForwarderOptions {
    fn default() -> Self {
        Self {
            discover_interval: Duration::from_secs(60),
            discover_timeout: Duration::from_secs(10),
            lease_duration: Duration::from_secs(60),
        }
    }
}

pub struct UpnpPortForwarder {
    ports: Vec<u16>,
    opts: UpnpPortForwarderOptions,
    bind_device: Option<BindDevice>,
    http: Option<Arc<dyn UpnpHttp>>,
}

impl UpnpPortForwarder {
    pub fn new(
        ports: Vec<u16>,
        opts: Option<UpnpPortForwarderOptions>,
        bind_device: Option<BindDevice>,
    ) -> anyhow::Result<Self> {
        if ports.is_empty() {
            bail!("empty ports")
        }
        Ok(Self {
            ports,
            opts: opts.unwrap_or_default(),
            bind_device,
            http: None,
        })
    }

    pub fn with_http(mut self, http: Arc<dyn UpnpHttp>) -> Self {
        self.http = Some(http);
        self
    }

    async fn parse_endpoint(
        &self,
        discover_response: UpnpDiscoverResponse,
    ) -> anyhow::Result<UpnpEndpoint> {
        let services =
            discover_services_with(discover_response.location.clone(), self.http.as_deref())
                .await?;
        let nics = network_interface::NetworkInterface::show()
            .context("error listing network interfaces")?;
        let mut endpoint = UpnpEndpoint {
            discover_response,
            data: services,
            nics,
            services: Vec::new(),
        };
        endpoint.services = connected_ones(endpoint.wan_services(), self.http.as_deref()).await;
        Ok(endpoint)
    }

    async fn discover_once(
        &self,
        tx: &UnboundedSender<UpnpDiscoverResponse>,
    ) -> anyhow::Result<()> {
        discover_once(
            tx,
            &WAN_SERVICE_TYPES,
            self.opts.discover_timeout,
            self.bind_device.as_ref(),
        )
        .await
    }

    async fn discovery(&self, tx: UnboundedSender<UpnpDiscoverResponse>) -> anyhow::Result<()> {
        let mut discover_interval = tokio::time::interval(self.opts.discover_interval);
        discover_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

        // BoltTorrent (issue #77): said once, not every minute.
        let mut said = None;
        loop {
            discover_interval.tick().await;
            match self.discover_once(&tx).await {
                Ok(()) => said = None,
                Err(e) => {
                    let why = format!("{e:#}");
                    if said.as_ref() != Some(&why) {
                        warn!("failed to run SSDP/UPNP discovery: {why}");
                        said = Some(why);
                    }
                }
            }
        }
    }

    async fn manage_port(&self, service: &WanService, mut local_ip: LocalIp, port: u16) -> ! {
        let lease_duration = self.opts.lease_duration;
        let every = lease_duration / 2;
        let mut interval = tokio::time::interval(every);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut refused = Refused::default();
        let mut not_before = tokio::time::Instant::now();
        let mut asked_for = None;

        loop {
            interval.tick().await;
            // A new address is a new question, however often the old one was refused.
            let ip = local_ip.now();
            if asked_for.replace(ip) != Some(ip) {
                refused = Refused::default();
            } else if tokio::time::Instant::now() < not_before {
                continue;
            }
            let asked = forward_port(
                service,
                ip,
                port,
                lease_duration,
                self.http.as_deref(),
            );
            let answer = tokio::time::timeout(ANSWER, asked)
                .await
                .unwrap_or_else(|_| Err(anyhow::anyhow!("no answer in {} s", ANSWER.as_secs())));
            match answer {
                Ok(None) => {
                    if !refused.told.is_empty() {
                        info!("the router forwards port {port} now");
                    }
                    refused = Refused::default();
                }
                Err(e) => {
                    not_before = tokio::time::Instant::now();
                    if refused.silent() {
                        warn!("the router does not answer, port {port} is not forwarded: {e:#}. BoltTorrent keeps asking");
                    } else {
                        debug!("the router does not answer about port {port}: {e:#}");
                    }
                }
                Ok(Some(why)) => {
                    let (wait, news) = refused.again(&why, every);
                    // The tick itself may come a moment early.
                    not_before = tokio::time::Instant::now() + wait - Duration::from_secs(1).min(every / 2);
                    if news {
                        warn!(
                            "the router did not forward port {port}: {why}. BoltTorrent asks again, less and less often, at least once an hour"
                        );
                    } else {
                        debug!("the router did not forward port {port}: {why}");
                    }
                }
            }
        }
    }

    async fn manage_service(&self, service: WanService, local_ip: LocalIp) -> anyhow::Result<()> {
        futures::future::join_all(self.ports.iter().cloned().map(|port| {
            self.manage_port(&service, local_ip, port)
                .instrument(debug_span!("manage_port", port = port))
        }))
        .await;
        Ok(())
    }

    pub async fn run_forever(self) -> ! {
        let (discover_tx, mut discover_rx) = unbounded_channel();
        let discovery = self.discovery(discover_tx);

        let mut spawned_tasks = HashSet::<WanService>::new();

        let mut endpoints = FuturesUnordered::new();
        let mut service_managers = FuturesUnordered::new();

        tokio::pin!(discovery);

        loop {
            tokio::select! {
                _ = &mut discovery => {},
                r = discover_rx.recv() => {
                    let r = r.unwrap();
                    let location = r.location.clone();
                    endpoints.push(self.parse_endpoint(r).map_err(|e| {
                        debug!("error parsing endpoint: {e:#}");
                        e
                    }).instrument(debug_span!("parse endpoint", location=location.to_string())));
                },
                Some(Ok(endpoint)) = endpoints.next(), if !endpoints.is_empty() => {
                    let mut local_ip = None;
                    let mut bound = false;
                    if let Some(ip) = self.bind_device.as_ref().and_then(BindDevice::ipv4) {
                        local_ip = Some(IpAddr::V4(ip));
                        bound = true;
                    }
                    for service in &endpoint.services {
                        if spawned_tasks.contains(service) {
                            debug!("already spawned for {}", service.control_url);
                            continue;
                        }
                        let ip = match local_ip {
                            Some(ip) => ip,
                            None => {
                                match endpoint.my_local_ip() {
                                    Ok(ip) => {
                                        local_ip = Some(ip);
                                        ip
                                    },
                                    Err(e) => {
                                        warn!("failed to determine local IP for endpoint at {}: {:#}", endpoint.location(), e);
                                        break;
                                    }
                                }
                            }
                        };
                        spawned_tasks.insert(service.clone());
                        let local = endpoint.local(ip, bound);
                        let span = debug_span!(parent: endpoint.span(), "service", url = %service.control_url);
                        service_managers.push(self.manage_service(service.clone(), local).instrument(span))
                    }
                },
                _ = service_managers.next(), if !service_managers.is_empty() => {

                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use quick_xml::de::from_str;

    use super::*;

    const FAULT: &str = r#"<?xml version="1.0"?>
<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body><s:Fault>
<faultcode>s:Client</faultcode><faultstring>UPnPError</faultstring>
<detail><UPnPError xmlns="urn:schemas-upnp-org:control-1-0"><errorCode>718</errorCode>
<errorDescription>Conflict In
   Mapping Entry</errorDescription></UPnPError></detail></s:Fault></s:Body></s:Envelope>"#;

    fn ip_service(url: &str) -> WanService {
        WanService { control_url: Url::parse(url).unwrap(), kind: WAN_SERVICE_TYPES[0] }
    }

    fn endpoint(device: &str) -> UpnpEndpoint {
        UpnpEndpoint {
            discover_response: UpnpDiscoverResponse {
                received_from: "192.168.1.1:1900".parse().unwrap(),
                location: Url::parse("http://192.168.1.1:49152/root.xml").unwrap(),
            },
            data: from_str(device).unwrap(),
            nics: Vec::new(),
            services: Vec::new(),
        }
    }

    /// A router that writes down what it is asked: the SOAPAction and the body. Of its connections
    /// the one whose address has `up` in it is connected.
    #[derive(Default)]
    struct Asked {
        up: &'static str,
        calls: Arc<std::sync::Mutex<Vec<(String, String)>>>,
    }

    impl UpnpHttp for Asked {
        fn request(&self, r: reqwest::Request) -> BoxFuture<'static, anyhow::Result<(u16, String)>> {
            let action = r.headers()["SOAPAction"].to_str().unwrap().to_owned();
            let body = String::from_utf8(r.body().unwrap().as_bytes().unwrap().to_vec()).unwrap();
            let is_up = !self.up.is_empty() && r.url().path().contains(self.up);
            let status = if is_up { "Connected" } else { "Disconnected" };
            let answer = if action.contains("GetStatusInfo") {
                format!("<u:GetStatusInfoResponse><NewConnectionStatus>{status}</NewConnectionStatus></u:GetStatusInfoResponse>")
            } else {
                String::new()
            };
            self.calls.lock().unwrap().push((action, body));
            Box::pin(async move { Ok((200, answer)) })
        }
    }

    /// Issues #130 and #156: the router is asked by the service it has, and the entry in its list
    /// says whose it is.
    #[tokio::test]
    async fn a_port_is_asked_for_by_the_service_that_was_found() {
        let ppp = include_str!("resources/test/devices-ppp.xml");
        for (device, kind) in [
            (include_str!("resources/test/devices-0.xml").to_owned(), WAN_SERVICE_TYPES[0]),
            (
                include_str!("resources/test/devices-0.xml").replace("WANIPConnection:1<", "WANIPConnection:2<"),
                WAN_SERVICE_TYPES[1],
            ),
            // Only the connection that dials in.
            (ppp.replace("service:WANIPConnection:1", "service:Other:1"), WAN_SERVICE_TYPES[2]),
        ] {
            let router = Asked::default();
            let services = connected_ones(endpoint(&device).wan_services(), Some(&router)).await;
            assert_eq!(services.iter().map(|s| s.kind).collect::<Vec<_>>(), [kind]);
            assert!(router.calls.lock().unwrap().is_empty(), "there is nothing to choose from");
            let ip = IpAddr::from([192, 168, 1, 2]);
            let lease = Duration::from_secs(60);
            assert_eq!(forward_port(&services[0], ip, 49774, lease, Some(&router)).await.unwrap(), None);
            let (action, body) = router.calls.lock().unwrap().pop().unwrap();
            assert_eq!(action, format!("\"{kind}#AddPortMapping\""));
            assert!(body.contains(&format!("<u:AddPortMapping xmlns:u=\"{kind}\">")), "{body}");
            let name = "<NewPortMappingDescription>BoltTorrent (TCP 49774)</NewPortMappingDescription>";
            assert!(body.contains(name), "{body}");
            assert!(body.contains("<NewInternalClient>192.168.1.2</NewInternalClient>"), "{body}");
        }
    }

    /// Of two connections the one in use; when none says so, both.
    #[tokio::test]
    async fn of_two_connections_the_connected_one_is_asked() {
        let device = include_str!("resources/test/devices-ppp.xml");
        for (up, wanted) in [
            ("ppp", vec![WAN_SERVICE_TYPES[2]]),
            ("ipc", vec![WAN_SERVICE_TYPES[0]]),
            ("", vec![WAN_SERVICE_TYPES[0], WAN_SERVICE_TYPES[2]]),
        ] {
            let router = Asked { up, ..Default::default() };
            let services = connected_ones(endpoint(device).wan_services(), Some(&router)).await;
            assert_eq!(services.iter().map(|s| s.kind).collect::<Vec<_>>(), wanted, "{up}");
            assert_eq!(router.calls.lock().unwrap().len(), 2);
        }
    }

    #[test]
    fn the_routers_reason_is_told() {
        assert_eq!(
            refusal(500, FAULT),
            "HTTP 500, error 718 Conflict In Mapping Entry, the port is forwarded to another device already"
        );
        let own = "<e:errorCode xmlns:e='x'>501</e:errorCode>";
        assert!(refusal(500, own).starts_with("HTTP 500, error 501, it did not do it"));
        assert_eq!(refusal(500, "<faultstring>No</faultstring>"), "HTTP 500, No");
        for nothing in ["", "Internal Server Error", "<errorCode></errorCode>", "<errorCode"] {
            assert_eq!(refusal(500, nothing), "HTTP 500, the router gave no reason");
        }
        let long = format!("<errorDescription>{}</errorDescription>", "x".repeat(5000));
        assert!(refusal(500, &long).len() < 300);
    }

    /// Issue #77: 370 warnings of one refusal in a session.
    #[test]
    fn a_router_that_refuses_is_asked_less_often_and_told_of_once() {
        let half_minute = Duration::from_secs(30);
        let mut refused = Refused::default();
        let mut waits = Vec::new();
        let mut told = 0;
        for _ in 0..12 {
            let (wait, news) = refused.again("HTTP 500", half_minute);
            waits.push(wait.as_secs());
            told += u32::from(news);
        }
        assert_eq!(waits, [30, 60, 120, 240, 480, 960, 1920, 3600, 3600, 3600, 3600, 3600]);
        assert_eq!(told, 1);
        assert!(refused.again("HTTP 500, error 718", half_minute).1, "another reason is news");
    }

    /// Its answers in turn: the port is asked for again after a refusal, and kept once it is given.
    #[tokio::test(start_paused = true)]
    async fn a_refusal_is_not_the_end() {
        struct Router(Arc<std::sync::atomic::AtomicU32>);
        impl UpnpHttp for Router {
            fn request(&self, _: reqwest::Request) -> BoxFuture<'static, anyhow::Result<(u16, String)>> {
                let n = self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Box::pin(async move { Ok(if n < 3 { (500, FAULT.to_owned()) } else { (200, String::new()) }) })
            }
        }
        let asked = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let pf = UpnpPortForwarder::new(vec![4240], None, None).unwrap().with_http(Arc::new(Router(asked.clone())));
        let ip = LocalIp { router: None, last: IpAddr::from([192, 168, 1, 2]) };
        let service = ip_service("http://192.168.1.1/ctl");
        let after = |secs| tokio::time::sleep(Duration::from_secs(secs));
        let count = || asked.load(std::sync::atomic::Ordering::SeqCst);
        tokio::select! {
            _ = pf.manage_port(&service, ip, 4240) => unreachable!(),
            _ = async {
                after(5).await;
                assert_eq!(count(), 1);
                after(30).await;
                assert_eq!(count(), 2, "half a minute later");
                after(30).await;
                assert_eq!(count(), 2, "then a whole one");
                after(30).await;
                assert_eq!(count(), 3);
                after(120).await;
                assert_eq!(count(), 4, "and it is given");
                after(60).await;
                assert_eq!(count(), 6, "the forwarding is kept alive as before");
            } => {}
        }
    }

    /// A router that restarts, or a laptop away from home, is no refusal: within half a minute of its
    /// return it is asked, as before there was a longer wait.
    #[tokio::test(start_paused = true)]
    async fn a_router_that_does_not_answer_is_asked_as_often_as_ever() {
        struct Router(Arc<std::sync::atomic::AtomicU32>);
        impl UpnpHttp for Router {
            fn request(&self, _: reqwest::Request) -> BoxFuture<'static, anyhow::Result<(u16, String)>> {
                let n = self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Box::pin(async move {
                    match n {
                        // It goes off in the middle of the fifth question and stays away.
                        4 => std::future::pending().await,
                        5..100 => bail!("nobody there"),
                        _ => Ok((500, FAULT.to_owned())),
                    }
                })
            }
        }
        let asked = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let pf = UpnpPortForwarder::new(vec![4240], None, None).unwrap().with_http(Arc::new(Router(asked.clone())));
        let ip = LocalIp { router: None, last: IpAddr::from([192, 168, 1, 2]) };
        let service = ip_service("http://192.168.1.1/ctl");
        let after = |secs| tokio::time::sleep(Duration::from_secs(secs));
        let count = || asked.load(std::sync::atomic::Ordering::SeqCst);
        tokio::select! {
            _ = pf.manage_port(&service, ip, 4240) => unreachable!(),
            _ = async {
                after(455).await;
                assert_eq!(count(), 5, "refused at 0, 30, 90 and 210 s, and asked again at 450");
                after(600).await;
                assert_eq!(count(), 25, "every half a minute while it is away");
                after(75 * 30).await;
                assert_eq!(count(), 100);
                after(30).await;
                assert_eq!(count(), 101, "it is back and refuses");
                after(30).await;
                assert_eq!(count(), 102, "the waits begin anew");
                after(30).await;
                assert_eq!(count(), 102, "and grow");
            } => {}
        }
    }

    #[test]
    fn a_router_that_comes_and_goes_is_told_of_once() {
        let every = Duration::from_secs(30);
        let mut refused = Refused::default();
        assert!(refused.again("HTTP 500", every).1);
        assert!(refused.silent());
        assert!(!refused.again("HTTP 500", every).1);
        assert!(!refused.silent());
    }

    #[test]
    fn test_parse_root_desc() {
        let actual = from_str::<RootDesc>(include_str!("resources/test/devices-0.xml")).unwrap();
        let expected = RootDesc {
            devices: vec![Device {
                device_type: "urn:schemas-upnp-org:device:InternetGatewayDevice:1".into(),
                friendly_name: "ARRIS TG3492LG".into(),
                service_list: ServiceList {
                    services: vec![Service {
                        service_type: "urn:schemas-upnp-org:service:Layer3Forwarding:1".into(),
                        control_url: "/upnp/control/Layer3Forwarding".into(),
                        scpd_url: "/Layer3ForwardingSCPD.xml".into(),
                        event_sub_url: Some("/upnp/event/Layer3Forwarding".into()),
                    }],
                },
                device_list: DeviceList {
                    devices: vec![Device {
                        device_type: "urn:schemas-upnp-org:device:WANDevice:1".into(),
                        friendly_name: "WANDevice:1".into(),
                        service_list: ServiceList {
                            services: vec![Service {
                                service_type:
                                    "urn:schemas-upnp-org:service:WANCommonInterfaceConfig:1".into(),
                                control_url: "/upnp/control/WANCommonInterfaceConfig0".into(),
                                scpd_url: "/WANCommonInterfaceConfigSCPD.xml".into(),
                                event_sub_url: Some("/upnp/event/WANCommonInterfaceConfig0".into()),
                            }],
                        },
                        device_list: DeviceList {
                            devices: vec![Device {
                                device_type: "urn:schemas-upnp-org:device:WANConnectionDevice:1"
                                    .into(),
                                friendly_name: "WANConnectionDevice:1".into(),
                                service_list: ServiceList {
                                    services: vec![Service {
                                        service_type:
                                            "urn:schemas-upnp-org:service:WANIPConnection:1".into(),
                                        control_url: "/upnp/control/WANIPConnection0".into(),
                                        scpd_url: "/WANIPConnectionServiceSCPD.xml".into(),
                                        event_sub_url: Some("/upnp/event/WANIPConnection0".into()),
                                    }],
                                },
                                device_list: DeviceList { devices: vec![] },
                            }],
                        },
                    }],
                },
            }],
        };
        assert_eq!(actual, expected);
    }
}
