//! 「词库」页：随包领域词库（两列勾选），我的词库（导入的拼音与五笔词库：开关、移除、导入），屏蔽词。基础词库一直启用，不列。

use bamboo_slip::taffy::NodeId;
use bamboo_slip::{
    Button, RenderError, SettingRow, TextField, Ui, group, paragraph, section_title,
};

use crate::i18n::tr;
use crate::library::Kind;
use crate::message::{FieldId, Message};
use crate::view::Page;
use crate::view::parts::lists::{
    domain_grid, entry_row, import_row, toggle_disabled, with_actions,
};

pub fn dictionaries(ui: &mut Ui<Message>, page: &Page) -> Result<Vec<NodeId>, RenderError> {
    let theme = &page.theme;
    let library = &page.settings.library;
    let config = &page.settings.config.dictionaries;
    let mut out = Vec::new();

    out.push(section_title(
        ui,
        theme,
        tr("dictionaries.section_bundled"),
    )?);
    let domains = if library.base.is_none() && library.domains.is_empty() {
        paragraph(ui, theme, tr("dictionaries.no_bundled"), None)?
    } else {
        domain_grid(ui, page)?
    };
    out.push(group(ui, theme, &[domains])?);

    let mut rows = Vec::new();
    let imported = library
        .dictionaries
        .iter()
        .map(|entry| (Kind::Dictionary, entry))
        .chain(
            library
                .code_words
                .iter()
                .map(|entry| (Kind::CodeWords, entry)),
        );
    for (kind, entry) in imported {
        let toggle = toggle_disabled(kind, &config.disabled, &entry.stem);
        rows.push(entry_row(
            ui,
            page,
            kind,
            entry,
            Some((config.is_enabled(&entry.stem), toggle)),
            true,
            None,
        )?);
    }
    let import = import_row(
        ui,
        page,
        Kind::Dictionary,
        tr("dictionaries.import"),
        tr("dictionaries.import_info"),
    )?;
    let rows = with_actions(rows, vec![import]);
    out.push(section_title(
        ui,
        theme,
        tr("dictionaries.section_imported"),
    )?);
    out.push(group(ui, theme, &rows)?);

    // 屏蔽词：导入的词库带进来一堆用不上的词时，把词挡掉（含它的整条都不出）
    out.push(section_title(
        ui,
        theme,
        tr("dictionaries.section_blocked"),
    )?);
    out.push(blocked(ui, page)?);

    Ok(out)
}

/// 「屏蔽词」区：最上面一个输入框回车加进去，下面是已挡掉的词（新加的在前，右侧「移除」）。
///
/// 判定：候选文本里含有其中任何一个就整条不出 —— 挡 `优惠券` 也就挡掉了 `优惠券领取`。
/// 自定义短语不受影响（那是用户自己写下的原文）。
fn blocked(ui: &mut Ui<Message>, page: &Page) -> Result<NodeId, RenderError> {
    let theme = &page.theme;
    let mut rows = Vec::new();
    // 输入框放在列表前面：词多了也不用翻到底才能加。用短语那套编辑字段（不存配置，提交时读文本清空）
    if let Some(edit) = page.settings.fields.get(&FieldId::BlockedWord) {
        let input = TextField::new(edit)
            .placeholder(tr("dictionaries.blocked_placeholder"))
            .build(
                ui,
                theme,
                ("field", FieldId::BlockedWord),
                |edit| Message::Edit(FieldId::BlockedWord, edit),
                Some(Message::Commit(FieldId::BlockedWord)),
                Some(Message::Cancel(FieldId::BlockedWord)),
            )?;
        rows.push(
            SettingRow::new(tr("dictionaries.blocked_new"))
                .info(tr("dictionaries.blocked_info"))
                .control(input)
                .build(ui, theme)?,
        );
    }
    for word in page.settings.config.dictionaries.blocked.iter().rev() {
        let remove = Button::new(tr("dictionaries.blocked_remove")).build(
            ui,
            theme,
            ("unblock", word.as_str()),
            Message::BlockWord(word.clone(), false),
        )?;
        rows.push(
            SettingRow::new(word.as_str())
                .control(remove)
                .build(ui, theme)?,
        );
    }
    group(ui, theme, &rows)
}
