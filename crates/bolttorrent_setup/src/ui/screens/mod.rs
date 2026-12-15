//! One small module per screen. Each turns the state into a `kit::Page` (body and buttons) and
//! wires the buttons to `SetupView`'s actions; none knows the engine. A picked look replaces these
//! and `kit`, nothing else.

pub mod change;
pub mod done;
pub mod maintenance;
pub mod options;
pub mod problem;
pub mod progress;
pub mod uninstall;
pub mod welcome;
