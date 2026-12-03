//! The format bar over the page: style, font and size, then icon-only buttons for character and paragraph
//! formatting. Each button shows its state and names itself in its tooltip.

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::ui::buttons::{IconButton, ToggleButton};
use craft::ui::contract::{Bind, Entry, Props as _, Show as _, Sizing};
use craft::ui::style::GlyphRole;
use egui::Ui;
use quill_doc::props::Align;
use serde_json::{Value, json};

use crate::WordApp;
use crate::colors::{Remember, Target};

fn sep(ui: &mut Ui) {
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);
}

fn toggle(ui: &mut Ui, icon: &'static str, tip: &str, id: &str, on: bool) {
    toggle_with(ui, crate::icons::id(icon), tip, CommandRef::new(id), on);
}

/// An icon-only toggle at the bar's size: a standard control with the larger tool glyph, so it fills the bar.
fn toggle_with(ui: &mut Ui, icon: IconId, tip: &str, cmd: CommandRef, on: bool) {
    ToggleButton::command(cmd)
        .icon(icon)
        .icon_only()
        .selected(on)
        .size(craft::theme::ControlSize::Md)
        .glyphs(GlyphRole::Tool)
        .tooltip(tl!(tip).to_string())
        .show(ui);
}

fn button(ui: &mut Ui, icon: &'static str, tip: &str, cmd: CommandRef) {
    IconButton::command(crate::icons::id(icon), cmd)
        .label(tl!(tip).to_string())
        .size(craft::theme::ControlSize::Md)
        .glyphs(GlyphRole::Tool)
        .tooltip(tl!(tip).to_string())
        .show(ui);
}

/// A combo box held to `width`: the bar sets each box's width instead of the field's ideal width.
fn sized_combo(ui: &mut Ui, label: &str, width: f32, value: &mut String, entries: &[Entry<String>]) -> craft::ui::pickers::ComboBoxOutput {
    super::capped(ui, width, |ui| {
        craft::ui::runtime::env::with_env(
            ui,
            |overrides| {
                overrides.values.set(craft::ui::buttons::ControlPlace::Ribbon);
            },
            |ui| craft::ui::pickers::ComboBox::new(label.to_string(), Bind::bound(value), entries).sizing(Sizing::FillWidth).show(ui),
        )
    })
}

pub(crate) fn show(app: &mut WordApp, ui: &mut Ui) {
    let st = quill_engine::cmd::format::state(&app.session);
    let flag = |k: &str| st.get(k).and_then(Value::as_bool).unwrap_or(false);
    let rp = app.session.doc.para_at(&app.session.sel.focus).map(|_| quill_engine::cmd::para::selection_para(&app.session));
    let lists = quill_engine::cmd::para::list_buttons(&app.session.doc, rp.as_ref().and_then(|r| r.numbering));
    let align = rp.as_ref().map_or(Align::Left, |r| r.align.visual(r.bidi));
    ui.horizontal_centered(|ui| {
        ui.add_space(6.0);
        // Paragraph style.
        let style_id = rp.as_ref().map(|r| r.style.clone()).unwrap_or_default();
        let mut style = app.session.doc.styles.styles.iter().find(|s| s.id == style_id).map_or(style_id, |s| s.name.clone());
        let names: Vec<Entry<String>> =
            app.session.doc.styles.styles.iter().filter(|s| s.quick).map(|s| Entry::new(s.name.clone(), s.name.clone())).collect();
        let out = sized_combo(ui, tl!("Style"), 150.0, &mut style, &names);
        if let Some(v) = out.edit.events.committed() {
            let _ = app.run("para.style", json!({"style": v.trim()}));
        }
        // Font and size.
        let mut family = st.get("font").and_then(Value::as_str).unwrap_or("").to_string();
        let picked = crate::widgets::font_menu(ui, app, tl!("Font"), &mut family, 236.0);
        if let Some(f) = picked {
            let _ = app.run("format.font", json!({"name": f}));
        }
        let fmt = |s: f64| if s.fract() == 0.0 { format!("{s:.0}") } else { format!("{s}") };
        let mut size = st.get("size").and_then(Value::as_f64).map(fmt).unwrap_or_default();
        // The ladder the grow/shrink steps follow, plus the large sizes the titles of papers and posters use.
        let mut ladder = quill_engine::cmd::format::SIZES.to_vec();
        ladder.extend([32.0, 40.0, 44.0, 54.0, 60.0, 66.0, 80.0, 88.0, 96.0]);
        ladder.sort_by(|a, b| a.total_cmp(b));
        ladder.dedup();
        let sizes: Vec<Entry<String>> = ladder.iter().map(|s| Entry::new(fmt(f64::from(*s)), fmt(f64::from(*s)))).collect();
        button(ui, "minus", "Decrease Font Size", CommandRef::new("format.shrinkFont"));
        let out = sized_combo(ui, tl!("Font Size"), 76.0, &mut size, &sizes);
        if let Some(v) = out.edit.events.committed()
            && let Ok(x) = v.trim().parse::<f64>()
        {
            let _ = app.run("format.size", json!({"size": x}));
        }
        button(ui, "plus", "Increase Font Size", CommandRef::new("format.growFont"));
        sep(ui);
        toggle(ui, "bold", "Bold", "format.bold", flag("bold"));
        toggle(ui, "italic", "Italic", "format.italic", flag("italic"));
        toggle(ui, "underline", "Underline", "format.underline", flag("underline"));
        toggle(ui, "strike", "Strikethrough", "format.strikethrough", flag("strike"));
        crate::ribbon::common::icon_only(ui, |ui| {
            crate::colors::font_color_split(ui, app, tl!("Font Color"), Target::cmd("format.color").remember(Remember::FontColor));
            crate::colors::highlight_split(ui, app, tl!("Text Highlight Color"));
        });
        button(ui, "clear", "Clear All Formatting", CommandRef::new("format.clear"));
        sep(ui);
        toggle(ui, "alignLeft", "Align Left", "para.alignLeft", align == Align::Left);
        toggle(ui, "alignCenter", "Center", "para.alignCenter", align == Align::Center);
        toggle(ui, "alignRight", "Align Right", "para.alignRight", align == Align::Right);
        toggle(ui, "justify", "Justify", "para.justify", align == Align::Justify);
        sep(ui);
        toggle_with(ui, IconId::new("bullets"), "Bullets", CommandRef::with_params("para.bullets", json!({})), lists.bullets);
        toggle_with(ui, IconId::new("numbering"), "Numbering", CommandRef::with_params("para.numbering", json!({})), lists.numbering);
        button(ui, "outdent", "Decrease Indent", CommandRef::new("para.outdent"));
        button(ui, "indent", "Increase Indent", CommandRef::new("para.indent"));
        sep(ui);
        button(ui, "link", "Link", CommandRef::new("insert.link"));
        button(ui, "table", "Table", CommandRef::with_params("insert.table", json!({"rows": 3, "cols": 3})));
        button(ui, "picture", "Picture", CommandRef::new("insert.picture"));
        button(ui, "newComment", "Comment", CommandRef::new("review.newComment"));
    });
}
