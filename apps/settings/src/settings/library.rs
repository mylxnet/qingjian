//! 词库导入完成后的收尾。

use qingjian_platform::code_schemes::WUBI86;

use super::Settings;

#[cfg(not(windows))]
use crate::i18n::tr;
use crate::jobs::import::{CodeTarget, Report};
use crate::library::{Kind, Library};

impl Settings {
    /// 导入的形码词库记给哪套方案：现在选的形码方案，没开形码就是 86 五笔。
    pub(super) fn code_target(&self) -> CodeTarget {
        let id = self
            .config
            .general
            .code()
            .unwrap_or_else(|| WUBI86.to_owned());
        CodeTarget {
            label: self.library.code_scheme_label(&id),
            id,
        }
    }

    /// 导入完了：之前关掉过的同名词库重新打开（码表改成用刚导入的那张），重扫清单，把结果显示出来。
    pub(super) fn imported(&mut self, report: Report) {
        let kind = report.kind;
        let (section, key) = kind.disabled_key();
        let disabled = match kind {
            Kind::Dictionary | Kind::CodeWords => &self.config.dictionaries.disabled,
            Kind::CodeTable => &self.config.aux_code.disabled,
        };
        let kept: Vec<String> = disabled
            .iter()
            .filter(|stem| !report.imported.contains(stem))
            .cloned()
            .collect();
        if kept.len() != disabled.len() {
            self.write_list(section, key, &kept);
        }
        if kind == Kind::CodeTable
            && let Some(stem) = report.imported.last()
        {
            self.write("aux_code", "scheme", stem.as_str());
        }
        self.library = Library::scan();
        self.notice = Some((kind.slot(), report.lines.join("\n")));
    }

    /// 把「我的词库」里的一本导出成 TSV：选存到哪，后台写出，结果显示在词库那一组下面。
    pub(super) fn export_dict(&mut self, stem: &str) {
        let started = self
            .export
            .start(stem.to_owned(), self.window.clone(), self.waker.clone());
        #[cfg(not(windows))]
        if started {
            self.notice = Some((Kind::Dictionary.slot(), tr("library.exporting").to_owned()));
        }
        #[cfg(windows)]
        let _ = started;
    }

}
