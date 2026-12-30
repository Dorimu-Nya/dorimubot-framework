use serde::Deserialize;

/// QQ 机器人官网下发的票据。
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct CredentialConfig {
    pub app_id: String,
    pub secret: String,
}

/// 应用配置
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct QQBotConfig {
    /// QQ 机器人票据配置。
    pub credential: CredentialConfig,
}

impl QQBotConfig {
    /// 创建使用默认配置的应用构建器。
    pub fn new() -> Self {
        Self::default()
    }

    pub fn credential(mut self, credential: CredentialConfig) -> Self {
        self.credential = credential;
        self
    }
}
