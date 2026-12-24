mod channel;

pub use channel::UpdateChannel;

use serde::{Deserialize, Serialize};

/// 配置文件 `[update]` 分节：检查更新。
///
/// 每天读一次 GitHub 仓库（mylxnet/qingjian）的 Releases，有新版就在菜单与设置的「关于」页提示；不下载也不安装。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateConfig {
    /// 开着就每天检查一次。
    pub check: bool,

    /// 看哪个渠道的版本。
    pub channel: UpdateChannel,
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self {
            // 精简版更新指向自己的 GitHub Releases，默认开启检查
            check: true,
            channel: UpdateChannel::default(),
        }
    }
}
