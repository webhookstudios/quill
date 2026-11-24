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
                        Panel::Brand => design(app, ui),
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

/// One ready-made piece: its words, the commands that insert it at the cursor and a mini preview of the result.
struct BlockSpec {
    name: &'static str,
    about: &'static str,
    preview_h: f32,
    steps: fn() -> Vec<(&'static str, Value)>,
    preview: fn() -> Vec<wordcraft_doc::Block>,
}

fn para(style: &str, text: &str) -> wordcraft_doc::Block {
    use wordcraft_doc::{CharProps, Paragraph};
    let mut p = Paragraph::with_text(text, CharProps::default()).styled(style);
    p.props.space_before = Some(0.0);
    p.props.space_after = Some(0.0);
    wordcraft_doc::Block::Para(p)
}

/// The ready-made pieces the Blocks panel offers, in panel order.
fn block_specs() -> [BlockSpec; 8] {
    use wordcraft_doc::{Block, CharProps, Paragraph, Table};
    [
        BlockSpec {
            name: "Title and subtitle",
            about: "A large title with a line under it",
            preview_h: 56.0,
            steps: || {
                let mut s: Vec<(&str, Value)> = type_para("Title", tl!("Document title")).into();
                s.extend(type_para("Subtitle", tl!("A short line about this document")));
                s.push(("para.style", json!({"style": "Normal"})));
                s
            },
            preview: || vec![para("Title", "Document title"), para("Subtitle", "A short line about this document")],
        },
        BlockSpec {
            name: "Section",
            about: "A heading and a paragraph",
            preview_h: 56.0,
            steps: || {
                let mut s: Vec<(&str, Value)> = type_para("Heading 1", tl!("Section heading")).into();
                s.extend(type_para("Normal", tl!("Write this section here.")));
                s
            },
            preview: || vec![para("Heading1", "Section heading"), para("Normal", "Body text in a short paragraph to show spacing.")],
        },
        BlockSpec {
            name: "Pull quote",
            about: "A line set apart from the text",
            preview_h: 40.0,
            steps: || {
                let mut s: Vec<(&str, Value)> = type_para("Quote", tl!("A line worth repeating.")).into();
                s.push(("para.style", json!({"style": "Normal"})));
                s
            },
            preview: || vec![para("Quote", "A line worth repeating.")],
        },
        BlockSpec {
            name: "Callout",
            about: "A highlighted note",
            preview_h: 40.0,
            steps: || {
                let mut s: Vec<(&str, Value)> = type_para("Intense Quote", tl!("Note: something readers should not miss.")).into();
                s.push(("para.style", json!({"style": "Normal"})));
                s
            },
            preview: || vec![para("IntenseQuote", "Note: something readers should not miss.")],
        },
        BlockSpec {
            name: "Checklist",
            about: "Boxes to tick",
            preview_h: 40.0,
            steps: || {
                vec![
                    ("para.bullets", json!({"kind": "☐"})),
                    ("text.insert", json!({"text": tl!("First item")})),
                    ("text.newParagraph", json!({})),
                    ("text.insert", json!({"text": tl!("Second item")})),
                ]
            },
            preview: || vec![para("Normal", "☐  First item"), para("Normal", "☐  Second item")],
        },
        BlockSpec {
            name: "Two-column table",
            about: "Labels on the left, details on the right",
            preview_h: 56.0,
            steps: || vec![("insert.table", json!({"rows": 4, "cols": 2}))],
            preview: || {
                let mut tb = Table::new(3, 2, 150.0);
                for (r, row) in tb.rows.iter_mut().enumerate() {
                    for (c, cell) in row.cells.iter_mut().enumerate() {
                        let text = if c == 0 { ["Name", "Date", "Place"].get(r).copied().unwrap_or("") } else { "…" };
                        cell.blocks = vec![std::sync::Arc::new(Block::Para(Paragraph::with_text(text, CharProps::default())))];
                    }
                }
                vec![Block::Table(tb)]
            },
        },
        BlockSpec {
            name: "Cover page",
            about: "A first page with title and author",
            preview_h: 56.0,
            steps: || vec![("insert.coverPage", json!({}))],
            preview: || vec![para("Title", "Document title"), para("Subtitle", "Author")],
        },
        BlockSpec {
            name: "Table of contents",
            about: "Built from your headings",
            preview_h: 56.0,
            steps: || vec![("references.toc", json!({}))],
            preview: || vec![para("Heading1", "Contents"), para("Normal", "Section one   1"), para("Normal", "Section two   2")],
        },
    ]
}

/// A Blocks card's picture: the piece laid out with the document's own styles, as a small page.
fn block_image(doc: &wordcraft_doc::Document, spec: &BlockSpec, w: f32, ppp: f32, dark_page: bool, dark: bool) -> egui::ColorImage {
    use crate::previews::{SnippetOptions, snippet_blocks};
    let options = SnippetOptions { width: w, height: spec.preview_h, pixels_per_point: ppp, margin: 6.0, paper: None, dark: dark_page };
    let Some(mut img) = snippet_blocks(doc, (spec.preview)(), options) else {
        return egui::ColorImage::filled([1, 1], egui::Color32::TRANSPARENT);
    };
    if dark && !dark_page {
        crate::previews::dim(&mut img);
    }
    img
}

/// The document position under a screen point, for a block dropped on a page.
fn drop_target(app: &mut WordApp, p: egui::Pos2) -> Option<(Value, usize)> {
    let pp = app.canvas.shown.pages.iter().find(|pp| pp.rect.contains(p))?;
    let at = pp.to_page(p);
    let story = app.session.sel.focus.story;
    let pos = app.session.layout().hit(pp.page, at.x as f32, at.y as f32, story)?;
    Some((serde_json::to_value(&pos).unwrap_or_default(), pp.page))
}

fn blocks(app: &mut WordApp, ui: &mut Ui) {
    use craft::ui::display::{Picture, PictureSize};
    use craft::ui::runtime::env::Env;

    hint(ui, tl!("Click to add at the cursor, or drag onto the page."));
    let mode = Env::of(ui).view().mode();
    let dark = mode == craft::theme::Mode::Dark;
    let dark_page = app.session.view.dark_mode;
    let ppp = ui.ctx().pixels_per_point();
    let revision = crate::previews::style_revision(app, mode);
    let specs = block_specs();
    let tokens = &Env::of(ui).tokens;
    let rgb = |c: craft::theme::Rgba| egui::Color32::from_rgba_unmultiplied(c.0[0], c.0[1], c.0[2], c.0[3]);
    let (fill, border, hover, text) =
        (rgb(tokens.color.surface.panel), rgb(tokens.color.line.border), rgb(tokens.color.state.hover), rgb(tokens.color.text.normal));
    let radius = tokens.shape.radius.control;
    let mut st = super::state(ui.ctx(), app);
    let mut insert: Option<(usize, Option<egui::Pos2>)> = None;
    {
        let doc = &app.session.doc;
        for (i, spec) in specs.iter().enumerate() {
            let w = ui.available_width();
            let h = spec.preview_h + 30.0;
            let (rect, response) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click_and_drag());
            let response = response.on_hover_text(tl!(spec.about));
            let hovering = response.hovered() || st.block_drag.is_some_and(|d| d.index == i);
            ui.painter().rect_filled(rect, radius, if hovering { hover } else { fill });
            ui.painter().rect_stroke(rect, radius, egui::Stroke::new(1.0, border), egui::StrokeKind::Inside);
            let key = crate::previews::picture_key(&("sedge.block", i, w.to_bits(), ppp.to_bits(), dark, dark_page));
            let maker = || block_image(doc, spec, w - 20.0, ppp, dark_page, dark);
            let mut child =
                ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(8.0, 6.0))).layout(egui::Layout::top_down(egui::Align::Min)));
            Picture::new(tl!(spec.name).to_string(), key, &maker).revision(revision).extent(PictureSize::DevicePixels).show(&mut child);
            child.add_space(2.0);
            child.label(egui::RichText::new(tl!(spec.name)).size(11.0).color(text));
            if response.drag_started() {
                st.block_drag = Some(super::BlockDrag { index: i });
            }
            if response.clicked() {
                insert = Some((i, None));
                st.block_drag = None;
            }
            if response.drag_stopped() && st.block_drag.is_some_and(|d| d.index == i) {
                insert = Some((i, ui.ctx().pointer_latest_pos()));
                st.block_drag = None;
            }
            ui.add_space(6.0);
        }
    }
    // The drag ghost: the piece's name follows the pointer while it is held.
    if let Some(drag) = st.block_drag
        && let Some(pos) = ui.ctx().pointer_latest_pos()
    {
        let name = tl!(specs[drag.index].name);
        egui::Area::new(egui::Id::unique(("sedge.block.ghost", app.windows.window_key())))
            .order(egui::Order::Tooltip)
            .current_pos(pos + egui::vec2(14.0, 10.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.label(egui::RichText::new(name).size(12.0));
                });
            });
    }
    if let Some((i, at)) = insert {
        // A click adds at the cursor; a drag adds where on a page it ended, or nowhere off one.
        let place = match at {
            None => true,
            Some(p) => match drop_target(app, p) {
                Some((pos, page)) => match app.run("caret.set", json!({"pos": pos})) {
                    Ok(_) => {
                        app.session.page_hint = page;
                        true
                    }
                    Err(e) => {
                        app.status(format!("caret.set: {e}"));
                        false
                    }
                },
                None => false,
            },
        };
        if place {
            run_steps(app, &(specs[i].steps)());
        }
    }
    super::set_state(ui.ctx(), app, st);
}

/// A Styles row's picture: the style's name set in the style itself, the paper taken out so the row's fill
/// shows through.
fn style_name_image(doc: &wordcraft_doc::Document, id: &str, name: &str, h: f32, ppp: f32, dark_page: bool, dark: bool) -> egui::ColorImage {
    use wordcraft_doc::{CharProps, Paragraph};
    let mut p = Paragraph::with_text(name, CharProps::default()).styled(id);
    p.props.space_before = Some(0.0);
    p.props.space_after = Some(0.0);
    p.props.align = Some(wordcraft_doc::Align::Left);
    p.props.borders = None;
    p.props.shading = None;
    let Some(mut img) = crate::previews::style_snippet(doc, p, WIDTH - 40.0, h, ppp, 2.0, dark_page) else {
        return egui::ColorImage::filled([1, 1], egui::Color32::TRANSPARENT);
    };
    if dark && !dark_page {
        crate::previews::dim(&mut img);
    }
    if !dark_page {
        crate::ribbon::clear_white_paper(&mut img);
    }
    img
}

fn styles(app: &mut WordApp, ui: &mut Ui) {
    use craft::ui::display::{Picture, PictureSize};
    use craft::ui::runtime::env::Env;

    hint(ui, tl!("Applies to the paragraph with the cursor."));
    let mode = Env::of(ui).view().mode();
    let dark = mode == craft::theme::Mode::Dark;
    let dark_page = app.session.view.dark_mode;
    let ppp = ui.ctx().pixels_per_point();
    let revision = crate::previews::style_revision(app, mode);
    let current = wordcraft_engine::cmd::para::selection_para(&app.session).style;
    let entries: Vec<(String, String)> = app
        .session
        .doc
        .styles
        .gallery()
        .iter()
        .filter(|s| matches!(serde_json::to_value(s.kind).ok().as_ref().and_then(Value::as_str), Some("paragraph")))
        .map(|s| (s.id.clone(), crate::i18n::style_name(s)))
        .collect();
    let tokens = &Env::of(ui).tokens;
    let rgb = |c: craft::theme::Rgba| egui::Color32::from_rgba_unmultiplied(c.0[0], c.0[1], c.0[2], c.0[3]);
    let (accent, on, hover) = (rgb(tokens.color.accent.solid), rgb(tokens.color.accent.soft), rgb(tokens.color.state.hover));
    let radius = tokens.shape.radius.control;
    let mut picked = None;
    {
        let doc = &app.session.doc;
        for (id, name) in &entries {
            // The row is as tall as the style's own line, so a big style reads big.
            let size = doc.styles.resolve_char(Some(id), &wordcraft_doc::CharProps::default()).size;
            let h = (size * 1.3 + 10.0).clamp(22.0, 64.0);
            let key = crate::previews::picture_key(&("sedge.style", id, ppp.to_bits(), dark, dark_page));
            let maker = || style_name_image(doc, id, name, h, ppp, dark_page, dark);
            let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::click());
            if *id == current {
                ui.painter().rect_filled(rect, radius, on);
                let pill = egui::Rect::from_center_size(egui::pos2(rect.left() + 2.0, rect.center().y), egui::vec2(3.0, rect.height() - 10.0));
                ui.painter().rect_filled(pill, 1.5, accent);
            } else if response.hovered() {
                ui.painter().rect_filled(rect, radius, hover);
            }
            let mut child =
                ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(10.0, 2.0))).layout(egui::Layout::top_down(egui::Align::Min)));
            Picture::new(name.clone(), key, &maker).revision(revision).extent(PictureSize::DevicePixels).show(&mut child);
            if response.clicked() {
                picked = Some(id.clone());
            }
            ui.add_space(2.0);
        }
    }
    if let Some(id) = picked {
        run_steps(app, &[("para.style", json!({"style": id}))]);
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

/// A Design card: the look's name, its two fonts and its accent colours as a swatch row; true when pressed.
fn design_card(ui: &mut Ui, name: &str, heading: &str, body: &str, accents: [wordcraft_doc::Rgb; 6], active: bool) -> bool {
    use craft::ui::runtime::env::Env;
    let tokens = &Env::of(ui).tokens;
    let rgb = |c: craft::theme::Rgba| egui::Color32::from_rgba_unmultiplied(c.0[0], c.0[1], c.0[2], c.0[3]);
    let (fill, border, hover, text, muted, accent) = (
        rgb(tokens.color.surface.panel),
        rgb(tokens.color.line.border),
        rgb(tokens.color.state.hover),
        rgb(tokens.color.text.normal),
        rgb(tokens.color.text.muted),
        rgb(tokens.color.accent.solid),
    );
    let radius = tokens.shape.radius.control;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 58.0), egui::Sense::click());
    ui.painter().rect_filled(rect, radius, if response.hovered() { hover } else { fill });
    let stroke = if active { egui::Stroke::new(1.5, accent) } else { egui::Stroke::new(1.0, border) };
    ui.painter().rect_stroke(rect, radius, stroke, egui::StrokeKind::Inside);
    let inner = rect.shrink2(egui::vec2(10.0, 8.0));
    ui.painter().text(inner.left_top(), egui::Align2::LEFT_TOP, name, egui::FontId::proportional(13.0), text);
    let fonts = if heading == body { heading.to_string() } else { format!("{heading} · {body}") };
    ui.painter().text(inner.left_top() + egui::vec2(0.0, 18.0), egui::Align2::LEFT_TOP, fonts, egui::FontId::proportional(10.5), muted);
    for (i, c) in accents.iter().enumerate() {
        let c = egui::Color32::from_rgb(c.0, c.1, c.2);
        let center = egui::pos2(inner.left() + 7.0 + i as f32 * 18.0, inner.bottom() - 7.0);
        ui.painter().circle(center, 6.0, c, egui::Stroke::new(1.0, border));
    }
    response.clicked()
}

/// The Design panel: the document's looks (heading and body fonts, accent colours), plus a make-your-own row.
fn design(app: &mut WordApp, ui: &mut Ui) {
    hint(ui, tl!("Sets the document's heading and body fonts and its accent colours."));
    let current = app.session.doc.settings.theme_name.to_lowercase();
    let mut picked = None;
    for t in wordcraft_engine::cmd::design::THEMES {
        if design_card(ui, t.0, t.1, t.2, t.3, t.0.to_lowercase() == current) {
            picked = Some(t.0);
        }
        ui.add_space(6.0);
    }
    if let Some(name) = picked {
        run_steps(app, &[("design.theme", json!({"name": name}))]);
    }
    ui.add_space(4.0);
    super::heading(ui, tl!("Your own"));
    hint(ui, tl!("Pick fonts and a palette; the look is yours."));
    let mut heading = app.session.doc.settings.major_font.to_string();
    let mut body = app.session.doc.settings.minor_font.to_string();
    ui.label(tl!("Headings"));
    let out = crate::widgets::font_box(ui, app, tl!("Heading font").to_string(), &mut heading);
    if let Some(f) = out.picked {
        run_steps(app, &[("design.themeFonts", json!({"heading": f, "body": body}))]);
    }
    ui.add_space(4.0);
    ui.label(tl!("Body"));
    let out = crate::widgets::font_box(ui, app, tl!("Body font").to_string(), &mut body);
    if let Some(f) = out.picked {
        run_steps(app, &[("design.themeFonts", json!({"heading": heading, "body": f}))]);
    }
    ui.add_space(6.0);
    ui.label(tl!("Palette"));
    let mut palette = None;
    ui.horizontal_wrapped(|ui| {
        for t in wordcraft_engine::cmd::design::THEMES {
            let c = egui::Color32::from_rgb(t.3[0].0, t.3[0].1, t.3[0].2);
            let (rect, response) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
            ui.painter().circle(rect.center(), 9.0, c, egui::Stroke::new(1.0, egui::Color32::from_rgb(t.3[1].0, t.3[1].1, t.3[1].2)));
            let response = response.on_hover_text(t.0);
            if response.clicked() {
                palette = Some(t.0);
            }
        }
    });
    if let Some(name) = palette {
        run_steps(app, &[("design.themeColors", json!({"name": name}))]);
    }
}
