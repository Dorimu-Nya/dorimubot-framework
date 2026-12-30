//! 以 Webhook 为主要接入方式的 QQ 机器人开发框架核心库。

mod app;
mod config;
mod dispatching;
mod event_handler;
mod event_registry;
pub mod events;
mod registering;
pub mod serve_adapter;

pub use app::{QQApiClient, QQBot};
pub use config::{CredentialConfig, QQBotConfig};
pub use event_handler::EventHandler;
pub use qqbot_rust_sdk;
pub use serve_adapter::{
    DispatchHandleFn, DispatchHandleFuture, ListeningConfig, ServeAdapter, SubscribingConfig,
};
