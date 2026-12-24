//! 本地候选分页布局与固定短语位置回归。

use crate::candidate::layout::{CandidateLayout, Cell};
use crate::{Candidate, CandidateKind};

fn local(text: &str) -> Candidate {
    Candidate {
        text: text.into(),
        kind: CandidateKind::Chinese,
        syllables: vec!["zhang".into(), "tao".into()],
        reading: None,
        translation: None,
        aux_code: None,
    }
}

fn texts(cells: &[Cell<'_>]) -> Vec<String> {
    cells
        .iter()
        .map(|cell| match cell {
            Cell::Local(c) => c.text.clone(),
            Cell::Empty => "<empty>".into(),
        })
        .collect()
}

fn many(count: usize) -> Vec<Candidate> {
    (0..count).map(|i| local(&format!("本{i}"))).collect()
}

#[test]
fn pages_keep_local_order_and_split_at_page_size() {
    let layout = CandidateLayout::new(many(12), 9);
    assert_eq!(
        texts(&layout.page(0)),
        [
            "本0", "本1", "本2", "本3", "本4", "本5", "本6", "本7", "本8"
        ]
    );
    assert_eq!(layout.pages(), 2);
    assert_eq!(
        texts(&layout.page(1)),
        ["本9", "本10", "本11"]
    );
    assert_eq!(layout.candidate(9).unwrap().text, "本9");
    assert!(layout.candidate(12).is_none());
}

#[test]
fn sparse_custom_positions_are_layout_cells_not_candidates() {
    let fixed = Candidate {
        kind: CandidateKind::Custom(3),
        ..local("短语")
    };
    let layout = CandidateLayout::new(vec![fixed, local("普通")], 5);
    assert_eq!(layout.local().len(), 2);
    assert_eq!(texts(&layout.page(0)), ["普通", "<empty>", "短语"]);
    assert!(layout.candidate(1).is_none());
    assert_eq!(layout.candidate(2).unwrap().text, "短语");
}

#[test]
fn ninth_position_stays_on_second_page() {
    let layout = CandidateLayout::new(
        vec![Candidate {
            kind: CandidateKind::Custom(9),
            ..local("第九")
        }],
        5,
    );
    assert_eq!(layout.pages(), 2);
    assert_eq!(layout.candidate(8).unwrap().text, "第九");
    assert!(layout.candidate(7).is_none());
}
