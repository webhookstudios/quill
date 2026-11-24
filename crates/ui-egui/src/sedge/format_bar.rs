//! The format bar over the page: style, font and size, then icon-only buttons for character and paragraph
//! formatting. Each button shows its state and names itself in its tooltip.

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::ui::buttons::{IconButton, ToggleButton};
use craft::ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _};
use craft::ui::layout_components::Row;
use egui::Ui;
use serde_json::{Value, json};
use wordcraft_doc::props::Align;

use crate::WordApp;
use crate::colors::{Remember, Target};

fn sep(ui: &mut Ui) {
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
}

fn toggle(ui: &mut Ui, icon: &'static str, tip: &str, id: &str, on: bool) {
    ToggleButton::command(CommandRef::new(id))
        .icon(crate::icons::id(icon))
        .icon_only()
        .selected(on)
        .size(craft::theme::ControlSize::Md)
        .tooltip(tl!(tip).to_string())
        .show(ui);
}

fn button(ui: &mut Ui, icon: &'static str, tip: &str, cmd: CommandRef) {
    IconButton::command(crate::icons::id(icon), cmd)
        .label(tl!(tip).to_string())
        .size(craft::theme::ControlSize::Md)
        .tooltip(tl!(tip).to_string())
        .show(ui);
}

pub(crate) fn show(app: &mut WordApp, ui: &mut Ui) {
    let st = wordcraft_engine::cmd::format::state(&app.session);
    let flag = |k: &str| st.get(k).and_then(Value::as_bool).unwrap_or(false);
    let rp = app.session.doc.para_at(&app.session.sel.focus).map(|_| wordcraft_engine::cmd::para::selection_para(&app.session));
    let lists = wordcraft_engine::cmd::para::list_buttons(&app.session.doc, rp.as_ref().and_then(|r| r.numbering));
    let align = rp.as_ref().map_or(Align::Left, |r| r.align.visual(r.bidi));
    Row::new().show(ui, |ui, _| {
        ui.add_space(6.0);
        // Paragraph style.
        let style_id = rp.as_ref().map(|r| r.style.clone()).unwrap_or_default();
        let mut style = app.session.doc.styles.styles.iter().find(|s| s.id == style_id).map_or(style_id, |s| s.name.clone());
        let names: Vec<Entry<String>> =
            app.session.doc.styles.styles.iter().filter(|s| s.quick).map(|s| Entry::new(s.name.clone(), s.name.clone())).collect();
        let out =
            super::capped(ui, 150.0, |ui| craft::ui::pickers::ComboBox::new(tl!("Style").to_string(), Bind::bound(&mut style), &names).show(ui));
        if let Some(v) = out.edit.events.committed() {
            let _ = app.run("para.style", json!({"style": v.trim()}));
        }
        // Font and size.
        let mut family = st.get("font").and_then(Value::as_str).unwrap_or("").to_string();
        let out = super::capped(ui, 170.0, |ui| crate::widgets::font_box(ui, app, tl!("Font").to_string(), &mut family));
        if let Some(f) = out.picked {
            let _ = app.run("format.font", json!({"name": f}));
        }
        let fmt = |s: f64| if s.fract() == 0.0 { format!("{s:.0}") } else { format!("{s}") };
        let mut size = st.get("size").and_then(Value::as_f64).map(fmt).unwrap_or_default();
        // The ladder the grow/shrink steps follow, plus the large sizes the titles of papers and posters use.
        let mut ladder = wordcraft_engine::cmd::format::SIZES.to_vec();
        ladder.extend([32.0, 40.0, 44.0, 54.0, 60.0, 66.0, 80.0, 88.0, 96.0]);
        ladder.sort_by(|a, b| a.total_cmp(b));
        ladder.dedup();
        let sizes: Vec<Entry<String>> = ladder.iter().map(|s| Entry::new(fmt(f64::from(*s)), fmt(f64::from(*s)))).collect();
        button(ui, "minus", "Decrease Font Size", CommandRef::new("format.shrinkFont"));
        let out =
            super::capped(ui, 64.0, |ui| craft::ui::pickers::ComboBox::new(tl!("Font Size").to_string(), Bind::bound(&mut size), &sizes).show(ui));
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
        ToggleButton::command(CommandRef::with_params("para.bullets", json!({})))
            .icon(IconId::new("bullets"))
            .icon_only()
            .selected(lists.bullets)
            .size(craft::theme::ControlSize::Md)
            .tooltip(tl!("Bullets").to_string())
            .show(ui);
        ToggleButton::command(CommandRef::with_params("para.numbering", json!({})))
            .icon(IconId::new("numbering"))
            .icon_only()
            .selected(lists.numbering)
            .size(craft::theme::ControlSize::Md)
            .tooltip(tl!("Numbering").to_string())
            .show(ui);
        button(ui, "outdent", "Decrease Indent", CommandRef::new("para.outdent"));
        button(ui, "indent", "Increase Indent", CommandRef::new("para.indent"));
        sep(ui);
        button(ui, "link", "Link", CommandRef::new("insert.link"));
        button(ui, "table", "Table", CommandRef::with_params("insert.table", json!({"rows": 3, "cols": 3})));
        button(ui, "picture", "Picture", CommandRef::new("insert.picture"));
        button(ui, "newComment", "Comment", CommandRef::new("review.newComment"));
    });
}
