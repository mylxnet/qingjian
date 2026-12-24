//! 写配置文件：原地改一项再重读，输入法热加载它。

use qingjian_platform::Config;

use super::Settings;

impl Settings {
    pub(super) fn write(&mut self, section: &str, key: &str, value: impl Into<toml_edit::Value>) {
        if let Err(error) = Config::set_value(&self.path, section, key, value) {
            tracing::error!(%error, section, key, "写配置失败");
            return;
        }
        self.reload();
    }

    /// 兼容旧配置：如果 `[general] font` 还有非空全局字体，把它迁到当前主题名下并清空全局项，
    /// 避免切去新主题或导入带字体主题时把旧全局字体串过去。
    pub(super) fn migrate_legacy_font(&mut self) {
        let legacy = self.config.general.font.trim().to_owned();
        if legacy.is_empty() {
            return;
        }
        let theme_id = self.config.general.theme_id().to_owned();
        if !self.config.theme_fonts.contains_key(&theme_id) {
            self.write("theme_fonts", &theme_id, legacy);
        }
        self.write("general", "font", "");
    }

    /// 记住当前主题的自定义字体（空串为「跟随主题」）。
    pub(super) fn set_theme_font(&mut self, font: String) {
        self.migrate_legacy_font();
        let theme_id = self.config.general.theme_id().to_owned();
        self.write("theme_fonts", &theme_id, font);
    }

    pub(super) fn write_list(&mut self, section: &str, key: &str, values: &[String]) {
        if let Err(error) = Config::set_array(&self.path, section, key, values) {
            tracing::error!(%error, section, key, "写配置失败");
            return;
        }
        self.reload();
    }

    pub(super) fn reload(&mut self) {
        match Config::load(&self.path) {
            Ok(config) => {
                self.config = config;
                self.config_error = None;
            }
            Err(error) => {
                tracing::error!(%error, "重读配置失败");
                self.config_error = Some(error.to_string());
            }
        }
    }
}
