//! All-in-one facade for DorimuBot Framework.

mod runner;

pub use dorimubot_framework_core;

pub use runner::{run_dorimubot, run_dorimubot_webhook, run_dorimubot_websocket};

#[cfg(feature = "axum-webhook")]
pub use dorimubot_axum;

#[cfg(feature = "tungstenite-websocket")]
pub use dorimubot_tungstenite;

#[cfg(feature = "commands")]
pub use dorimubot_commands;

#[cfg(feature = "commands-macros")]
pub use dorimubot_commands_macros;
