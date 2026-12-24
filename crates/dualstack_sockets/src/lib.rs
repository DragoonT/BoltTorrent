#[cfg(test)]
mod tests;

mod bind_device;
mod connect;
mod error;
#[cfg(target_os = "linux")]
mod held_port;
mod multicast;
mod traits;
mod virt;
pub use error::{Error, Result};
#[cfg(target_os = "linux")]
pub use held_port::HeldPort;
#[cfg(target_os = "linux")]
pub use bind_device::route_from;

pub mod addr;
pub mod socket;

pub use bind_device::BindDevice;
pub use bind_device::{AdapterSummary, ipv4_default_gateway, ipv4_default_route, list_adapters};
pub use connect::{ConnectOpts, tcp_connect};
pub use multicast::{MulticastOpts, MulticastUdpSocket};
pub use socket::BindOpts;
pub use traits::PollSendToVectored;
pub use virt::{
    Duplex, Registration, TcpListener, TcpStream, UdpSocket, VIRTUAL, VirtualListener, VirtualNet, VirtualState, VirtualStream,
    VirtualUdp, register, virtual_net,
};

#[cfg(feature = "axum")]
pub use socket::axum::WrappedSocketAddr;
