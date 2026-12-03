//! The Book layout panel: sets the document up for print the way a self-published book is usually sent in (a 6 × 9
//! trim, mirrored margins, a justified serif body, chapters that open on a right-hand page), with every setting open
//! to change first. Apply runs `layout.book` with the panel's values, as one undo step.

use craft::ui::contract::{Bind, Entry, Props as _, Show as _};
use egui::{RichText, Ui};
use quill_engine::cmd::book::{TRIMS, defaults};
use serde_json::json;

use crate::WordApp;

/// The panel's values, kept while the window is open. Lengths are inches as typed.
#[derive(Clone, Debug, PartialEq)]
struct Form {
    trim: String,
    inside: String,
    outside: String,
    top: String,
    bottom: String,
    font: String,
    size: String,
    spacing: String,
    indent: String,
    justify: bool,
    hyphenate: bool,
    chapters: String,
    heads: bool,
    title: String,
    author: String,
    numbers: String,
    roman: bool,
    plain_blanks: bool,
}

fn inches(pt: f32) -> String {
    let v = pt / 72.0;
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

impl Default for Form {
    fn default() -> Self {
        Form {
            trim: defaults::TRIM.into(),
            inside: inches(defaults::INSIDE),
            outside: inches(defaults::OUTSIDE),
            top: inches(defaults::TOP),
            bottom: inches(defaults::BOTTOM),
            font: defaults::FONT.into(),
            size: defaults::SIZE.to_string(),
            spacing: defaults::LINE_SPACING.to_string(),
            indent: inches(defaults::INDENT),
            justify: true,
            hyphenate: true,
            chapters: "right".into(),
            heads: true,
            title: String::new(),
            author: String::new(),
            numbers: "center".into(),
            roman: true,
            plain_blanks: true,
        }
    }
}

fn form_id() -> egui::Id {
    egui::Id::unique("sedge.book.form")
}

/// A short labelled field on one line.
fn field(ui: &mut Ui, label: &str, value: &mut String, unit: &str) {
    // The unit goes with the label, so a longer word for it in another language never runs into the box.
    let shown = if unit.is_empty() { label.to_string() } else { format!("{label} ({unit})") };
    ui.horizontal(|ui| {
        ui.add_sized(egui::vec2(124.0, 22.0), egui::Label::new(RichText::new(shown.as_str()).size(12.0)).truncate());
        let w = ui.available_width().min(96.0);
        super::capped(ui, w, |ui| craft::ui::text::TextField::new(shown.clone(), Bind::bound(value)).width_chars(4).show(ui));
    });
}

/// A labelled list of choices on one line: (value, English label).
fn choice(ui: &mut Ui, label: &str, value: &mut String, options: &[(&str, &str)]) {
    // The list shows the words, and they map back to the value.
    let entries: Vec<Entry<String>> = options.iter().map(|(_, l)| Entry::new(tl!(l).to_string(), tl!(l).to_string())).collect();
    let mut shown = options.iter().find(|(v, _)| *v == value.as_str()).map(|(_, l)| tl!(l).to_string()).unwrap_or_default();
    // The label over the list: the choices are too long to share a line in the narrow panel.
    ui.label(RichText::new(label).size(12.0));
    let w = ui.available_width();
    super::capped(ui, w, |ui| craft::ui::pickers::ComboBox::new(label.to_string(), Bind::bound(&mut shown), &entries).show(ui));
    if let Some((v, _)) = options.iter().find(|(_, l)| tl!(l) == shown) {
        *value = v.to_string();
    }
}

fn num(text: &str) -> Option<f64> {
    text.trim().replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite())
}

pub(crate) fn panel(app: &mut WordApp, ui: &mut Ui) {
    let k = super::kit::ink(ui);
    let mut f = ui.data(|d| d.get_temp::<Form>(form_id())).unwrap_or_default();
    super::hint(
        ui,
        tl!(
            "Sets the document up for print as most self-published books are sent in. Change anything below first if your printer asks for something else."
        ),
    );
    ui.add_space(4.0);

    super::kit::caption(ui, tl!("Page"));
    let trims: Vec<(&str, String)> = TRIMS.iter().map(|(id, w, h)| (*id, format!("{w} × {h} in"))).collect();
    let trim_opts: Vec<(&str, &str)> = trims.iter().map(|(id, l)| (*id, l.as_str())).collect();
    choice(ui, tl!("Trim size"), &mut f.trim, &trim_opts);
    field(ui, tl!("Inside"), &mut f.inside, tl!("in"));
    field(ui, tl!("Outside"), &mut f.outside, tl!("in"));
    field(ui, tl!("Top"), &mut f.top, tl!("in"));
    field(ui, tl!("Bottom"), &mut f.bottom, tl!("in"));
    super::hint(ui, tl!("The inside margin is the one at the binding; thicker books need more."));

    super::kit::caption(ui, tl!("Text"));
    ui.label(RichText::new(tl!("Font")).size(12.0));
    // Fonts printers and self-publishing guides commonly suggest; any other can be typed in.
    const BOOK_FONTS: [&str; 10] =
        ["Garamond", "EB Garamond", "Georgia", "Palatino Linotype", "Book Antiqua", "Baskerville", "Caslon", "Bookman", "Times New Roman", "Cambria"];
    let fonts: Vec<Entry<String>> = BOOK_FONTS.iter().map(|n| Entry::new(n.to_string(), n.to_string())).collect();
    let w = ui.available_width();
    super::capped(ui, w, |ui| craft::ui::pickers::ComboBox::new(tl!("Font").to_string(), Bind::bound(&mut f.font), &fonts).show(ui));
    field(ui, tl!("Size"), &mut f.size, tl!("pt"));
    field(ui, tl!("Line spacing"), &mut f.spacing, "×");
    field(ui, tl!("Indent"), &mut f.indent, tl!("in"));
    super::kit_check(ui, tl!("Justify the text"), &mut f.justify);
    super::kit_check(ui, tl!("Hyphenate long words"), &mut f.hyphenate);

    super::kit::caption(ui, tl!("Chapters"));
    choice(
        ui,
        tl!("Each chapter"),
        &mut f.chapters,
        &[("right", "Starts on a right-hand page"), ("next", "Starts on the next page"), ("none", "Runs on")],
    );
    super::hint(ui, tl!("Chapter titles are the paragraphs in the Heading 1 style."));

    super::kit::caption(ui, tl!("Running heads and page numbers"));
    super::kit_check(ui, tl!("Title and author at the top of pages"), &mut f.heads);
    if f.heads {
        ui.label(RichText::new(tl!("Book title")).size(12.0).color(k.muted));
        let w = ui.available_width();
        super::capped(ui, w, |ui| {
            craft::ui::text::TextField::new(tl!("Book title").to_string(), Bind::bound(&mut f.title))
                .placeholder(tl!("The document's title").to_string())
                .width_chars(18)
                .show(ui)
        });
        ui.label(RichText::new(tl!("Author")).size(12.0).color(k.muted));
        super::capped(ui, w, |ui| {
            craft::ui::text::TextField::new(tl!("Author").to_string(), Bind::bound(&mut f.author))
                .placeholder(tl!("The document's author").to_string())
                .width_chars(18)
                .show(ui)
        });
    }
    choice(
        ui,
        tl!("Page numbers"),
        &mut f.numbers,
        &[("center", "At the bottom, centered"), ("outside", "At the outside corners"), ("none", "None")],
    );
    super::kit_check(ui, tl!("Leave blank pages empty"), &mut f.plain_blanks);
    super::hint(ui, tl!("A page left blank so a chapter opens on the right shows no running head or page number."));

    super::kit::caption(ui, tl!("Front matter"));
    super::hint(ui, tl!("The pages before chapter 1. Each goes on a page of its own at the start of the book."));
    let parts: [(&'static str, &str, &str); 4] = [
        ("coverPage", tl!("Add a title page"), "title"),
        ("properties", tl!("Add a copyright page"), "copyright"),
        ("shape.heart", tl!("Add a dedication"), "dedication"),
        ("toc", tl!("Add a table of contents"), "contents"),
    ];
    let mut add: Option<Vec<&str>> = None;
    for (icon, label, part) in parts {
        if super::kit::row_plain(ui, icon, label).clicked() {
            add = Some(vec![part]);
        }
    }
    if super::kit::row_plain(ui, "plus", tl!("Add all four")).clicked() {
        add = Some(vec!["title", "copyright", "dedication", "contents"]);
    }
    super::kit_check(ui, tl!("Number the front matter i, ii, iii"), &mut f.roman);
    if let Some(parts) = add {
        let mut fm = json!({ "parts": parts });
        if !f.title.trim().is_empty() {
            fm["title"] = json!(f.title.trim());
        }
        if !f.author.trim().is_empty() {
            fm["author"] = json!(f.author.trim());
        }
        match app.run("layout.bookFrontMatter", fm) {
            Ok(_) => app.status(tl!("Front matter added at the start. Apply book layout numbers it and starts chapter 1 on page 1.").to_string()),
            Err(e) => app.status(e),
        }
    }

    ui.add_space(10.0);
    let mut params = json!({
        "trim": f.trim, "font": f.font, "justify": f.justify, "hyphenate": f.hyphenate, "chapters": f.chapters,
        "runningHeads": f.heads, "pageNumbers": f.numbers, "plainBlanks": f.plain_blanks,
        "frontNumbers": if f.roman { "roman" } else { "continue" },
    });
    let mut bad = Vec::new();
    for (key, text, scale, name) in [
        ("inside", &f.inside, 72.0, tl!("Inside")),
        ("outside", &f.outside, 72.0, tl!("Outside")),
        ("top", &f.top, 72.0, tl!("Top")),
        ("bottom", &f.bottom, 72.0, tl!("Bottom")),
        ("size", &f.size, 1.0, tl!("Size")),
        ("lineSpacing", &f.spacing, 1.0, tl!("Line spacing")),
        ("indent", &f.indent, 72.0, tl!("Indent")),
    ] {
        match num(text) {
            Some(v) => params[key] = json!(v * scale),
            None => bad.push(name),
        }
    }
    if f.heads {
        if !f.title.trim().is_empty() {
            params["title"] = json!(f.title.trim());
        }
        if !f.author.trim().is_empty() {
            params["author"] = json!(f.author.trim());
        }
    }
    if !bad.is_empty() {
        ui.label(RichText::new(crate::i18n::fmt(tl!("Type a number for: {fields}"), &[("fields", &bad.join(", "))])).size(11.5).color(k.accent));
    }
    let apply = ui
        .add_enabled_ui(bad.is_empty(), |ui| {
            craft::ui::buttons::Button::new(tl!("Apply book layout").to_string()).variant(craft::theme::Variant::PRIMARY).show(ui)
        })
        .inner;
    if apply.response.clicked() {
        match app.run("layout.book", params) {
            Ok(r) => {
                let n = r["chapters"].as_u64().unwrap_or(0);
                app.status(crate::i18n::fmt(tl!("Book layout applied: {n} chapters. Undo takes it all back."), &[("n", &n.to_string())]));
            }
            Err(e) => app.status(e),
        }
    }
    if super::kit::row_plain(ui, "resetGraphic", tl!("Back to the usual book settings")).clicked() {
        f = Form::default();
    }
    ui.data_mut(|d| d.insert_temp(form_id(), f));
}
