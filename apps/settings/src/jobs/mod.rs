//! 放在后台线程跑的事：检查更新、导入 / 导出词库。完成后叫醒窗口，在 `App::wake` 里取结果。

pub mod export;
pub mod import;
pub mod update_check;
