//! 问字模式的本地行为：码点、英文词兜底、`?` 别名与裸问号恢复。

use super::*;

#[test]
fn question_key_answers_code_points_locally_and_keeps_question_mark_alias() {
    let mut engine = engine();
    engine.set_input("u4e00");
    assert!(engine.question_mode());
    assert!(engine.unicode_entry());
    let query = engine.query().unwrap();
    assert_eq!(query.candidates.items[0].text, "一");
    assert_eq!(query.candidates.items[0].kind, CandidateKind::Shortcut);
    assert_eq!(query.tail, "u4e00");

    engine.set_input("usangemu");
    assert!(engine.question_mode());
    assert!(!engine.unicode_entry());
    let query = engine.query().unwrap();
    assert!(query.candidates.items.is_empty());
    let body = query.tail.strip_prefix('u').unwrap().to_owned();
    assert!(!body.is_empty());

    // `?` 缺省不是入口：`?sangemu` 是英文直输段而不是问题
    engine.set_input("?sangemu");
    assert!(!engine.question_mode() && engine.raw_mode());
    // 开了开关才是别名：同一个问题、同样的切分，只是前缀不同
    engine.set_mode_keys(ModeKeys {
        question_mark: true,
        ..ModeKeys::default()
    });
    assert!(engine.question_mode());
    assert_eq!(engine.query().unwrap().tail, format!("?{body}"));

    // 换成 i 问字、v 表达式后 u 就是普通字母
    engine.set_mode_keys(ModeKeys {
        expression: 'v',
        question: 'i',
        question_mark: false,
    });
    engine.set_input("u4e00");
    assert!(!engine.question_mode());
    engine.set_input("i4e00");
    assert_eq!(engine.query().unwrap().candidates.items[0].text, "一");
    // 非法组合退回缺省
    engine.set_mode_keys(ModeKeys {
        expression: 'u',
        question: 'u',
        question_mark: false,
    });
    assert_eq!(engine.mode_keys(), ModeKeys::default());
}

#[test]
fn question_mode_falls_back_to_an_english_word() {
    let mut engine = engine().with_english(WordList::parse("unchanged\tunchanged\t500\n").unwrap());
    // u 开头的英文词：问字模式里本地给词
    engine.set_input("unchanged");
    assert!(engine.question_mode());
    let query = engine.query().unwrap();
    assert_eq!(query.candidates.items.len(), 1);
    assert_eq!(query.candidates.items[0].text, "unchanged");
    assert_eq!(query.candidates.items[0].kind, CandidateKind::English);
    assert_eq!(query.tail, "unchanged");
    assert_eq!(
        engine.commit(&query.candidates.items[0].clone()),
        "unchanged"
    );
    assert!(engine.composition().is_empty());

    // 词表不命中仍是问字：本地零候选
    engine.set_input("usangemu");
    assert!(engine.question_mode());
    let query = engine.query().unwrap();
    assert!(query.candidates.items.is_empty());

    // 码点比英文词优先（词表里恰好有个「一」也不影响）
    engine.set_input("u4e00");
    let query = engine.query().unwrap();
    assert_eq!(query.candidates.items[0].text, "一");
    assert_eq!(query.candidates.items[0].kind, CandidateKind::Shortcut);
}

#[test]
fn bare_question_restores_punctuation_once_in_each_mode() {
    for (english, full_width, expected) in [
        (false, false, "?"),
        (false, true, "？"),
        (true, false, "?"),
        (true, true, "?"),
    ] {
        let mut engine = engine();
        engine.set_full_width_punctuation(full_width);
        engine.push('?');
        assert_eq!(
            engine.restore_bare_question(english).as_deref(),
            Some(expected)
        );
        assert!(engine.composition().is_empty());
        assert_eq!(engine.history().text(), expected);
        assert_eq!(engine.passthrough_pending, expected);
        assert_eq!(engine.restore_bare_question(english), None);
        assert_eq!(engine.history().text(), expected);
        assert_eq!(engine.passthrough_pending, expected);
    }
}

#[test]
fn restoring_question_preserves_other_compositions() {
    for input in ["", "nihao", "?nihao"] {
        let mut engine = engine();
        engine.set_input(input);
        assert_eq!(engine.restore_bare_question(false), None);
        assert_eq!(engine.composition().text(), input);
        assert!(engine.history().text().is_empty());
        assert!(engine.passthrough_pending.is_empty());
    }
}
