//! The References panel: everything the old References and Citations ribbon tabs held, as rows. The table of
//! contents, footnotes and endnotes, citations and the bibliography from the document's own sources (no other app
//! needed), captions, the index, the table of authorities and research; then Zotero's citations, notes and
//! bibliography, which the Zotero desktop app does in its own window (`docs/zotero.md`), unless the user turned
//! that section off in File › Options.

use craft::keymap::CommandRef;
use craft::ui::contract::{Props as _, Show as _, ShowContainer as _, Trigger};
use craft::ui::menu::{Menu, MenuItem};
use egui::Ui;
use serde_json::{Value, json};

use crate::WordApp;

/// A row that opens a menu of commands: (label, command, params, ticked).
fn menu_row(ui: &mut Ui, icon: &'static str, label: &str, items: &[(String, &str, Value, bool)]) {
    let opener = super::kit::row_plain(ui, icon, label);
    Menu::new(label.to_string()).opened_by(&opener, Trigger::Click).show(ui, |ui, _| {
        for (text, id, params, on) in items {
            let item = MenuItem::command(CommandRef::with_params(*id, params.clone())).label(text.clone());
            if *on {
                item.radio_mark(true).show(ui)
            } else {
                item.show(ui)
            };
        }
    });
}

fn row(ui: &mut Ui, icon: &'static str, label: &str, id: &str, params: Value) {
    super::kit::row(ui, icon, label, CommandRef::with_params(id, params));
}

pub(crate) fn references(app: &mut WordApp, ui: &mut Ui) {
    super::kit::caption(ui, tl!("Table of contents"));
    menu_row(
        ui,
        "toc",
        tl!("Insert a table of contents"),
        &[
            (tl!("Automatic table (3 levels)").to_string(), "references.toc", json!({"levels": 3}), false),
            (tl!("Automatic table (2 levels)").to_string(), "references.toc", json!({"levels": 2, "title": "Table of Contents"}), false),
            (tl!("Custom table of contents…").to_string(), "ui.dialog", json!({"name": "toc"}), false),
        ],
    );
    row(ui, "updateTable", tl!("Update the table"), "references.updateToc", json!({}));
    let mut levels = vec![(tl!("Do not show in the table").to_string(), "references.addText", json!({"level": 0}), false)];
    for l in 1..=3u64 {
        levels.push((crate::i18n::fmt(tl!("Level {n}"), &[("n", &l.to_string())]), "references.addText", json!({"level": l}), false));
    }
    menu_row(ui, "addText", tl!("Add this paragraph to the table"), &levels);
    row(ui, "deleteTable", tl!("Remove the table of contents"), "references.removeToc", json!({}));

    super::kit::caption(ui, tl!("Footnotes and endnotes"));
    row(ui, "footnote", tl!("Insert footnote"), "references.footnote", json!({}));
    row(ui, "endnote", tl!("Insert endnote"), "references.endnote", json!({}));
    row(ui, "nextFootnote", tl!("Next footnote"), "references.nextFootnote", json!({}));
    row(ui, "showNotes", tl!("Show notes"), "references.notes", json!({}));
    row(ui, "docPrefs", tl!("Note options…"), "references.noteOptions", json!({}));

    super::kit::caption(ui, tl!("Citations and bibliography"));
    let mut cite: Vec<(String, &str, Value, bool)> = app
        .session
        .doc
        .sources
        .iter()
        .map(|s| (format!("{} — {}", s.author, s.title), "references.citation", json!({"tag": s.tag}), false))
        .collect();
    cite.push((tl!("Add a new source…").to_string(), "ui.dialog", json!({"name": "createSource"}), false));
    menu_row(ui, "citation", tl!("Insert citation"), &cite);
    row(ui, "sources", tl!("Manage sources…"), "references.sources", json!({}));
    let current = app.session.bib_style.clone();
    let styles: Vec<(String, &str, Value, bool)> = quill_engine::cmd::citations::STYLES
        .iter()
        .map(|st| (tl!(st.name).to_string(), "references.citationStyle", json!({"style": st.name}), st.name == current))
        .collect();
    menu_row(ui, "styles", &crate::i18n::fmt(tl!("Citation style: {style}"), &[("style", &current)]), &styles);
    row(ui, "bibliography", tl!("Insert bibliography"), "references.bibliography", json!({}));

    super::kit::caption(ui, tl!("Captions"));
    row(ui, "caption", tl!("Insert caption…"), "references.caption", json!({}));
    row(ui, "tableOfFigures", tl!("Insert table of figures"), "references.tableOfFigures", json!({}));
    row(ui, "update", tl!("Update table of figures"), "references.updateFigures", json!({}));
    row(ui, "crossRef", tl!("Cross-reference…"), "insert.crossReference", json!({}));

    super::kit::caption(ui, tl!("Index"));
    row(ui, "markEntry", tl!("Mark entry…"), "references.markEntry", json!({}));
    row(ui, "index", tl!("Insert index"), "references.index", json!({}));
    row(ui, "update", tl!("Update index"), "references.updateIndex", json!({}));

    super::kit::caption(ui, tl!("Table of authorities"));
    row(ui, "markCitation", tl!("Mark citation…"), "references.markCitation", json!({}));
    row(ui, "tableOfAuthorities", tl!("Insert table of authorities"), "references.tableOfAuthorities", json!({}));
    row(ui, "update", tl!("Update table of authorities"), "references.updateAuthorities", json!({}));

    super::kit::caption(ui, tl!("Research"));
    row(ui, "researcher", tl!("Research a topic…"), "references.researcher", json!({}));

    if app.ui.citations_panel {
        ui.add_space(10.0);
        zotero(ui);
    }
}

/// Zotero's tools: for people who keep their sources in a Zotero library.
fn zotero(ui: &mut Ui) {
    super::heading(ui, tl!("Zotero"));
    super::hint(
        ui,
        tl!("Cite from your Zotero library instead of the document's sources. Keep the Zotero desktop app open: it asks in its own window."),
    );
    super::kit::caption(ui, tl!("Provider"));
    menu_row(
        ui,
        "citation",
        tl!("Citation provider: Zotero"),
        &[(tl!("Zotero").to_string(), "ui.citations.provider", json!({"value": "zotero"}), true)],
    );

    super::kit::caption(ui, tl!("Citations"));
    row(ui, "citation", tl!("Add or edit citation"), "ui.zotero.addEditCitation", json!({}));
    row(ui, "addNote", tl!("Add note"), "ui.zotero.addNote", json!({}));
    row(ui, "pastCitation", tl!("Move past citation"), "caret.pastCitation", json!({}));

    super::kit::caption(ui, tl!("Bibliography"));
    row(ui, "bibliography", tl!("Add or edit bibliography"), "ui.zotero.addEditBibliography", json!({}));

    super::kit::caption(ui, tl!("Document"));
    row(ui, "update", tl!("Refresh"), "ui.zotero.refresh", json!({}));
    row(ui, "docPrefs", tl!("Document preferences"), "ui.zotero.setDocPrefs", json!({}));
    row(ui, "unlinkCitations", tl!("Unlink citations"), "ui.zotero.removeCodes", json!({}));
}
