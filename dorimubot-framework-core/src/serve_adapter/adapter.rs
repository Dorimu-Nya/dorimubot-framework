use qqbot_rust_sdk::events::payload::payload::WebhookPayload;
use qqbot_rust_sdk::events::validation::ValidationResponse;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// Webhook 事件分发函数返回的异步 Future。
pub type DispatchHandleFuture =
    Pin<Box<dyn Future<Output = Option<ValidationResponse>> + Send + 'static>>;

/// 处理单次 Webhook 载荷的异步分发函数。
pub type DispatchHandleFn =
    Arc<dyn Fn(WebhookPayload) -> DispatchHandleFuture + Send + Sync>;

/// 机器人事件接入服务的统一适配接口。
pub trait ServeAdapter {
    fn serve(
        self,
        dispatch_fn: DispatchHandleFn,
    ) -> impl Future<Output = std::io::Result<()>> + Send;
}
