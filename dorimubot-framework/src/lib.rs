//! All-in-one facade for DorimuBot Framework.

#[cfg(feature = "axum-webhook")]
mod runner;

pub use dorimubot_framework_core;

#[cfg(feature = "websocket")]
/// 启用 `websocket` feature 后，传入已注册处理器的机器人和事件位掩码。
/// ```no_run
/// use dorimubot_framework::{dorimubot_framework_core::QQBot, run_websocket};
/// async fn start(bot: QQBot) -> std::io::Result<()> {
///     run_websocket(bot, 1 << 25).await
/// }
/// ```
pub use dorimubot_framework_core::websocket::run_websocket;

#[cfg(feature = "axum-webhook")]
pub use runner::run_dorimubot;

#[cfg(feature = "axum-webhook")]
pub use dorimubot_axum;

#[cfg(feature = "commands")]
pub use dorimubot_commands;

#[cfg(feature = "commands-macros")]
pub use dorimubot_commands_macros;
