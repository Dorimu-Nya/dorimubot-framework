use serde::Deserialize;

/// 监听配置
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ListeningConfig {
    /// 监听地址, 如0.0.0.0:3000
    pub bind_addr: String,
    /// Webhook 路径，如 `/webhook`。
    pub webhook_path: String,
}

impl ListeningConfig {
    /// 创建使用默认监听地址和路径的配置。
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bind_addr(mut self, bind_addr: impl Into<String>) -> Self {
        self.bind_addr = bind_addr.into();
        self
    }

    pub fn webhook_path(mut self, webhook_path: impl Into<String>) -> Self {
        self.webhook_path = webhook_path.into();
        self
    }
}

impl Default for ListeningConfig {
    fn default() -> Self {
        Self {
            bind_addr: String::from("0.0.0.0:3000"),
            webhook_path: String::from("/webhook"),
        }
    }
}