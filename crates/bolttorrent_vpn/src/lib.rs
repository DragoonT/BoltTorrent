//! Ways out of BoltTorrent's own, each a `VirtualNet` that a session is bound to as to an adapter:
//!
//! * [`wg`]: a WireGuard tunnel inside the program, from the file a VPN provider gives. No adapter, no
//!   driver, no administrator: the encryption is boringtun's, TCP is smoltcp's, and what the tunnel
//!   sends is one ordinary UDP connection to the server.
//! * [`socks`]: a SOCKS5 proxy, such as the VPN programs of VLESS or Hysteria open on this computer.
//!
//! Neither changes anything in the system, and nothing falls back to the ordinary network: a socket
//! here exists only inside its network.

use std::net::SocketAddr;

mod ask;
pub mod conf;
mod disguise;
mod port;
pub mod socks;
mod stack;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
#[cfg(test)]
mod tests;
pub mod wg;

pub use ask::seen_address;
pub use conf::Conf;

/// Servers for names when nobody named any.
fn public_dns(ipv4: bool) -> Vec<SocketAddr> {
    if ipv4 {
        vec![([1, 1, 1, 1], 53).into(), ([8, 8, 8, 8], 53).into()]
    } else {
        vec!["[2606:4700:4700::1111]:53".parse().expect("an address"), "[2001:4860:4860::8888]:53".parse().expect("an address")]
    }
}
