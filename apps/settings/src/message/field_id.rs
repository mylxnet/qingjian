//! 输入框的编号：编辑状态按它存在 `Settings::fields` 里。

/// 输入框：中英文页的保持半角符号，输入页的自定义模糊音，短语编辑卡片里的三个，生词本页的搜索框，词库页的屏蔽词。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldId {
    /// 中英文页「保持半角的符号」（`[general] half_width_symbols`）。
    HalfWidthSymbols,

    /// 输入页「自定义规则」（`[fuzzy] custom`）：几条 `音=音` 空格隔开。
    FuzzyCustom,
    PhraseCode,
    PhraseWeight,
    PhraseText,
    /// 生词本页的搜索框，不存进配置。
    VocabularySearch,

    /// 词库页「加一条屏蔽词」的输入框：回车加进去、顺手清空，不直接对应某个配置键。
    BlockedWord,
}

impl FieldId {
    /// 存进配置的那几个（短语的几个随卡片一起存）。
    pub const ALL: [Self; 3] = [
        Self::HalfWidthSymbols,
        Self::FuzzyCustom,
        Self::BlockedWord,
    ];

    /// 配置文件里的键（[`Self::HalfWidthSymbols`] 在 `[general]`，[`Self::FuzzyCustom`] 在 `[fuzzy]`）。
    pub fn key(self) -> &'static str {
        match self {
            Self::HalfWidthSymbols => "half_width_symbols",
            Self::FuzzyCustom => "custom",
            Self::PhraseCode => "code",
            Self::PhraseWeight => "weight",
            Self::PhraseText => "text",
            Self::VocabularySearch => "vocabulary-search",
            // 屏蔽词输入框不直接对应某个键（提交时整张表一起写）
            Self::BlockedWord => "blocked",
        }
    }
}
