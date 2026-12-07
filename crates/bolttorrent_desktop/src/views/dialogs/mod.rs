//! The dialogs of the window: add (gate), create, remove, add peers and the log. Each is a view
//! that draws nothing while closed; the model's fields say which is open (`gate`, `create_open`,
//! `removing`, `add_peers_for`, `logs_open`). Settings, RSS and search have modules of their own.

pub mod add_peers;
pub mod create;
pub mod gate;
pub mod logs;
pub mod remove;
