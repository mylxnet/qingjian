//! 本地候选分页布局：自定义短语保留固定位置，其余候选按顺序填入。

use super::super::{Candidate, CandidateKind};
use super::Cell;

/// 本地候选的分页排布。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CandidateLayout {
    /// 本地候选，顺序就是 Engine 排好的顺序。
    local: Vec<Candidate>,

    /// 每页几格。
    page_size: usize,
}

impl CandidateLayout {
    pub fn new(local: Vec<Candidate>, page_size: usize) -> Self {
        Self {
            local,
            page_size: page_size.max(1),
        }
    }

    pub fn page_size(&self) -> usize {
        self.page_size
    }

    pub fn local(&self) -> &[Candidate] {
        &self.local
    }

    pub fn local_mut(&mut self) -> &mut [Candidate] {
        &mut self.local
    }

    /// 固定位置先放好，普通候选按顺序填入。
    pub fn cells(&self) -> Vec<Cell<'_>> {
        let mut cells = vec![Cell::Empty; self.len()];
        for candidate in &self.local {
            if let CandidateKind::Custom(position) = candidate.kind
                && let Some(cell) = position.checked_sub(1).and_then(|i| cells.get_mut(i))
            {
                *cell = Cell::Local(candidate);
            }
        }
        let mut normal = self
            .local
            .iter()
            .filter(|c| !matches!(c.kind, CandidateKind::Custom(_)))
            .map(Cell::Local);
        for cell in &mut cells {
            if matches!(cell, Cell::Empty)
                && let Some(candidate) = normal.next()
            {
                *cell = candidate;
            }
        }
        cells
    }

    pub fn len(&self) -> usize {
        let fixed = self
            .local
            .iter()
            .filter_map(|c| match c.kind {
                CandidateKind::Custom(position) => Some(position),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        fixed.max(self.local.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn pages(&self) -> usize {
        self.len().div_ceil(self.page_size)
    }

    /// 第 `index` 格的候选；越界返回 `None`。
    pub fn candidate(&self, index: usize) -> Option<&Candidate> {
        self.cells().get(index).and_then(|cell| cell.candidate())
    }

    /// 第 `page` 页的格子。
    pub fn page(&self, page: usize) -> Vec<Cell<'_>> {
        self.cells()
            .into_iter()
            .skip(page * self.page_size)
            .take(self.page_size)
            .collect()
    }
}
