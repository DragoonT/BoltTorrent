//! Looking at the network adapter. The engine asks once a second whether it is still there.

use std::net::{Ipv4Addr, Ipv6Addr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterInfo {
    pub name: String,
    pub index: u32,
    pub ipv4: Option<Ipv4Addr>,
    pub ipv6: Option<Ipv6Addr>,
}

impl AdapterInfo {
    /// Human-readable address list for the UI.
    pub fn addresses(&self) -> String {
        let mut v = Vec::new();
        if let Some(a) = self.ipv4 {
            v.push(a.to_string());
        }
        if let Some(a) = self.ipv6 {
            v.push(a.to_string());
        }
        v.join(", ")
    }
}

/// Tells whether the adapter is usable right now. `Err` carries the reason in plain words.
pub trait AdapterProbe: Send + Sync + 'static {
    fn probe(&self) -> Result<AdapterInfo, String>;
}

/// The real thing: asks Windows.
pub struct SystemProbe {
    name: String,
}

impl SystemProbe {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

#[cfg(windows)]
impl AdapterProbe for SystemProbe {
    fn probe(&self) -> Result<AdapterInfo, String> {
        use librqbit::dualstack::{BindDevice, Error};
        match BindDevice::new_from_name(&self.name) {
            Ok(bd) => Ok(AdapterInfo {
                name: bd.name().to_owned(),
                index: bd.index().get(),
                ipv4: bd.ipv4(),
                ipv6: bd.ipv6(),
            }),
            Err(Error::AdapterNotFound(_)) => Err(format!("адаптер «{}» не найден", self.name)),
            Err(Error::AdapterDown(_)) => Err(format!("адаптер «{}» отключён", self.name)),
            Err(Error::AdapterNoAddress(..)) => {
                Err(format!("у адаптера «{}» нет IP-адреса", self.name))
            }
            Err(e) => Err(format!("адаптер «{}»: {e}", self.name)),
        }
    }
}

#[cfg(not(windows))]
impl AdapterProbe for SystemProbe {
    fn probe(&self) -> Result<AdapterInfo, String> {
        Err("привязка к адаптеру реализована только для Windows".to_owned())
    }
}
