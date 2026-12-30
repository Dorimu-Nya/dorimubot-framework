use dorimubot_framework_core::qqbot_rust_sdk::events::payload::payload::{
    DispatchPayload, WebhookPayload,
};
use dorimubot_framework_core::{CredentialConfig, DispatchHandleFn, ServeAdapter, SubscribingConfig};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::{
    sync::mpsc,
    time::{timeout, Instant},
};
use tokio_tungstenite::tungstenite::Message;
use tracing::{info, warn};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
const LIMIT: Duration = Duration::from_secs(15);

/// 基于 Tungstenite 的 WebSocket 网关服务适配器。
#[derive(Clone, Default)]
pub struct TungsteniteWebSocketAdapter {
    credential: CredentialConfig,
    subscribing: SubscribingConfig,
}

impl TungsteniteWebSocketAdapter {
    /// 使用指定的应用凭据和事件订阅配置创建 WebSocket 适配器。
    pub fn new(credential: CredentialConfig, subscribing: SubscribingConfig) -> Self {
        Self {
            credential,
            subscribing,
        }
    }

    /// 设置 QQ 应用凭据。
    pub fn credential(mut self, credential: CredentialConfig) -> Self {
        self.credential = credential;
        self
    }

    /// 设置事件订阅配置。
    pub fn subscribing(mut self, subscribing: SubscribingConfig) -> Self {
        self.subscribing = subscribing;
        self
    }
}

impl ServeAdapter for TungsteniteWebSocketAdapter {
    /// 使用应用凭据连接 QQ 生产网关，按订阅配置计算 `intents` 位掩码。
    /// 断线时自动重试。取消此 future 即停止接收和分发事件。
    async fn serve(self, dispatch_fn: DispatchHandleFn) -> std::io::Result<()> {
        let _ = tracing_subscriber::fmt::try_init();

        let credential = self.credential;
        let intents = self.subscribing.intents();
        if credential.app_id.trim().is_empty() || credential.secret.trim().is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "缺少 QQ 应用凭据",
            ));
        }
        let mut cached = None;
        let client = reqwest::Client::new();
        let (tx, mut rx) = mpsc::channel::<DispatchPayload>(128);
        let worker = async move {
            while let Some(event) = rx.recv().await {
                dispatch_fn(WebhookPayload::Dispatch(event)).await;
            }
        };
        tokio::pin!(worker);
        let mut session = Session::default();
        let mut delay = 1u64;
        loop {
            let start = Instant::now();
            tokio::select! {
                _ = &mut worker => return Err(std::io::Error::other("事件处理任务退出")),
                result = connect(&client, &credential, &mut cached, &tx, &mut session, intents) => {
                    if start.elapsed() >= Duration::from_secs(120) {
                        delay = 1;
                    }
                    if let Err(e) = result {
                        warn!("网关断开: {e}，{delay} 秒后重试");
                    }
                }
            }
            tokio::time::sleep(Duration::from_secs(delay)).await;
            delay = (delay * 2).min(60);
        }
    }
}

#[derive(Default)]
struct Session {
    id: Option<String>,
    seq: Option<u64>,
}

impl Session {
    fn auth(&self, token: &str, intents: u64) -> Value {
        let token = format!("QQBot {token}");
        match (&self.id, self.seq) {
            (Some(id), Some(seq)) => json!({"op":6,"d":{"token":token,"session_id":id,"seq":seq}}),
            _ => json!({"op":2,"d":{"token":token,"intents":intents,"properties":{
                "$os":std::env::consts::OS,"$browser":"dorimubot","$device":"dorimubot"
            }}}),
        }
    }

    fn heartbeat(&self) -> Value {
        json!({"op":1,"d":self.seq})
    }
}

async fn connect(
    client: &reqwest::Client,
    credential: &CredentialConfig,
    cached: &mut Option<(String, Instant)>,
    tx: &mpsc::Sender<DispatchPayload>,
    session: &mut Session,
    intents: u64,
) -> Result<()> {
    let now = Instant::now();
    if !matches!(cached,Some((_,expiry)) if *expiry>now) {
        let data = client
            .post("https://bots.qq.com/app/getAppAccessToken")
            .timeout(LIMIT)
            .json(&json!({"appId":credential.app_id,"clientSecret":credential.secret}))
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;
        let token = data["access_token"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or("获取令牌失败")?;
        let ttl = data["expires_in"]
            .as_u64()
            .or_else(|| data["expires_in"].as_str()?.parse().ok())
            .unwrap_or(0);
        *cached = Some((
            token.to_owned(),
            now.checked_add(Duration::from_secs(ttl.saturating_sub(60)))
                .unwrap_or(now),
        ));
    }
    let token = &cached.as_ref().ok_or("缺少令牌")?.0;
    let gateway = client
        .get("https://api.sgroup.qq.com/gateway")
        .timeout(LIMIT)
        .header("Authorization", format!("QQBot {token}"))
        .send()
        .await?;
    if gateway.status() == reqwest::StatusCode::UNAUTHORIZED {
        *cached = None;
        return Err("访问令牌已失效".into());
    }
    let gateway = gateway.error_for_status()?.json::<Value>().await?;
    let url = gateway["url"]
        .as_str()
        .filter(|s| s.starts_with("wss://"))
        .ok_or("无效网关地址")?;
    let (ws, _) = timeout(LIMIT, tokio_tungstenite::connect_async(url)).await??;
    serve(ws, token, tx, session, intents).await
}

async fn serve<S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin>(
    mut ws: tokio_tungstenite::WebSocketStream<S>,
    token: &str,
    tx: &mpsc::Sender<DispatchPayload>,
    session: &mut Session,
    intents: u64,
) -> Result<()> {
    let mut period = None;
    let mut ready = false;
    let mut waiting = false;
    let mut deadline = Instant::now() + LIMIT;
    let mut next = deadline + LIMIT;
    loop {
        let packet: Value = tokio::select! {
            biased;
            _=tokio::time::sleep_until(deadline), if !ready=>{
                if period.is_some(){*session=Session::default();}
                return Err("等待 Hello 或鉴权超时".into());
            }
            _=tokio::time::sleep_until(next), if period.is_some()=>{
                if waiting {return Err("心跳未确认".into());}
                json!({"op":1})
            }
            frame=ws.next()=>match frame.ok_or("连接结束")?? {
                Message::Close(_)=>return Err("网关关闭连接".into()),
                Message::Ping(_)=>{timeout(LIMIT,ws.flush()).await??;continue;}
                Message::Pong(_)|Message::Frame(_)=>continue,
                data=>serde_json::from_slice(&data.into_data())?,
            }
        };
        match packet["op"].as_u64() {
            Some(10) if period.is_none() => {
                let ms = packet["d"]["heartbeat_interval"]
                    .as_u64()
                    .filter(|n| (1..=3_600_000).contains(n))
                    .ok_or("无效心跳间隔")?;
                let interval = Duration::from_millis(ms);
                period = Some(interval);
                next = Instant::now() + interval;
                timeout(
                    LIMIT,
                    ws.send(Message::Text(session.auth(token, intents).to_string())),
                )
                .await??;
                deadline = Instant::now() + LIMIT;
            }
            Some(7) => return Err("网关要求重连".into()),
            Some(9) => {
                *session = Session::default();
                return Err("会话失效".into());
            }
            _ if period.is_none() => return Err("未收到 Hello".into()),
            Some(1) => {
                timeout(
                    LIMIT,
                    ws.send(Message::Text(session.heartbeat().to_string())),
                )
                .await??;
                if !waiting {
                    next = Instant::now() + period.unwrap();
                }
                waiting = true;
            }
            Some(11) => waiting = false,
            Some(0) => {
                let seq = packet["s"].as_u64();
                match packet["t"].as_str() {
                    Some("READY") => {
                        let id = packet["d"]["session_id"]
                            .as_str()
                            .filter(|s| !s.is_empty())
                            .ok_or("缺少会话 ID")?;
                        session.id = Some(id.to_owned());
                        session.seq = seq;
                        ready = true;
                        info!("鉴权成功");
                    }
                    Some("RESUMED") => {
                        ready = true;
                        info!("会话恢复成功");
                    }
                    kind => match serde_json::from_value(packet.clone()) {
                        Ok(event) => tx.try_send(event).map_err(|_| "事件队列不可用")?,
                        Err(_) => warn!("跳过无法解析的事件 {kind:?}"),
                    },
                }
                session.seq = seq.or(session.seq);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
