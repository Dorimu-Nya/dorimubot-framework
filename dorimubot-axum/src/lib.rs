use axum::http::StatusCode;
use axum::routing::any;
use axum::{Json, Router};
use dorimubot_framework_core::qqbot_rust_sdk::events::payload::payload::WebhookPayload;
use dorimubot_framework_core::{DispatchHandleFn, ListeningConfig, ServeAdapter};
use std::sync::Arc;
use tracing::{error, info};

/// 基于 Axum 的 Webhook 服务适配器。
#[derive(Clone, Default)]
pub struct AxumWebhookAdapter {
    listening: ListeningConfig,
    base_router: Option<Router>,
}

impl AxumWebhookAdapter {
    /// 使用指定的监听配置创建 Axum Webhook 适配器。
    pub fn new(listening: ListeningConfig) -> Self {
        Self {
            listening,
            base_router: None,
        }
    }

    /// 指定基础 Axum 路由，Webhook 路由将挂载在其上。
    pub fn with_router(mut self, router: Router) -> Self {
        self.base_router = Some(router);
        self
    }

    /// 设置监听地址，如 `0.0.0.0:3000`。
    pub fn bind_addr(mut self, bind_addr: impl Into<String>) -> Self {
        self.listening = self.listening.bind_addr(bind_addr);
        self
    }

    /// 设置 Webhook 路径，如 `/webhook`。
    pub fn webhook_path(mut self, webhook_path: impl Into<String>) -> Self {
        self.listening = self.listening.webhook_path(webhook_path);
        self
    }

    fn build_router(self, dispatch_fn: DispatchHandleFn) -> Router {
        let base_router = self.base_router.unwrap_or_default();
        base_router.route(
            &self.listening.webhook_path,
            any(move |body: String| {
                let dispatch_fn = Arc::clone(&dispatch_fn);
                async move {
                    // 不确定是否可能字段可能空的情况导致的序列化失败又log不出来，所以暂时先这么设计
                    let payload = match Json::<WebhookPayload>::from_bytes(body.as_bytes()) {
                        Ok(Json(payload)) => payload,
                        Err(err) => {
                            error!(
                                error = %err,
                                raw = %body,
                                "Webhook JSON 解析失败"
                            );
                            return Err(StatusCode::INTERNAL_SERVER_ERROR);
                        }
                    };

                    Ok(Json(dispatch_fn(payload).await))
                }
            }),
        )
    }
}

impl ServeAdapter for AxumWebhookAdapter {
    async fn serve(self, dispatch_fn: DispatchHandleFn) -> std::io::Result<()> {
        let _ = tracing_subscriber::fmt::try_init();

        let bind_addr = self.listening.bind_addr.clone();
        let router = self.build_router(dispatch_fn);

        let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
        info!("Listening on {}", bind_addr);
        axum::serve(listener, router).await
    }
}
