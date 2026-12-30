use serde::Deserialize;

macro_rules! subscribing_intents {
    ($($(#[$meta:meta])* $field:ident: $shift:expr),* $(,)?) => {
        /// 事件订阅配置，用于计算 QQ 机器人网关的 `intents` 位掩码。
        /// 文档参考: https://bot.q.qq.com/wiki/develop/api-v2/dev-prepare/event-emit/payload.html#%E4%BA%8B%E4%BB%B6%E8%AE%A2%E9%98%85-intents
        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
        #[serde(default)]
        pub struct SubscribingConfig {
            $($(#[$meta])* pub $field: bool,)*
        }

        impl SubscribingConfig {
            /// 返回开启全部事件订阅的配置。
            pub const fn all() -> Self {
                Self {
                    $($field: true,)*
                }
            }

            /// 计算当前订阅配置对应的 `intents` 位掩码。
            pub const fn intents(&self) -> u64 {
                0 $(| ((self.$field as u64) << $shift))*
            }
        }
    };
}

subscribing_intents! {
    /// 订阅内容：GUILDS (1 << 0)
    /// - GUILD_CREATE           // 当机器人加入新guild时
    /// - GUILD_UPDATE           // 当guild资料发生变更时
    /// - GUILD_DELETE           // 当机器人退出guild时
    /// - CHANNEL_CREATE         // 当channel被创建时
    /// - CHANNEL_UPDATE         // 当channel被更新时
    /// - CHANNEL_DELETE         // 当channel被删除时
    guilds: 0,
    /// 订阅内容：GUILD_MEMBERS (1 << 1)
    /// - GUILD_MEMBER_ADD       // 当成员加入时
    /// - GUILD_MEMBER_UPDATE    // 当成员资料变更时
    /// - GUILD_MEMBER_REMOVE    // 当成员被移除时
    guild_members: 1,
    /// 订阅内容：GUILD_MESSAGES (1 << 9) // 消息事件，仅 *私域* 机器人能够设置此 intents。
    /// - MESSAGE_CREATE         // 发送消息事件，代表频道内的全部消息，而不只是 at 机器人的消息。内容与 AT_MESSAGE_CREATE 相同
    /// - MESSAGE_DELETE         // 删除（撤回）消息事件
    guild_messages: 9,
    /// 订阅内容：GUILD_MESSAGE_REACTIONS (1 << 10)
    /// - MESSAGE_REACTION_ADD    // 为消息添加表情表态
    /// - MESSAGE_REACTION_REMOVE // 为消息删除表情表态
    guild_message_reactions: 10,
    /// 订阅内容：DIRECT_MESSAGE (1 << 12)
    /// - DIRECT_MESSAGE_CREATE   // 当收到用户发给机器人的私信消息时
    /// - DIRECT_MESSAGE_DELETE   // 删除（撤回）消息事件
    direct_message: 12,
    /// 订阅内容：GROUP_AND_C2C_EVENT (1 << 25)
    /// - C2C_MESSAGE_CREATE      // 用户单聊发消息给机器人时候
    /// - FRIEND_ADD              // 用户添加使用机器人
    /// - FRIEND_DEL              // 用户删除机器人
    /// - C2C_MSG_REJECT          // 用户在机器人资料卡手动关闭"主动消息"推送
    /// - C2C_MSG_RECEIVE         // 用户在机器人资料卡手动开启"主动消息"推送开关
    /// - GROUP_AT_MESSAGE_CREATE // 用户在群里@机器人时收到的消息
    /// - GROUP_ADD_ROBOT         // 机器人被添加到群聊
    /// - GROUP_DEL_ROBOT         // 机器人被移出群聊
    /// - GROUP_BOT_RECV_SCOPE_CHANGE // 机器人接收消息范围变更
    group_and_c2c_event: 25,
    /// 订阅内容：INTERACTION (1 << 26)
    /// - INTERACTION_CREATE     // 互动事件创建时
    interaction: 26,
    /// 订阅内容：MESSAGE_AUDIT (1 << 27)
    /// - MESSAGE_AUDIT_PASS     // 消息审核通过
    /// - MESSAGE_AUDIT_REJECT   // 消息审核不通过
    message_audit: 27,
    /// 订阅内容：FORUMS_EVENT (1 << 28) // 论坛事件，仅 *私域* 机器人能够设置此 intents。
    /// - FORUM_THREAD_CREATE     // 当用户创建主题时
    /// - FORUM_THREAD_UPDATE     // 当用户更新主题时
    /// - FORUM_THREAD_DELETE     // 当用户删除主题时
    /// - FORUM_POST_CREATE       // 当用户创建帖子时
    /// - FORUM_POST_DELETE       // 当用户删除帖子时
    /// - FORUM_REPLY_CREATE      // 当用户回复评论时
    /// - FORUM_REPLY_DELETE      // 当用户回复评论时
    /// - FORUM_PUBLISH_AUDIT_RESULT      // 当用户发表审核通过时
    forums_event: 28,
    /// 订阅内容：AUDIO_ACTION (1 << 29)
    /// - AUDIO_START             // 音频开始播放时
    /// - AUDIO_FINISH            // 音频播放结束时
    /// - AUDIO_ON_MIC            // 上麦时
    /// - AUDIO_OFF_MIC           // 下麦时
    audio_action: 29,
    /// 订阅内容：PUBLIC_GUILD_MESSAGES (1 << 30) // 消息事件，此为公域的消息事件
    /// - AT_MESSAGE_CREATE       // 当收到@机器人的消息时
    /// - PUBLIC_MESSAGE_DELETE   // 当频道的消息被删除时
    public_guild_messages: 30,
}