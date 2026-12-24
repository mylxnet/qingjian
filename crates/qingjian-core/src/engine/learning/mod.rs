//! 学习与日志的挂钩：释义兜底回填、词汇曝光、输入日志、删候选、定时落盘。

use std::time::Instant;

use super::input_log::{CommitEntry, InputLogEntry, InputLogger, InputSource, LOGGED_CANDIDATES};
use super::vocabulary::{Encounter, FRESH_UNTIL, VocabularySummary};
use super::{Engine, SENTENCE_WORD_MAX_CHARS};
use crate::candidate::{Candidate, CandidateKind, Language, Translation};
use crate::sentence;

mod forgotten;
mod learner;
mod muted;

pub use forgotten::Forgotten;
pub use learner::{Learner, NoLearner};
pub(super) use muted::MutedLearner;

impl Engine {
    /// 上屏了带译词的中文：记一次相遇，说法取直接打出的那条（没有就第一条）。单字不记，满屏的 的 了 是 没有复习价值。
    pub(super) fn record_encounter(&mut self, text: &str, translation: &Translation, sense: usize) {
        if self.private || !worth_encounter(text) {
            return;
        }
        let senses = translation.senses();
        let Some(sense) = senses.get(sense).or_else(|| senses.first()) else {
            return;
        };
        self.vocabulary.record_encounter(&Encounter {
            language: translation.language,
            text: text.to_owned(),
            translation: sense.text.clone(),
            reading: sense.reading.clone(),
        });
    }

    /// 当前学习语言的词汇汇总（偏好设置「统计」页）。
    pub fn vocabulary_summary(&self) -> VocabularySummary {
        self.vocabulary.summary(self.translator.language())
    }

    /// 壳画完候选窗口后告知当前页上的候选：页上的译词在用户上屏那一刻记成「看到过」（[`super::vocabulary::VocabularyTracker`]）。
    /// 每次重画都换掉上一页，逐键刷新时一闪而过的候选不算；窗口收起时传空。
    pub fn note_displayed<'a>(&mut self, candidates: impl IntoIterator<Item = &'a Candidate>) {
        self.displayed.clear();
        for candidate in candidates {
            if candidate.kind == CandidateKind::English {
                continue;
            }
            let Some(translation) = &candidate.translation else {
                continue;
            };
            for sense in translation.senses() {
                let key = (translation.language, sense.text.clone());
                if !self.displayed.contains(&key) {
                    self.displayed.push(key);
                }
            }
        }
    }

    /// 上屏了：当前页上的译词都算看到过一轮。
    pub(super) fn record_exposures(&mut self) {
        if self.private {
            // 私密输入中的候选页不能污染词汇记录；同时丢掉暂存页，避免之后恢复普通输入时补记。
            self.displayed.clear();
            return;
        }
        for (language, word) in std::mem::take(&mut self.displayed) {
            self.vocabulary.record_exposure(language, &word);
        }
    }

    /// 上屏文字进本会话历史，也接到等着当例句的那句话后面。私密输入中的文字不进例句。
    pub(super) fn note_text(&mut self, text: &str) {
        self.history.record(text);
        if self.private {
            return;
        }
        let vocabulary = &mut self.vocabulary;
        self.examples
            .push_text(text, |language, word, source, example| {
                vocabulary.record_example(language, word, source, example);
            });
    }

    /// 上文断开：手上那句话就算写完了。
    pub(super) fn finish_examples(&mut self) {
        let vocabulary = &mut self.vocabulary;
        self.examples
            .break_off(|language, word, source, example| {
                vocabulary.record_example(language, word, source, example);
            });
    }

    /// 按词汇记录给译词标生词：看到的轮次不到 [`FRESH_UNTIL`] 的算。
    pub(super) fn mark_fresh(&self, translation: &mut Translation) {
        let language = translation.language;
        for sense in translation.senses_mut() {
            sense.fresh = self.vocabulary.exposures(language, &sense.text) < FRESH_UNTIL;
        }
    }

    /// 往输入日志记一次上屏。`keys` 是这次消耗掉的原始键，`index` 从上一次查询的候选里找。
    /// 攒着的直通字符先写出去（顺序要对）；这段组句里退格过且最终键串变了，紧跟着记一条 `retype`。
    ///
    /// 参数位置上用过 `cb` 的快捷上屏不记：内容是剪贴板里的，不是用户打的字，记下来等于把
    /// 剪贴板（可能是密码、聊天记录）抄进 `input-log.jsonl`。序号照旧往前走，撤销条目的 `of` 不断。
    pub(super) fn log_commit(&mut self, keys: &str, text: &str, source: InputSource) -> u64 {
        self.record_exposures();
        self.flush_passthrough();
        self.log_sequence += 1;
        let snapshot = self.last_query.borrow().clone().unwrap_or_default();
        // 剪贴板带来的上屏不进日志：内容是用户复制的，不是打的字。序号照旧往前走。
        let from_clipboard = snapshot.clipboard && source == InputSource::Shortcut;
        let index = snapshot.candidates.iter().position(|c| c == text);
        let ms = self
            .composition_started
            .map_or(0, |started| started.elapsed().as_millis() as u64);
        if !from_clipboard {
            self.logger.record(InputLogEntry::Commit(CommitEntry {
                id: self.log_sequence,
                scope: snapshot.scope,
                keys: keys.to_owned(),
                pinyin: snapshot.pinyin,
                corrected: snapshot.corrected,
                text: text.to_owned(),
                source,
                index,
                top: snapshot
                    .candidates
                    .into_iter()
                    .take(LOGGED_CANDIDATES)
                    .collect(),
                scheme: self.scheme_key(),
                english: self.english_mode,
                rescored: snapshot.rescored,
                choice: snapshot.choice,
                app: self.application.clone(),
                pages: self.page_turns,
                ms,
            }));
        }
        self.committed_since_break = true;
        self.page_turns = 0;
        if let Some(before) = self.retype_snapshot.take() {
            let after = self.composition.scope();
            if before != after {
                self.logger.record(InputLogEntry::Retype {
                    before,
                    after: after.to_owned(),
                    of: self.log_sequence,
                });
            }
        }
        self.log_sequence
    }

    /// 用户要求删掉一个候选（修饰键 + 数字）：中文词、云端词与整句交给 Learner 删用户词、清学习（整句选过会记进
    /// 选择记录、合成用户词），不超过 6 字的短整句再清掉它内部相邻两词的转移；
    /// 英文词删个人英文词；快捷候选、emoji 没什么可删。删完缓存作废，它也不再当下一个词的上文。
    pub fn forget(&mut self, candidate: &Candidate) -> Forgotten {
        // 繁体输出开着时删的是简体那条：用户词与学习记录里存的都是简体
        let restored = self
            .traditional
            .restore(&candidate.text)
            .map(|text| Candidate {
                text,
                ..candidate.clone()
            });
        let candidate = restored.as_ref().unwrap_or(candidate);
        // 短整句跟词抢位置，删它等于说这几个词不该连着出：词序列要在删学习记录之前按当前拼音重算
        let short_sentence = candidate.kind == CandidateKind::Sentence
            && candidate.text.chars().count() <= SENTENCE_WORD_MAX_CHARS;
        let words = short_sentence
            .then(|| self.sentence_words(candidate))
            .flatten();
        let mut forgotten = match candidate.kind {
            CandidateKind::Chinese | CandidateKind::Code | CandidateKind::Sentence => {
                self.learner.forget(&candidate.text)
            }
            CandidateKind::English => Forgotten {
                user_word: self.learner.forget_english(&candidate.text),
                learning: false,
            },
            CandidateKind::Shortcut
            | CandidateKind::Custom(_)
            | CandidateKind::Emoji
            | CandidateKind::Kaomoji
            | CandidateKind::Symbol => Forgotten::default(),
        };
        for pair in words.iter().flat_map(|words| words.windows(2)) {
            forgotten.learning |= self.learner.forget_pair(&pair[0].text, &pair[1].text);
        }
        if !forgotten.is_nothing() {
            self.forget_span_cache();
            *self.correction_cache.borrow_mut() = None;
            if self.chain.mentions(&candidate.text) {
                self.chain.reset();
            }
            self.recent_commits.retain(|c| c.text != candidate.text);
            self.recent_picks.forget(&candidate.text);
            tracing::debug!(text = %candidate.text, ?forgotten, "删除候选");
        }
        forgotten
    }

    /// 把学习数据与输入日志落盘。壳在停用输入法时调，激活期间也可以定时调（进程被杀时少丢）：
    /// 落盘不改学习状态，所以不像 [`Self::learner_mut`] 那样作废格子缓存。
    pub fn flush_learning(&mut self) {
        self.learner.flush();
        self.logger.flush();
        self.vocabulary.flush();
        self.translator.flush();
    }

    /// 词库 / 用户词 / 学习数据或影响查词的开关（模糊音、辅码）变了，整句格子候选全部作废；
    /// 留着等知意分数的重排前快照也是按旧格子算的，一并作废。
    pub(super) fn forget_span_cache(&self) {
        self.span_cache.borrow_mut().clear();
        self.invalidate_choice_snapshot();
    }
}

/// 至少两个汉字才记相遇。
fn worth_encounter(text: &str) -> bool {
    text.chars()
        .filter(|c| sentence::is_han(*c))
        .nth(1)
        .is_some()
}
