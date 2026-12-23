//! Desktop notifications on Linux over D-Bus (`org.freedesktop.Notifications`),
//! shaped like `tauri_winrt_notification::Toast` so `notify` keeps one code path.
//!
//! Uses a single shared session D-Bus connection and one background signal listener that routes
//! `ActionInvoked` (including body clicks via `"default"`) and `NotificationClosed` by ID.

use std::{
    collections::HashMap,
    convert::Infallible,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

use parking_lot::Mutex;
use zbus::zvariant::Value;

type Activated = Arc<dyn Fn(Option<String>) -> Result<(), Infallible> + Send + Sync>;

pub enum IconCrop {
    Square,
}

pub enum Duration {
    Long,
}

struct SharedBus {
    conn: zbus::blocking::Connection,
    callbacks: Arc<Mutex<HashMap<u32, Activated>>>,
}

fn shared_bus() -> Result<&'static SharedBus, String> {
    static BUS: OnceLock<Result<SharedBus, String>> = OnceLock::new();
    let res = BUS.get_or_init(|| {
        let conn = zbus::blocking::Connection::session().map_err(|e| e.to_string())?;
        let callbacks: Arc<Mutex<HashMap<u32, Activated>>> = Arc::default();
        let listener_conn = conn.clone();
        let listener_cbs = callbacks.clone();
        let _ = std::thread::Builder::new()
            .name("bolttorrent-notify".into())
            .spawn(move || listen_signals(listener_conn, listener_cbs));
        Ok(SharedBus { conn, callbacks })
    });
    res.as_ref().map_err(Clone::clone)
}

fn listen_signals(
    conn: zbus::blocking::Connection,
    callbacks: Arc<Mutex<HashMap<u32, Activated>>>,
) {
    let Ok(proxy) = zbus::blocking::Proxy::new(
        &conn,
        "org.freedesktop.Notifications",
        "/org/freedesktop/Notifications",
        "org.freedesktop.Notifications",
    ) else {
        return;
    };
    let Ok(signals) = proxy.receive_all_signals() else {
        return;
    };
    for msg in signals {
        let header = msg.header();
        match header.member().map(|m| m.as_str()) {
            Some("ActionInvoked") => {
                if let Ok((id, action_key)) = msg.body().deserialize::<(u32, String)>()
                    && let Some(cb) = callbacks.lock().remove(&id)
                {
                    let arg = (action_key != "default").then_some(action_key);
                    let Ok(()) = cb(arg);
                }
            }
            Some("NotificationClosed") => {
                if let Ok((id, _reason)) = msg.body().deserialize::<(u32, u32)>() {
                    callbacks.lock().remove(&id);
                }
            }
            _ => {}
        }
    }
}

#[derive(Clone)]
pub struct Toast {
    title: String,
    text: String,
    icon: Option<PathBuf>,
    timeout_ms: i32,
    /// `(label, action_id)` pairs.
    buttons: Vec<(String, String)>,
    activated: Option<Activated>,
}

impl Toast {
    pub fn new(_app: &str) -> Self {
        Self {
            title: String::new(),
            text: String::new(),
            icon: None,
            timeout_ms: -1,
            buttons: Vec::new(),
            activated: None,
        }
    }

    pub fn title(mut self, title: &str) -> Self {
        self.title = title.to_owned();
        self
    }

    pub fn text1(mut self, text: &str) -> Self {
        self.text = text.to_owned();
        self
    }

    pub fn icon(mut self, path: &Path, _: IconCrop, _: &str) -> Self {
        self.icon = Some(path.to_path_buf());
        self
    }

    pub fn duration(mut self, _: Duration) -> Self {
        // 0 requests a persistent notification until dismissed or acted upon.
        self.timeout_ms = 0;
        self
    }

    pub fn add_button(mut self, label: &str, id: &str) -> Self {
        self.buttons.push((label.to_owned(), id.to_owned()));
        self
    }

    pub fn on_activated(
        mut self,
        f: impl Fn(Option<String>) -> Result<(), Infallible> + Send + Sync + 'static,
    ) -> Self {
        self.activated = Some(Arc::new(f));
        self
    }

    /// Sends the notification over the shared session D-Bus connection.
    pub fn show(self) -> Result<(), String> {
        let bus = shared_bus()?;
        let app_icon = self
            .icon
            .as_deref()
            .and_then(|p| p.to_str())
            .unwrap_or("bolttorrent");

        // FreeDesktop Notifications expects alternating `[action_key, label, ...]`.
        let mut actions: Vec<&str> = Vec::with_capacity(self.buttons.len() * 2 + 2);
        if self.activated.is_some() {
            // Register `"default"` so clicking the notification body triggers the callback.
            actions.push("default");
            actions.push("Open");
        }
        for (label, id) in &self.buttons {
            actions.push(id.as_str());
            actions.push(label.as_str());
        }

        let mut hints: HashMap<&str, Value<'_>> = HashMap::new();
        hints.insert("desktop-entry", Value::from("bolttorrent"));

        let reply = bus
            .conn
            .call_method(
                Some("org.freedesktop.Notifications"),
                "/org/freedesktop/Notifications",
                Some("org.freedesktop.Notifications"),
                "Notify",
                &(
                    "BoltTorrent",
                    0u32,
                    app_icon,
                    self.title.as_str(),
                    self.text.as_str(),
                    &actions,
                    &hints,
                    self.timeout_ms,
                ),
            )
            .map_err(|e| e.to_string())?;

        let id: u32 = reply.body().deserialize().map_err(|e| e.to_string())?;
        if let Some(cb) = self.activated {
            let mut map = bus.callbacks.lock();
            // Bound the map if a notification daemon never emits `NotificationClosed`.
            if map.len() >= 128 {
                map.clear();
            }
            map.insert(id, cb);
        }
        Ok(())
    }
}
