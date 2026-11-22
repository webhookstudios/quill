//! The library panel beside the rail: templates, ready-made blocks, styles, things to insert and the brand kit.
//! Every card runs registered commands, so an agent can do the same through the automation interface.

use craft::keymap::CommandRef;
use craft::ui::buttons::Button;
use craft::ui::contract::{Props as _, Show as _};
use egui::Ui;
use serde_json::{Value, json};

use super::Panel;
use crate::WordApp;

const WIDTH: f32 = 220.0;

pub(crate) fn show(app: &mut WordApp, ui: &mut Ui) {
    let Some(panel) = super::state(ui.ctx(), app).panel else { return };
    super::column(ui, WIDTH, |ui| {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            super::heading(ui, panel.title());
        });
        ui.add_space(6.0);
        egui::ScrollArea::vertical().id_salt("sedge.library").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.set_width(WIDTH - 20.0);
                    match panel {
                        Panel::Templates => templates(app, ui),
                        Panel::Blocks => blocks(app, ui),
                        Panel::Styles => styles(app, ui),
                        Panel::Insert => insert(ui),
                        Panel::Brand => brand(app, ui),
                    }
                });
            });
        });
    });
}

/// A full-width card button with a title and a one-line description; true when pressed.
fn card(ui: &mut Ui, title: &str, about: &str) -> bool {
    let mut b = Button::new(title.to_string());
    if !about.is_empty() {
        b = b.tooltip(about.to_string());
    }
    let clicked = b.show(ui).response.clicked();
    ui.add_space(4.0);
    clicked
}

fn hint(ui: &mut Ui, text: &str) {
    super::hint(ui, text);
    ui.add_space(6.0);
}

/// Runs `steps` in order and reports the first failure on the status bar.
fn run_steps(app: &mut WordApp, steps: &[(&str, Value)]) {
    for (id, params) in steps {
        if let Err(e) = app.run(id, params.clone()) {
            app.status(format!("{id}: {e}"));
            return;
        }
    }
}

fn templates(app: &mut WordApp, ui: &mut Ui) {
    hint(ui, tl!("Start a new document from one of these."));
    for (title, about, template) in [
        ("Blank", "An empty page", "blank"),
        ("Letter", "Address, date, greeting and signature", "letter"),
        ("Résumé", "Name, contact line and sections", "resume"),
        ("Report", "Title, summary and headed sections", "report"),
        ("Handbook", "A finished example to explore", "sample"),
    ] {
        if card(ui, tl!(title), tl!(about)) {
            run_steps(app, &[("file.new", json!({"template": template}))]);
        }
    }
    ui.add_space(6.0);
    if card(ui, tl!("Your templates…"), tl!("Open a saved template")) {
        run_steps(app, &[("file.newFromTemplate", json!({}))]);
    }
}

fn type_para(style: &str, text: &str) -> [(&'static str, Value); 3] {
    [("para.style", json!({"style": style})), ("text.insert", json!({"text": text})), ("text.newParagraph", json!({}))]
}

fn blocks(app: &mut WordApp, ui: &mut Ui) {
    hint(ui, tl!("Ready-made pieces, added where the cursor is."));
    if card(ui, tl!("Title and subtitle"), tl!("A large title with a line under it")) {
        let mut s: Vec<(&str, Value)> = type_para("Title", tl!("Document title")).into();
        s.extend(type_para("Subtitle", tl!("A short line about this document")));
        s.push(("para.style", json!({"style": "Normal"})));
        run_steps(app, &s);
    }
    if card(ui, tl!("Section"), tl!("A heading and a paragraph")) {
        let mut s: Vec<(&str, Value)> = type_para("Heading 1", tl!("Section heading")).into();
        s.extend(type_para("Normal", tl!("Write this section here.")));
        run_steps(app, &s);
    }
    if card(ui, tl!("Pull quote"), tl!("A line set apart from the text")) {
        let mut s: Vec<(&str, Value)> = type_para("Quote", tl!("A line worth repeating.")).into();
        s.push(("para.style", json!({"style": "Normal"})));
        run_steps(app, &s);
    }
    if card(ui, tl!("Callout"), tl!("A highlighted note")) {
        let mut s: Vec<(&str, Value)> = type_para("Intense Quote", tl!("Note: something readers should not miss.")).into();
        s.push(("para.style", json!({"style": "Normal"})));
        run_steps(app, &s);
    }
    if card(ui, tl!("Checklist"), tl!("Boxes to tick")) {
        run_steps(
            app,
            &[
                ("para.bullets", json!({"kind": "☐"})),
                ("text.insert", json!({"text": tl!("First item")})),
                ("text.newParagraph", json!({})),
                ("text.insert", json!({"text": tl!("Second item")})),
            ],
        );
    }
    if card(ui, tl!("Two-column table"), tl!("Labels on the left, details on the right")) {
        run_steps(app, &[("insert.table", json!({"rows": 4, "cols": 2}))]);
    }
    if card(ui, tl!("Cover page"), tl!("A first page with title and author")) {
        run_steps(app, &[("insert.coverPage", json!({}))]);
    }
    if card(ui, tl!("Table of contents"), tl!("Built from your headings")) {
        run_steps(app, &[("references.toc", json!({}))]);
    }
}

fn styles(app: &mut WordApp, ui: &mut Ui) {
    hint(ui, tl!("Applies to the paragraph with the cursor."));
    let names: Vec<String> = app
        .session
        .doc
        .styles
        .styles
        .iter()
        .filter(|s| s.quick && matches!(serde_json::to_value(&s.kind).ok().as_ref().and_then(Value::as_str), Some("paragraph")))
        .map(|s| s.name.clone())
        .collect();
    for name in names {
        if card(ui, &name, "") {
            run_steps(app, &[("para.style", json!({"style": name}))]);
        }
    }
    ui.add_space(6.0);
    craft::ui::buttons::Button::command(CommandRef::new("styles.pane")).label(tl!("All styles…").to_string()).show(ui);
}

fn insert(ui: &mut Ui) {
    hint(ui, tl!("Added where the cursor is."));
    for (label, cmd, params) in [
        ("Table", "insert.table", json!({"rows": 3, "cols": 3})),
        ("Picture…", "insert.picture", json!({})),
        ("Icon…", "insert.icon", json!({})),
        ("Shape", "insert.shape", json!({"kind": "roundedRectangle"})),
        ("Chart…", "insert.chart", json!({})),
        ("Text box", "insert.textBox", json!({})),
        ("Equation", "insert.equation", json!({})),
        ("Symbol…", "insert.symbol", json!({})),
        ("Link…", "insert.link", json!({})),
        ("Page break", "insert.pageBreak", json!({})),
        ("Header", "insert.editHeader", json!({})),
        ("Footer", "insert.editFooter", json!({})),
        ("Page number", "insert.pageNumber", json!({})),
        ("Date", "insert.dateTime", json!({})),
        ("Comment", "review.newComment", json!({})),
    ] {
        Button::command(CommandRef::with_params(cmd, params)).label(tl!(label).to_string()).show(ui);
        ui.add_space(4.0);
    }
}

fn brand(app: &mut WordApp, ui: &mut Ui) {
    hint(ui, tl!("Sets the document's heading and body fonts and its accent colours."));
    for (title, about, theme) in [
        ("Sedge", "Young Serif headings, Public Sans text, teal accents", "Sedge"),
        ("Studio", "Georgia throughout, warm accents", "Studio"),
        ("Gallery", "Neutral sans-serif, bold accents", "Gallery"),
    ] {
        if card(ui, tl!(title), tl!(about)) {
            run_steps(app, &[("design.theme", json!({"name": theme}))]);
        }
    }
}
