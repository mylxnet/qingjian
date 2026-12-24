//! 当前在打哪种语言的指示字：候选窗的模式标签与状态条的模式格共用。注音、双拼、形码这类打法是方案，由方案名表示，不在这里。

/// 英文模式显示「英」，其余「中」。
pub fn input_indicator(english: bool) -> &'static str {
    if english { "英" } else { "中" }
}

#[cfg(test)]
mod tests {
    use super::input_indicator;

    #[test]
    fn indicator_follows_language() {
        assert_eq!(input_indicator(false), "中");
        assert_eq!(input_indicator(true), "英");
    }
}
