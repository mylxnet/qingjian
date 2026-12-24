//! 当前中 / 英模式与语言栏更新回调，文本服务与语言栏按钮（[`super::ModeButton`]）共享。

use core::cell::{Cell, RefCell};
use std::rc::Rc;

use windows::Win32::UI::TextServices::{ITfLangBarItemSink, TF_LBI_ICON, TF_LBI_STATUS};

use qingjian_platform::SwitchKeys;

use super::icon::taskbar_is_light;

/// 当前中英模式 + 语言栏更新回调，文本服务与语言栏按钮共享（STA 单线程）。
pub(crate) struct ModeState {
    /// `true` 是英文模式。
    english: Cell<bool>,

    /// 内置英文模式开关（`[general] english_mode`）：关掉后谁都不许切到英文。
    enabled: Cell<bool>,

    /// 勾着的中英切换键（`[shortcut] switch_mode`），单击判定与语言栏提示用。
    switch_keys: Cell<SwitchKeys>,

    /// 上次看到的任务栏深浅（`true` 浅色），还没看过是 `None`；变了要让系统重取图标，见 [`Self::follow_taskbar_theme`]。
    light_taskbar: Cell<Option<bool>>,

    /// 系统登记进来的语言栏更新回调；由 [`super::ModeButton`] 的 `ITfSource` 登记 / 撤销。
    pub(super) sink: RefCell<Option<ITfLangBarItemSink>>,
}

impl ModeState {
    pub(crate) fn new() -> Rc<Self> {
        Rc::new(Self {
            english: Cell::new(false),
            enabled: Cell::new(true),
            switch_keys: Cell::new(SwitchKeys::default()),
            light_taskbar: Cell::new(None),
            sink: RefCell::new(None),
        })
    }

    pub(crate) fn english(&self) -> bool {
        self.english.get()
    }

    pub(crate) fn set_english(&self, english: bool) {
        self.english.set(english);
    }

    /// 内置英文模式是否可用。
    pub(crate) fn enabled(&self) -> bool {
        self.enabled.get()
    }

    pub(crate) fn switch_keys(&self) -> SwitchKeys {
        self.switch_keys.get()
    }

    /// 单击切换键需要监听的键：用户勾的切换键。
    pub(crate) fn tap_keys(&self) -> SwitchKeys {
        self.switch_keys.get()
    }

    /// 激活时按配置设一次。
    pub(crate) fn set_settings(&self, enabled: bool, switch_keys: SwitchKeys) {
        self.enabled.set(enabled);
        self.switch_keys.set(switch_keys);
    }

    /// 任务栏深浅变了就通知系统重取图标。图标在 `GetIcon` 时按当时的深浅现画，但切深浅色时系统不会来取，
    /// DLL 又没有顶层窗口收不到 `WM_SETTINGCHANGE`，所以由轮询定时器在前台时顺带看一眼。
    pub(crate) fn follow_taskbar_theme(&self) {
        let light = taskbar_is_light();
        if self
            .light_taskbar
            .replace(Some(light))
            .is_some_and(|seen| seen != light)
        {
            self.notify();
        }
    }

    /// 通知系统重取图标 / 文字。
    pub(crate) fn notify(&self) {
        if let Some(sink) = self.sink.borrow().as_ref() {
            let _ = unsafe { sink.OnUpdate(TF_LBI_ICON | TF_LBI_STATUS) };
        }
    }
}

#[cfg(test)]
mod tests {
    use qingjian_platform::{SwitchKey, SwitchKeys};

    use super::ModeState;

    #[test]
    fn tap_keys_are_the_configured_switch_keys() {
        let state = ModeState::new();
        let shift = SwitchKeys::NONE.with(SwitchKey::Shift, true);
        state.set_settings(true, shift);
        assert!(state.tap_keys().shift);
        assert!(!state.tap_keys().control);

        let control = SwitchKeys::NONE.with(SwitchKey::Control, true);
        state.set_settings(true, control);
        assert!(!state.tap_keys().shift);
        assert!(state.tap_keys().control);
    }
}
