//! The inspector at the end of the window: settings for the paragraph with the cursor, the page and the document,
//! as short sections of buttons that run commands.

use craft::keymap::CommandRef;
use craft::ui::buttons::{Button, ToggleButton};
use craft::ui::contract::{Props as _, Show as _};
use egui::Ui;
use serde_json::json;

use crate::WordApp;

const WIDTH: f32 = 230.0;

fn label(ui: &mut Ui, text: &str) {
    ui.add_space(6.0);
    super::hint(ui, text);
    ui.add_space(2.0);
}

fn choices(ui: &mut Ui, items: &[(&str, &str, serde_json::Value)]) {
    ui.horizontal_wrapped(|ui| {
        for (text, id, params) in items {
            Button::command(CommandRef::with_params(*id, params.clone())).label(tl!(text).to_string()).show(ui);
        }
    });
}

pub(crate) fn show(app: &mut WordApp, ui: &mut Ui) {
    super::column(ui, WIDTH, |ui| {
        egui::ScrollArea::vertical().id_salt("sedge.inspector").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.set_width(WIDTH - 24.0);
                    ui.add_space(10.0);
                    paragraph(app, ui);
                    ui.add_space(14.0);
                    page(ui);
                    ui.add_space(14.0);
                    document(app, ui);
                });
            });
        });
    });
}

fn paragraph(app: &mut WordApp, ui: &mut Ui) {
    super::heading(ui, tl!("Paragraph"));
    let rp = app.session.doc.para_at(&app.session.sel.focus).map(|_| wordcraft_engine::cmd::para::selection_para(&app.session));
    if let Some(rp) = &rp {
        let name = app.session.doc.styles.styles.iter().find(|s| s.id == rp.style).map_or(rp.style.as_str(), |s| s.name.as_str());
        super::hint(ui, &format!("{} {name}", tl!("Style:")));
    }
    label(ui, tl!("Line spacing"));
    choices(
        ui,
        &[
            ("1", "para.lineSpacing", json!({"value": 1.0})),
            ("1.15", "para.lineSpacing", json!({"value": 1.15})),
            ("1.5", "para.lineSpacing", json!({"value": 1.5})),
            ("2", "para.lineSpacing", json!({"value": 2.0})),
        ],
    );
    label(ui, tl!("Space between paragraphs"));
    choices(
        ui,
        &[
            ("Add before", "para.addSpaceBefore", json!({})),
            ("Remove after", "para.removeSpaceAfter", json!({})),
        ],
    );
    label(ui, tl!("Keep together"));
    let (next, lines) = rp.as_ref().map_or((false, false), |r| (r.keep_next, r.keep_lines));
    ui.horizontal_wrapped(|ui| {
        ToggleButton::command(CommandRef::new("para.keepNext")).label(tl!("With next").to_string()).selected(next).show(ui);
        ToggleButton::command(CommandRef::new("para.keepLines")).label(tl!("Lines").to_string()).selected(lines).show(ui);
    });
    ui.add_space(6.0);
    Button::command(CommandRef::new("para.dialog")).label(tl!("More paragraph settings…").to_string()).show(ui);
}

fn page(ui: &mut Ui) {
    super::heading(ui, tl!("Page"));
    label(ui, tl!("Orientation"));
    choices(
        ui,
        &[
            ("Portrait", "layout.orientation", json!({"value": "portrait"})),
            ("Landscape", "layout.orientation", json!({"value": "landscape"})),
        ],
    );
    label(ui, tl!("Margins"));
    choices(
        ui,
        &[
            ("Normal", "layout.margins", json!({"preset": "normal"})),
            ("Narrow", "layout.margins", json!({"preset": "narrow"})),
            ("Wide", "layout.margins", json!({"preset": "wide"})),
        ],
    );
    label(ui, tl!("Size"));
    choices(ui, &[("Letter", "layout.size", json!({"name": "Letter"})), ("A4", "layout.size", json!({"name": "A4"}))]);
    label(ui, tl!("Columns"));
    choices(ui, &[("One", "layout.columns", json!({"count": 1})), ("Two", "layout.columns", json!({"count": 2}))]);
}

fn document(app: &mut WordApp, ui: &mut Ui) {
    super::heading(ui, tl!("Document"));
    ui.add_space(4.0);
    let tracking = app.session.doc.settings.track_changes;
    ToggleButton::command(CommandRef::new("review.trackChanges")).label(tl!("Track changes").to_string()).selected(tracking).show(ui);
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for (text, id) in [("Spelling", "review.spelling"), ("Word count", "review.wordCount"), ("Properties", "file.properties")] {
            Button::command(CommandRef::new(id)).label(tl!(text).to_string()).show(ui);
        }
    });
}
