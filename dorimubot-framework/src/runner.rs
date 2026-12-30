use std::sync::Arc;

use dorimubot_framework_core::{ListeningConfig, QQBot, ServeAdapter, SubscribingConfig};

/// 启动 dorimubot
pub async fn run_dorimubot(bot: QQBot, adapter: impl ServeAdapter) -> std::io::Result<()> {
    let bot = Arc::new(bot);
    adapter
        .serve(Arc::new(move |payload| {
            let bot = Arc::clone(&bot);
            Box::pin(async move { bot.webhook_handler(payload).await })
        }))
        .await
}

/// 使用 Webhook 模式启动。将会根据已启用的Feature自动组装Adapter
#[allow(unreachable_code, unused_variables)]
pub async fn run_dorimubot_webhook(
    bot: QQBot,
    listening_config: ListeningConfig,
) -> std::io::Result<()> {
    #[cfg(feature = "axum-webhook")]
    {
        let adapter = dorimubot_axum::AxumWebhookAdapter::new(listening_config);
        return run_dorimubot(bot, adapter).await;
    }

    unreachable!("未启用任何 Webhook 适配器 feature（例如 `axum-webhook`）")
}

/// 使用 Websocket 模式启动。将会根据已启用的Feature自动组装Adapter
#[allow(unreachable_code, unused_variables)]
pub async fn run_dorimubot_websocket(
    bot: QQBot,
    subscribing_config: SubscribingConfig,
) -> std::io::Result<()> {
    #[cfg(feature = "tungstenite-websocket")]
    {
        let adapter = dorimubot_tungstenite::TungsteniteWebSocketAdapter::new(
            bot.credential().clone(),
            subscribing_config,
        );
        return run_dorimubot(bot, adapter).await;
    }

    unreachable!("未启用任何 WebSocket 适配器 feature（例如 `tungstenite-websocket`）")
}