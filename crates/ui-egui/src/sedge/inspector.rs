//! The Format panel at the end of the window: settings for the paragraph with the cursor, the page and the
//! document, as short sections of buttons that run commands, and the document's live facts on a card.

use craft::keymap::CommandRef;
use craft::ui::buttons::{Button, ToggleButton};
use craft::ui::contract::{Bind, Entry, Props as _, Show as _};
use craft::ui::pickers::ComboBox;
use egui::Ui;
use serde_json::json;

use crate::WordApp;

const WIDTH: f32 = 230.0;

/// A spacing multiple or length without a trailing ".0".
fn fmt_multiple(x: f32) -> String {
    // f32 carries 1.15 as 1.1499999…: round to hundredths before printing.
    let x = (f64::from(x) * 100.0).round() / 100.0;
    if x.fract() == 0.0 { format!("{x:.0}") } else { format!("{x}") }
}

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

/// A combo box of presets that also takes a typed value: the picked or typed text is handed to `commit`,
/// which maps it to a command run.
fn combo(app: &mut WordApp, ui: &mut Ui, label: &str, current: String, entries: &[Entry<String>], commit: impl FnOnce(&mut WordApp, &str)) {
    let mut shown = current;
    let out = ComboBox::new(label.to_string(), Bind::bound(&mut shown), entries).show(ui);
    if let Some(v) = out.edit.events.committed() {
        commit(app, v.trim());
    }
}

fn entries(labels: &[&str]) -> Vec<Entry<String>> {
    labels.iter().map(|l| Entry::new(tl!(l).to_string(), tl!(l).to_string())).collect()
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
                    page(app, ui);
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
    let current = rp.as_ref().map_or_else(
        || "1".to_string(),
        |r| match r.line_spacing {
            wordcraft_doc::props::LineSpacing::Multiple(x) => fmt_multiple(x),
            wordcraft_doc::props::LineSpacing::AtLeast(pt) => crate::i18n::fmt(tl!("At least {pt} pt"), &[("pt", &fmt_multiple(pt))]),
            wordcraft_doc::props::LineSpacing::Exactly(pt) => crate::i18n::fmt(tl!("Exactly {pt} pt"), &[("pt", &fmt_multiple(pt))]),
        },
    );
    combo(app, ui, tl!("Line spacing"), current, &entries(&["1", "1.15", "1.5", "2", "2.5", "3"]), |app, v| {
        if let Ok(x) = v.parse::<f64>()
            && (0.05..=132.0).contains(&x)
        {
            let _ = app.run("para.lineSpacing", json!({"value": x}));
        }
    });
    label(ui, tl!("Space between paragraphs"));
    choices(ui, &[("Add before", "para.addSpaceBefore", json!({})), ("Remove after", "para.removeSpaceAfter", json!({}))]);
    label(ui, tl!("Keep together"));
    let (next, lines) = rp.as_ref().map_or((false, false), |r| (r.keep_next, r.keep_lines));
    ui.horizontal_wrapped(|ui| {
        ToggleButton::command(CommandRef::new("para.keepNext")).label(tl!("With next").to_string()).selected(next).show(ui);
        ToggleButton::command(CommandRef::new("para.keepLines")).label(tl!("Lines").to_string()).selected(lines).show(ui);
    });
    ui.add_space(6.0);
    Button::command(CommandRef::new("para.dialog")).label(tl!("More paragraph settings…").to_string()).show(ui);
}

fn page(app: &mut WordApp, ui: &mut Ui) {
    super::heading(ui, tl!("Page"));
    label(ui, tl!("Orientation"));
    choices(
        ui,
        &[("Portrait", "layout.orientation", json!({"value": "portrait"})), ("Landscape", "layout.orientation", json!({"value": "landscape"}))],
    );
    label(ui, tl!("Margins"));
    const MARGIN_PRESETS: [(&str, &str); 5] =
        [("Normal", "normal"), ("Narrow", "narrow"), ("Moderate", "moderate"), ("Wide", "wide"), ("Mirrored", "mirrored")];
    let custom_margins = tl!("Custom Margins…").to_string();
    let current = match wordcraft_engine::cmd::page::margins_preset_at(&app.session) {
        Some(id) => MARGIN_PRESETS.iter().find(|(_, k)| *k == id).map_or_else(|| tl!("Custom").to_string(), |(l, _)| tl!(l).to_string()),
        None => tl!("Custom").to_string(),
    };
    let mut margin_entries = entries(&MARGIN_PRESETS.map(|(l, _)| l));
    margin_entries.push(Entry::new(custom_margins.clone(), custom_margins.clone()));
    combo(app, ui, tl!("Margins"), current, &margin_entries, |app, v| {
        if v == custom_margins {
            let _ = app.run("ui.dialog", json!({"name": "pageSetup"}));
        } else if let Some((_, k)) = MARGIN_PRESETS.iter().find(|(l, _)| tl!(l) == v) {
            let _ = app.run("layout.margins", json!({"preset": k}));
        }
    });
    label(ui, tl!("Size"));
    let sect = wordcraft_engine::cmd::page::sect(&app.session);
    let current = wordcraft_geom::paper_name(sect.page_w, sect.page_h).unwrap_or("Custom").to_string();
    let more_sizes = tl!("More Sizes…").to_string();
    let mut size_entries: Vec<Entry<String>> = wordcraft_geom::PAPER_SIZES.iter().map(|(n, _, _)| Entry::new(n.to_string(), n.to_string())).collect();
    size_entries.push(Entry::new(more_sizes.clone(), more_sizes.clone()));
    combo(app, ui, tl!("Size"), current, &size_entries, |app, v| {
        if v == more_sizes {
            let _ = app.run("ui.dialog", json!({"name": "pageSetup"}));
        } else if wordcraft_geom::paper_by_name(v).is_some() {
            let _ = app.run("layout.size", json!({"name": v}));
        }
    });
    label(ui, tl!("Columns"));
    const COLUMN_PRESETS: [(&str, &str); 5] = [("One", "one"), ("Two", "two"), ("Three", "three"), ("Left", "left"), ("Right", "right")];
    let column_params = |k: &str| match k {
        "one" => json!({"count": 1}),
        "two" => json!({"count": 2}),
        "three" => json!({"count": 3}),
        other => json!({"preset": other}),
    };
    let more_columns = tl!("More Columns…").to_string();
    let current = match wordcraft_engine::cmd::page::columns_preset_at(&app.session) {
        Some(id) => COLUMN_PRESETS.iter().find(|(_, k)| *k == id).map_or_else(|| tl!("Custom").to_string(), |(l, _)| tl!(l).to_string()),
        None => tl!("Custom").to_string(),
    };
    let mut column_entries = entries(&COLUMN_PRESETS.map(|(l, _)| l));
    column_entries.push(Entry::new(more_columns.clone(), more_columns.clone()));
    combo(app, ui, tl!("Columns"), current, &column_entries, |app, v| {
        if v == more_columns {
            let _ = app.run("ui.dialog", json!({"name": "columns"}));
        } else if let Some((_, k)) = COLUMN_PRESETS.iter().find(|(l, _)| tl!(l) == v) {
            let _ = app.run("layout.columns", column_params(k));
        } else if let Ok(n) = v.parse::<u32>()
            && (1..=12).contains(&n)
        {
            let _ = app.run("layout.columns", json!({"count": n}));
        }
    });
}

fn document(app: &mut WordApp, ui: &mut Ui) {
    use craft::theme::Variant;
    use craft::ui::contract::{ShowContainer as _, Trigger};
    use craft::ui::menu::Menu;
    use craft::ui::runtime::env::Env;

    super::heading(ui, tl!("Document"));
    ui.add_space(4.0);
    let tracking = app.session.doc.settings.track_changes;
    ToggleButton::command(CommandRef::new("review.trackChanges")).label(tl!("Track changes").to_string()).selected(tracking).show(ui);
    ui.add_space(8.0);
    // The live facts of the document on a card: a click on the words opens Word Count, one on the
    // language the proofing-language menu, as the status bar's items do.
    let counts = app.cached_status_counts();
    let words = crate::chrome::status_count_text(crate::StatusCount::Words, counts.words, None);
    let pages = crate::i18n::fmt(tl!("{pages} pages"), &[("pages", &app.session.layout().pages.len().to_string())]);
    let language = crate::ribbon::caret_language(app);
    let tokens = &Env::of(ui).tokens;
    let fill = tokens.color.surface.panel;
    let edge = tokens.color.line.border;
    let radius = tokens.shape.radius.panel;
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(fill.0[0], fill.0[1], fill.0[2], fill.0[3]))
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(edge.0[0], edge.0[1], edge.0[2], edge.0[3])))
        .corner_radius(radius)
        .inner_margin(egui::Margin::same(6))
        .show(ui, |ui| {
            ui.set_width(WIDTH - 24.0 - 12.0);
            let out = Button::new(words).variant(Variant::GHOST).show(ui);
            if out.response.clicked() {
                let _ = app.run("ui.dialog", json!({"name": "wordCount"}));
            }
            super::hint(ui, &pages);
            let out = Button::new(language).variant(Variant::GHOST).show(ui);
            let menu = Menu::new(tl!("Language").to_string())
                .opened_by(&out.response, Trigger::Click)
                .show(ui, |ui, _| crate::ribbon::language_menu(ui, app));
            use craft::ui::runtime::overlay::CloseReason;
            if matches!(menu.closed, Some(CloseReason::Outside | CloseReason::Escape)) {
                app.canvas.focus_page_after_menu(ui.ctx(), out.response.id);
            }
        });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        for (text, id) in [("Spelling", "review.spelling"), ("Properties", "file.properties")] {
            Button::command(CommandRef::new(id)).label(tl!(text).to_string()).show(ui);
        }
    });
}
