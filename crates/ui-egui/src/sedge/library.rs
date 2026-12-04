//! The library panel beside the rail: templates, ready-made blocks, styles, things to insert and the brand kit.
//! Every card runs registered commands, so an agent can do the same through the automation interface.

use craft::keymap::CommandRef;
use craft::ui::contract::Show as _;
use egui::Ui;
use serde_json::{Value, json};

use super::Panel;
use crate::WordApp;

pub(crate) const WIDTH: f32 = 268.0;

/// `left`: the side bar is on the window's left (the panel folds away to the left), else on its right.
pub(crate) fn show(app: &mut WordApp, ui: &mut Ui, left: bool) {
    let Some(panel) = super::state(ui.ctx(), app).panel else { return };
    super::column(ui, "library", WIDTH, |ui| {
        ui.add_space(8.0);
        if super::kit::panel_header(ui, panel.title(), if left { "chevronLeft" } else { "chevronRight" }, tl!("Hide the side panel")) {
            let mut st = super::state(ui.ctx(), app);
            st.panel = None;
            super::set_state(ui.ctx(), app, st);
            return;
        }
        ui.add_space(4.0);
        if panel == Panel::Assistant {
            // Reserve height for the spending footer pinned at the bottom of the Assistant panel bar.
            const SPEND_BAR_H: f32 = 46.0;
            let scroll_h = (ui.available_height() - SPEND_BAR_H).max(120.0);
            egui::ScrollArea::vertical().id_salt("sedge.library").max_height(scroll_h).auto_shrink([false, false]).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.set_width(WIDTH - 12.0 - 16.0);
                        super::assistant::panel(app, ui);
                        ui.add_space(12.0);
                    });
                });
            });
            super::assistant::spending_bar(app, ui);
        } else {
            egui::ScrollArea::vertical().id_salt("sedge.library").auto_shrink([false, false]).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        // Room for the scroll bar at the end, so nothing runs under it.
                        ui.set_width(WIDTH - 12.0 - 16.0);
                        match panel {
                            Panel::Templates => templates(app, ui),
                            Panel::Format => super::inspector::format_body(app, ui),
                            Panel::Blocks => blocks(app, ui),
                            Panel::Styles => styles(app, ui),
                            Panel::Insert => insert(app, ui),
                            Panel::Brand => design(app, ui),
                            Panel::Decor => super::decor::panel(app, ui),
                            Panel::References => super::references::references(app, ui),
                            Panel::Accessibility => super::inspector::accessibility(app, ui),
                            Panel::Book => super::book::panel(app, ui),
                            Panel::Draw => super::tools::draw(app, ui),
                            Panel::Review => super::tools::review(app, ui),
                            Panel::Mailings => super::tools::mailings(app, ui),
                            Panel::View => super::tools::view(app, ui),
                            Panel::Assistant => super::assistant::panel(app, ui),
                            Panel::Table => super::context::table(app, ui),
                            Panel::Picture => super::context::picture(app, ui),
                            Panel::Shape => super::tools::shape(app, ui),
                            Panel::Chart => super::tools::chart(app, ui),
                            Panel::Diagram => super::tools::diagram(app, ui),
                            Panel::Equation => super::tools::equation(app, ui),
                            Panel::HeaderFooter => super::tools::header_footer(app, ui),
                        }
                        ui.add_space(12.0);
                    });
                });
            });
        }
    });
}

fn hint(ui: &mut Ui, text: &str) {
    super::hint(ui, text);
    ui.add_space(6.0);
}

/// Runs `steps` in order and reports the first failure on the status bar.
pub(crate) fn run_steps(app: &mut WordApp, steps: &[(&str, Value)]) {
    for (id, params) in steps {
        if let Err(e) = app.run(id, params.clone()) {
            app.status(format!("{id}: {e}"));
            return;
        }
    }
}

fn templates(app: &mut WordApp, ui: &mut Ui) {
    hint(ui, tl!("Start a new document from one of these."));
    let items: [(&'static str, &str, &str, &str); 10] = [
        ("blankPage", tl!("Blank"), tl!("An empty page"), "blank"),
        ("envelope", tl!("Letter"), tl!("Address, date, greeting and signature"), "letter"),
        ("user", tl!("Résumé"), tl!("Name, contact line and sections"), "resume"),
        ("file", tl!("Report"), tl!("Title, summary and headed sections"), "report"),
        ("showNotes", tl!("Meeting notes"), tl!("Attendees, agenda, decisions and actions"), "meeting"),
        ("pencil", tl!("Essay"), tl!("Introduction, points, conclusion and sources"), "essay"),
        ("chart", tl!("Proposal"), tl!("Need, plan, budget and timeline"), "proposal"),
        ("check", tl!("Lesson plan"), tl!("Goals, materials, steps and checks"), "lesson"),
        ("documentTemplate", tl!("Newsletter"), tl!("Masthead, lead story and short items"), "newsletter"),
        ("readMode", tl!("Handbook"), tl!("A finished example to explore"), "sample"),
    ];
    let tiles: Vec<(&'static str, &str, &str)> = items.iter().map(|(i, l, t, _)| (*i, *l, *t)).collect();
    if let Some(i) = super::kit::tiles(ui, 2, &tiles, |_| false) {
        run_steps(app, &[("file.new", json!({"template": items[i].3}))]);
    }
    let personal = crate::backstage::personal_templates(app);
    if !personal.is_empty() {
        ui.add_space(6.0);
        super::kit::caption(ui, tl!("Your templates"));
        ui.add_space(4.0);
        let personal_tiles: Vec<(&'static str, &str, &str)> = personal
            .iter()
            .map(|t| {
                let icon = super::templates_modal::template_icon(app, &t.path);
                let tip = t.title.as_deref().filter(|s| !s.trim().is_empty()).unwrap_or(&t.path);
                (icon, t.label.as_str(), tip)
            })
            .collect();
        if let Some(i) = super::kit::tiles(ui, 2, &personal_tiles, |_| false) {
            run_steps(app, &[("file.newFromTemplate", json!({"path": personal[i].path}))]);
        }
    }
    ui.add_space(4.0);
    if super::kit::row_plain(ui, "folder", tl!("Your templates…")).clicked() {
        super::templates_modal::open(ui.ctx());
    }
    if app.user_templates_dir().is_some() && super::kit::row_plain(ui, "documentTemplate", tl!("Add a template")).clicked() {
        let _ = app.run("ui.addTemplate", json!({}));
    }
}

/// The steps that type `items` as paragraphs, each in its style, starting in the (empty) paragraph at the caret and
/// leaving no empty paragraph after the last.
fn paras(items: &[(&str, &str)]) -> Vec<(&'static str, Value)> {
    let mut steps = Vec::new();
    for (i, (style, text)) in items.iter().enumerate() {
        if i > 0 {
            steps.push(("text.newParagraph", json!({})));
        }
        steps.push(("para.style", json!({"style": style})));
        steps.push(("text.insert", json!({"text": text})));
    }
    steps
}

/// One ready-made piece: its words, the commands that insert it at the cursor and a mini preview of the result.
struct BlockSpec {
    name: &'static str,
    about: &'static str,
    preview_h: f32,
    steps: fn() -> Vec<(&'static str, Value)>,
    preview: fn() -> Vec<quill_doc::Block>,
}

fn para(style: &str, text: &str) -> quill_doc::Block {
    use quill_doc::{CharProps, Paragraph};
    let mut p = Paragraph::with_text(text, CharProps::default()).styled(style);
    p.props.space_before = Some(0.0);
    p.props.space_after = Some(0.0);
    quill_doc::Block::Para(p)
}

/// The ready-made pieces the Blocks panel offers, in panel order.
fn block_specs() -> [BlockSpec; 14] {
    use quill_doc::{Block, CharProps, Paragraph, Table};
    [
        BlockSpec {
            name: "Title and subtitle",
            about: "A large title with a line under it",
            preview_h: 64.0,
            steps: || paras(&[("Title", tl!("Document title")), ("Subtitle", tl!("A short line about this document"))]),
            preview: || vec![para("Title", "Document title"), para("Subtitle", "A short line about this document")],
        },
        BlockSpec {
            name: "Section",
            about: "A heading and a paragraph",
            preview_h: 72.0,
            steps: || paras(&[("Heading 1", tl!("Section heading")), ("Normal", tl!("Write this section here."))]),
            preview: || vec![para("Heading1", "Section heading"), para("Normal", "Body text in a short paragraph to show spacing.")],
        },
        BlockSpec {
            name: "Pull quote",
            about: "A line set apart from the text",
            preview_h: 40.0,
            steps: || paras(&[("Quote", tl!("A line worth repeating."))]),
            preview: || vec![para("Quote", "A line worth repeating.")],
        },
        BlockSpec {
            name: "Callout",
            about: "A highlighted note",
            preview_h: 68.0,
            steps: || paras(&[("Intense Quote", tl!("Note: something readers should not miss."))]),
            preview: || vec![para("IntenseQuote", "Note: something readers should not miss.")],
        },
        BlockSpec {
            name: "Checklist",
            about: "Boxes to tick",
            preview_h: 40.0,
            steps: || {
                vec![
                    ("para.style", json!({"style": "Normal"})),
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
            steps: || vec![("para.style", json!({"style": "Normal"})), ("insert.table", json!({"rows": 4, "cols": 2}))],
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
            preview_h: 64.0,
            steps: || vec![("insert.coverPage", json!({}))],
            preview: || vec![para("Title", "Document title"), para("Subtitle", "Author")],
        },
        BlockSpec {
            name: "Table of contents",
            about: "Built from your headings",
            preview_h: 76.0,
            steps: || vec![("references.toc", json!({}))],
            preview: || vec![para("Heading1", "Contents"), para("Normal", "Section one   1"), para("Normal", "Section two   2")],
        },
        BlockSpec {
            name: "Numbered steps",
            about: "A numbered list of steps",
            preview_h: 60.0,
            steps: || {
                vec![
                    ("para.style", json!({"style": "Normal"})),
                    ("para.numbering", json!({"kind": "numbered"})),
                    ("text.insert", json!({"text": tl!("First step")})),
                    ("text.newParagraph", json!({})),
                    ("text.insert", json!({"text": tl!("Second step")})),
                    ("text.newParagraph", json!({})),
                    ("text.insert", json!({"text": tl!("Third step")})),
                ]
            },
            preview: || vec![para("Normal", "1.  First step"), para("Normal", "2.  Second step"), para("Normal", "3.  Third step")],
        },
        BlockSpec {
            name: "Tip box",
            about: "A short note on a shaded background",
            preview_h: 44.0,
            steps: || {
                vec![
                    ("para.style", json!({"style": "Normal"})),
                    ("para.shading", json!({"color": "E6F1EE", "paragraph": true})),
                    ("text.insert", json!({"text": tl!("Tip: a short, helpful note for the reader.")})),
                ]
            },
            preview: || {
                let mut b = para("Normal", "Tip: a short, helpful note for the reader.");
                if let Block::Para(p) = &mut b {
                    p.props.shading = Some(quill_doc::Rgb(0xE6, 0xF1, 0xEE));
                }
                vec![b]
            },
        },
        BlockSpec {
            name: "Divider",
            about: "A line across the page between parts",
            preview_h: 30.0,
            steps: || vec![("para.style", json!({"style": "Normal"})), ("insert.horizontalLine", json!({}))],
            preview: || {
                let mut b = para("Normal", "");
                if let Block::Para(p) = &mut b {
                    let line = quill_doc::props::Border {
                        style: quill_doc::props::BorderStyle::Single,
                        width: 1.0,
                        color: Some(quill_doc::Rgb(0x80, 0x80, 0x80)),
                        space: 1.0,
                    };
                    p.props.borders = Some(quill_doc::props::Borders { bottom: Some(line), ..Default::default() });
                }
                vec![b]
            },
        },
        BlockSpec {
            name: "Picture caption",
            about: "A caption line for a picture or chart",
            preview_h: 32.0,
            steps: || paras(&[("Caption", tl!("Figure 1: Describe the picture here."))]),
            preview: || vec![para("Caption", "Figure 1: Describe the picture here.")],
        },
        BlockSpec {
            name: "New chapter",
            about: "A heading that starts on a new page",
            preview_h: 60.0,
            steps: || {
                let mut steps = vec![("insert.pageBreak", json!({}))];
                steps.extend(paras(&[("Heading 1", tl!("Chapter title")), ("Normal", tl!("Start writing here."))]));
                steps
            },
            preview: || vec![para("Heading1", "Chapter title"), para("Normal", "Starts on a new page.")],
        },
        BlockSpec {
            name: "Signature",
            about: "A line to sign, with a name and title under it",
            preview_h: 56.0,
            steps: || {
                vec![("para.style", json!({"style": "Normal"})), ("insert.signatureLine", json!({"signer": tl!("Your name"), "title": tl!("Title")}))]
            },
            preview: || vec![para("Normal", "X ____________________"), para("Normal", "Your name"), para("Normal", "Title")],
        },
    ]
}

/// A Blocks card's picture: the piece laid out with the document's own styles, as a small page.
fn block_image(doc: &quill_doc::Document, spec: &BlockSpec, w: f32, ppp: f32, dark_page: bool, dark: bool) -> egui::ColorImage {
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

/// Where a block dropped at a screen point lands: after the paragraph under the point, never inside its text.
/// Holds that paragraph's end, for the caret, and the line that shows the spot on screen.
struct DropSpot {
    pos: quill_doc::Pos,
    page: usize,
    y: f32,
    x: (f32, f32),
}

fn drop_spot(app: &mut WordApp, p: egui::Pos2) -> Option<DropSpot> {
    let (page, rect, scale) = app.canvas.shown.pages.iter().find(|pp| pp.rect.contains(p)).map(|pp| (pp.page, pp.rect, pp.scale))?;
    let at = ((f64::from(p.x - rect.min.x)) / scale, (f64::from(p.y - rect.min.y)) / scale);
    let story = app.session.sel.focus.story;
    let mut pos = app.session.layout().hit(page, at.0 as f32, at.1 as f32, story)?;
    pos.off = app.session.doc.para_at(&pos)?.len();
    let caret = app.session.layout().caret_on(&pos, page)?;
    let (cpage, crect, cscale) = app.canvas.shown.pages.iter().find(|pp| pp.page == caret.page).map(|pp| (pp.page, pp.rect, pp.scale))?;
    let sect = quill_engine::cmd::page::sect(&app.session);
    let sx = |x: f32| crect.min.x + (f64::from(x) * cscale) as f32;
    let y = crect.min.y + (f64::from(caret.top + caret.height) * cscale) as f32 + 4.0;
    Some(DropSpot { pos, page: cpage, y, x: (sx(sect.margin_left), sx(sect.page_w - sect.margin_right)) })
}

/// Adds block `i` as new paragraphs after the paragraph holding `at` (the caret's when `None`). An empty paragraph
/// takes the block itself; otherwise a new one starts after it, so the block never splits a sentence.
fn place_block(app: &mut WordApp, spec: &BlockSpec, at: Option<(quill_doc::Pos, usize)>) {
    let (mut pos, page) = match at {
        Some((pos, page)) => (pos, Some(page)),
        None => (app.session.sel.focus.clone(), None),
    };
    let len = app.session.doc.para_at(&pos).map_or(0, |p| p.len());
    pos.off = len;
    let mut steps: Vec<(&str, Value)> = vec![("caret.set", json!({"pos": serde_json::to_value(&pos).unwrap_or_default()}))];
    if len > 0 {
        steps.push(("text.newParagraph", json!({})));
    }
    steps.extend((spec.steps)());
    if let Some(page) = page {
        app.session.page_hint = page;
    }
    run_steps(app, &steps);
}

fn blocks(app: &mut WordApp, ui: &mut Ui) {
    use craft::ui::display::{Picture, PictureSize};
    use craft::ui::runtime::env::Env;

    hint(ui, tl!("Click to add after the cursor's paragraph, or drag onto the page."));
    let mode = Env::of(ui).view().mode();
    let dark = mode == craft::theme::Mode::Dark;
    let dark_page = app.session.view.dark_mode;
    let ppp = ui.ctx().pixels_per_point();
    let revision = crate::previews::style_revision(app, mode);
    let specs = block_specs();
    let k = super::kit::ink(ui);
    let mut st = super::state(ui.ctx(), app);
    let mut insert: Option<(usize, Option<egui::Pos2>)> = None;
    {
        let doc = &app.session.doc;
        for (i, spec) in specs.iter().enumerate() {
            let w = ui.available_width();
            // The preview on top, then the name on its own row under it, inside the card.
            let h = spec.preview_h + 38.0;
            let (rect, response) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click_and_drag());
            let response = response.on_hover_text(tl!(spec.about));
            let held = st.block_drag.is_some_and(|d| d.index == i);
            ui.painter().rect_filled(rect, k.radius, if response.hovered() || held { k.hover } else { k.fill });
            let stroke = if held { egui::Stroke::new(1.5, k.accent) } else { egui::Stroke::new(1.0, k.border) };
            ui.painter().rect_stroke(rect, k.radius, stroke, egui::StrokeKind::Inside);
            let key = crate::previews::picture_key(&("sedge.block", i, w.to_bits(), ppp.to_bits(), dark, dark_page));
            let maker = || block_image(doc, spec, w - 16.0, ppp, dark_page, dark);
            let preview = egui::Rect::from_min_size(rect.min + egui::vec2(8.0, 8.0), egui::vec2(w - 16.0, spec.preview_h));
            let mut child = ui.new_child(
                egui::UiBuilder::new().id_salt(("sedge.block.card", i)).max_rect(preview).layout(egui::Layout::top_down(egui::Align::Min)),
            );
            child.set_clip_rect(preview.intersect(ui.clip_rect()));
            Picture::new(tl!(spec.name).to_string(), key, &maker).revision(revision).extent(PictureSize::DevicePixels).show(&mut child);
            ui.painter().text(
                egui::pos2(rect.left() + 10.0, preview.bottom() + 15.0),
                egui::Align2::LEFT_CENTER,
                tl!(spec.name),
                egui::FontId::proportional(12.0),
                k.text,
            );
            if response.drag_started() {
                st.block_drag = Some(super::BlockDrag { index: i });
            }
            if response.dragged() || held {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            }
            if response.clicked() {
                insert = Some((i, None));
                st.block_drag = None;
            }
            if response.drag_stopped() && held {
                insert = Some((i, ui.ctx().pointer_latest_pos()));
                st.block_drag = None;
            }
            ui.add_space(6.0);
        }
    }
    if let Some(drag) = st.block_drag
        && let Some(pos) = ui.ctx().pointer_latest_pos()
    {
        // The line where the block will land, drawn over the page, and the block's name by the pointer.
        if let Some(spot) = drop_spot(app, pos) {
            let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("sedge.block.dropline")));
            let stroke = egui::Stroke::new(2.5, k.accent);
            painter.line_segment([egui::pos2(spot.x.0, spot.y), egui::pos2(spot.x.1, spot.y)], stroke);
            painter.circle_filled(egui::pos2(spot.x.0, spot.y), 4.0, k.accent);
            painter.circle_filled(egui::pos2(spot.x.1, spot.y), 4.0, k.accent);
        }
        let name = tl!(specs[drag.index].name);
        egui::Area::new(egui::Id::unique(("sedge.block.ghost", app.windows.window_key())))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .current_pos(pos + egui::vec2(14.0, 10.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.label(egui::RichText::new(name).size(12.0));
                });
            });
        ui.ctx().request_repaint();
    }
    super::set_state(ui.ctx(), app, st);
    if let Some((i, at)) = insert {
        match at {
            None => place_block(app, &specs[i], None),
            // A drop off every page adds nothing.
            Some(p) => {
                if let Some(spot) = drop_spot(app, p) {
                    place_block(app, &specs[i], Some((spot.pos, spot.page)));
                }
            }
        }
    }
}

/// A Styles row's picture: the style's name set in the style itself, on the page's own white paper, so every
/// style reads as it will in the document whatever the interface theme.
fn style_name_image(doc: &quill_doc::Document, id: &str, name: &str, w: f32, h: f32, ppp: f32) -> egui::ColorImage {
    use quill_doc::{CharProps, Paragraph};
    let mut p = Paragraph::with_text(name, CharProps::default()).styled(id);
    p.props.space_before = Some(0.0);
    p.props.space_after = Some(0.0);
    p.props.align = Some(quill_doc::Align::Left);
    p.props.indent_left = Some(0.0);
    p.props.indent_left_chars = Some(0.0);
    p.props.indent_first = Some(0.0);
    p.props.borders = None;
    p.props.shading = None;
    crate::previews::style_snippet(doc, p, w, h, ppp, 6.0, false).unwrap_or_else(|| egui::ColorImage::filled([1, 1], egui::Color32::WHITE))
}

fn styles(app: &mut WordApp, ui: &mut Ui) {
    use craft::ui::display::{Picture, PictureSize};
    use craft::ui::runtime::env::Env;

    hint(ui, tl!("Applies to the paragraph with the cursor."));
    let mode = Env::of(ui).view().mode();
    let ppp = ui.ctx().pixels_per_point();
    let revision = crate::previews::style_revision(app, mode);
    let current = quill_engine::cmd::para::selection_para(&app.session).style;
    let entries: Vec<(String, String)> = app
        .session
        .doc
        .styles
        .gallery()
        .iter()
        .filter(|s| matches!(serde_json::to_value(s.kind).ok().as_ref().and_then(Value::as_str), Some("paragraph")))
        .map(|s| (s.id.clone(), crate::i18n::style_name(s)))
        .collect();
    let k = super::kit::ink(ui);
    let mut picked = None;
    {
        let doc = &app.session.doc;
        for (id, name) in &entries {
            // The card is as tall as the style's own line, so a big style reads big.
            let size = doc.styles.resolve_char(Some(id), &quill_doc::CharProps::default()).size;
            // A style with borders (Intense Quote's rules) needs room for them and their padding too.
            let ruled = doc.styles.resolve_para(&quill_doc::ParaProps { style: Some(id.clone()), ..Default::default() }).borders.is_some();
            let h = (size * 1.3 + 14.0).clamp(28.0, 68.0) + if ruled { 26.0 } else { 0.0 };
            let w = ui.available_width();
            let (rect, response) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
            let response = response.on_hover_text(name.as_str());
            let paper = rect.shrink(1.0);
            // The page's paper: white on every theme, as the document itself is.
            ui.painter().rect_filled(paper, k.radius, egui::Color32::WHITE);
            let key = crate::previews::picture_key(&("sedge.style.paper", id, w.to_bits(), ppp.to_bits()));
            let maker = || style_name_image(doc, id, name, w - 4.0, h - 4.0, ppp);
            let mut child = ui.new_child(
                egui::UiBuilder::new().id_salt(("sedge.style", id)).max_rect(paper.shrink(1.0)).layout(egui::Layout::top_down(egui::Align::Min)),
            );
            child.set_clip_rect(paper.intersect(ui.clip_rect()));
            Picture::new(name.clone(), key, &maker).revision(revision).extent(PictureSize::DevicePixels).show(&mut child);
            let stroke = if *id == current {
                egui::Stroke::new(2.0, k.accent)
            } else if response.hovered() {
                egui::Stroke::new(1.5, k.muted)
            } else {
                egui::Stroke::new(1.0, k.border)
            };
            ui.painter().rect_stroke(paper, k.radius, stroke, egui::StrokeKind::Outside);
            if response.clicked() {
                picked = Some(id.clone());
            }
            ui.add_space(6.0);
        }
    }
    if let Some(id) = picked {
        run_steps(app, &[("para.style", json!({"style": id}))]);
    }
    ui.add_space(2.0);
    super::kit::row(ui, "stylesPane", tl!("All styles…"), CommandRef::new("styles.pane"));
}

/// The Insert tiles that can be dragged to a spot on the page: they go in at the drop, as a click puts them at the
/// cursor. Header, footer, page number, cover page and comment have a place of their own, so they only click.
fn draggable(cmd: &str) -> bool {
    matches!(
        cmd,
        "insert.table"
            | "insert.picture"
            | "insert.icon"
            | "insert.chart"
            | "insert.textBox"
            | "insert.equation"
            | "insert.symbol"
            | "insert.dateTime"
            | "insert.pageBreak"
            | "references.toc"
            | "references.footnote"
            | "insert.smartArt"
            | "insert.link"
    )
}

/// Where a drop at `p` puts the caret: the text position under the pointer on a page, if any.
fn drop_caret(app: &mut WordApp, p: egui::Pos2) -> Option<quill_doc::Pos> {
    let (page, rect, scale) = app.canvas.shown.pages.iter().find(|pp| pp.rect.contains(p)).map(|pp| (pp.page, pp.rect, pp.scale))?;
    let at = ((f64::from(p.x - rect.min.x)) / scale, (f64::from(p.y - rect.min.y)) / scale);
    let story = app.session.sel.focus.story;
    app.session.layout().hit(page, at.0 as f32, at.1 as f32, story)
}

fn insert(app: &mut WordApp, ui: &mut Ui) {
    hint(ui, tl!("Click to add where the cursor is, or drag a tile onto the page."));
    let groups: [(&str, &[(&'static str, &str, &str, Value)]); 4] = [
        (
            tl!("Media"),
            &[
                ("table", tl!("Table"), "insert.table", json!({"rows": 3, "cols": 3})),
                ("picture", tl!("Picture"), "insert.picture", json!({})),
                ("icons", tl!("Icon"), "insert.icon", json!({})),
                ("shapes", tl!("Shape"), "", json!({})),
                ("chart", tl!("Chart"), "insert.chart", json!({})),
                ("textBox", tl!("Text box"), "insert.textBox", json!({})),
                ("smartArt", tl!("Diagram"), "insert.smartArt", json!({})),
                ("canvas", tl!("Canvas"), "insert.canvas", json!({})),
                ("dropCap", tl!("Drop cap"), "ui.dialog", json!({"name": "dropCap"})),
            ],
        ),
        (
            tl!("Text"),
            &[
                ("equation", tl!("Equation"), "insert.equation", json!({})),
                ("symbol", tl!("Symbol"), "insert.symbol", json!({})),
                ("link", tl!("Link"), "insert.link", json!({})),
                ("dateTime", tl!("Date"), "insert.dateTime", json!({})),
                ("newComment", tl!("Comment"), "review.newComment", json!({})),
                ("footnote", tl!("Footnote"), "references.footnote", json!({})),
                ("bookmark", tl!("Bookmark"), "insert.bookmark", json!({})),
                ("crossRef", tl!("Cross-reference"), "insert.crossReference", json!({})),
                ("quickParts", tl!("Field"), "insert.field", json!({})),
            ],
        ),
        (
            tl!("Page"),
            &[
                ("pageBreak", tl!("Page break"), "insert.pageBreak", json!({})),
                ("blankPage", tl!("Blank page"), "insert.blankPage", json!({})),
                ("header", tl!("Header"), "insert.editHeader", json!({})),
                ("footer", tl!("Footer"), "insert.editFooter", json!({})),
                ("pageNumber", tl!("Page number"), "insert.pageNumber", json!({})),
                ("coverPage", tl!("Cover page"), "insert.coverPage", json!({})),
                ("toc", tl!("Contents"), "references.toc", json!({})),
            ],
        ),
        (
            tl!("Tables"),
            &[
                ("table", tl!("Calendar"), "table.quick", json!({"kind": "calendar"})),
                ("table", tl!("Matrix"), "table.quick", json!({"kind": "matrix"})),
                ("toText", tl!("Text to table"), "table.fromText", json!({})),
            ],
        ),
    ];
    let mut st = super::state(ui.ctx(), app);
    let k = super::kit::ink(ui);
    let mut drop: Option<((usize, usize), egui::Pos2)> = None;
    let mut shape_tile: Option<()> = None;
    let shapes_key = egui::Id::unique(("sedge.insert.shapes", app.windows.window_key()));
    for (g, (title, items)) in groups.iter().enumerate() {
        super::kit::caption(ui, title);
        let tiles: Vec<(&'static str, &str, &str)> = items.iter().map(|(i, l, _, _)| (*i, *l, "")).collect();
        let held = st.insert_drag.filter(|d| d.0 == g).map(|d| d.1);
        let (picked, rects) = super::kit::tiles_at(ui, 3, &tiles, |i| held == Some(i));
        if let Some(i) = picked {
            let (_, _, cmd, params) = &items[i];
            if cmd.is_empty() {
                shape_tile = Some(());
            } else {
                run_steps(app, &[(cmd, params.clone())]);
            }
        }
        // A tile that can go anywhere: a quick click adds it at the cursor, as every tile does; held and dragged, it
        // goes where it is dropped. The layer over the tile takes both, so the click still counts.
        for (at, rect) in rects.iter().enumerate() {
            let (_, _, cmd, params) = &items[at];
            if !draggable(cmd) {
                continue;
            }
            let response = ui.interact(*rect, egui::Id::unique(("sedge.insert.drag", g, at)), egui::Sense::click_and_drag());
            if response.clicked() && picked.is_none() {
                run_steps(app, &[(cmd, params.clone())]);
            }
            if response.hovered() && !response.dragged() {
                // The tile under the layer can't see the pointer: the layer marks it instead.
                ui.painter().rect_stroke(*rect, k.radius, egui::Stroke::new(1.5, k.muted), egui::StrokeKind::Inside);
            }
            if response.drag_started() {
                st.insert_drag = Some((g, at));
            }
            if response.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            }
            if response.drag_stopped() && st.insert_drag == Some((g, at)) {
                if let Some(p) = ui.ctx().pointer_latest_pos() {
                    drop = Some(((g, at), p));
                }
                st.insert_drag = None;
            }
        }
        // Header and Footer: an Options button over the tile while the pointer is on it, with ready-made looks.
        for (at, (icon, ..)) in items.iter().enumerate() {
            let header = match *icon {
                "header" => true,
                "footer" => false,
                _ => continue,
            };
            if let Some(rect) = rects.get(at) {
                hf_options(ui, *rect, header);
            }
        }
        // Shape opens the shapes to pick from, under the Media tiles; a second press closes them.
        if g == 0 {
            let mut open = ui.data(|d| d.get_temp::<bool>(shapes_key)).unwrap_or(false);
            if shape_tile.take().is_some() {
                open = !open;
            }
            if open {
                super::kit::caption(ui, tl!("Shapes"));
                let tiles: Vec<(&'static str, &str, &str)> = super::tools::SHAPES.iter().map(|(l, _, i)| (*i, "", tl!(l))).collect();
                if let Some(i) = super::tools::small_tiles(ui, 6, &tiles) {
                    run_steps(app, &[("insert.shape", json!({ "kind": super::tools::SHAPES[i].1 }))]);
                    open = false;
                }
            }
            ui.data_mut(|d| d.insert_temp(shapes_key, open));
        }
    }
    // Special characters, without the Symbol window.
    super::kit::caption(ui, tl!("Characters"));
    let chars: [(&str, &str); 8] = [
        ("Em dash —", "text.emDash"),
        ("Ellipsis …", "text.ellipsis"),
        ("Copyright ©", "text.copyright"),
        ("Registered ®", "text.registered"),
        ("Trademark ™", "text.trademark"),
        ("Nonbreaking space", "text.nbsp"),
        ("Nonbreaking hyphen", "text.nbHyphen"),
        ("Optional hyphen", "text.optionalHyphen"),
    ];
    let opener = super::kit::row_plain(ui, "symbol", tl!("Special characters"));
    {
        use craft::ui::contract::{Props as _, ShowContainer as _, Trigger};
        use craft::ui::menu::MenuItem;
        craft::ui::menu::Menu::new(tl!("Special characters").to_string()).opened_by(&opener, Trigger::Click).show(ui, |ui, _| {
            for (label, id) in chars {
                MenuItem::command(CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
            }
            MenuItem::command(CommandRef::with_params("ui.dialog", json!({"name": "specialCharacters"})))
                .label(tl!("More special characters…").to_string())
                .show(ui);
        });
    }
    let opener = super::kit::row_plain(ui, "quickParts", tl!("Document details"));
    {
        use craft::ui::contract::{Props as _, ShowContainer as _, Trigger};
        use craft::ui::menu::MenuItem;
        craft::ui::menu::Menu::new(tl!("Document details").to_string()).opened_by(&opener, Trigger::Click).show(ui, |ui, _| {
            for name in ["Title", "Author", "Subject", "Keywords", "Category", "Comments"] {
                MenuItem::command(CommandRef::with_params("insert.docProperty", json!({ "name": name }))).label(tl!(name).to_string()).show(ui);
            }
            MenuItem::command(CommandRef::new("insert.dateField")).label(tl!("Today's date (updates)").to_string()).show(ui);
            MenuItem::command(CommandRef::new("insert.pageField")).label(tl!("Page number (updates)").to_string()).show(ui);
        });
    }
    // The dragged tile's name by the pointer, and a caret mark where it will go.
    if let Some((g, at)) = st.insert_drag
        && let Some(pos) = ui.ctx().pointer_latest_pos()
    {
        let name = groups.get(g).and_then(|(_, items)| items.get(at)).map_or("", |(_, l, _, _)| *l);
        egui::Area::new(egui::Id::unique(("sedge.insert.ghost", app.windows.window_key())))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .current_pos(pos + egui::vec2(14.0, 10.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.label(egui::RichText::new(name).size(12.0));
                });
            });
        if let Some(spot) = drop_spot(app, pos) {
            let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("sedge.insert.dropline")));
            painter.line_segment([egui::pos2(spot.x.0, spot.y), egui::pos2(spot.x.1, spot.y)], egui::Stroke::new(2.0, k.accent.gamma_multiply(0.6)));
        }
        ui.ctx().request_repaint();
    }
    super::set_state(ui.ctx(), app, st);
    if let Some(((g, at), p)) = drop
        && let Some((_, _, cmd, params)) = groups.get(g).and_then(|(_, items)| items.get(at))
        && let Some(pos) = drop_caret(app, p)
    {
        // Off every page nothing is added.
        if app.run("caret.set", json!({ "pos": pos })).is_ok() {
            run_steps(app, &[(cmd, params.clone())]);
        }
    }
}

/// The ready-made looks of a header (`true`) or footer: the `preset` and its name.
fn hf_looks(header: bool) -> &'static [(&'static str, &'static str)] {
    if header {
        &[
            ("blank", "Blank"),
            ("blankThree", "Three parts"),
            ("title", "Title, centered"),
            ("titleRule", "Title over a line"),
            ("titleDate", "Title and date"),
            ("band", "Title in a band"),
        ]
    } else {
        &[
            ("blank", "Blank"),
            ("blankThree", "Three parts"),
            ("pageNumber", "Page number"),
            ("pageOfTotal", "Page 1 of 3"),
            ("rulePage", "Line and page number"),
            ("authorPage", "Author and page number"),
        ]
    }
}

/// The Options button that shows over the Header or Footer tile at `tile` while the pointer is on it (or its menu is
/// open), and its menu of ready-made looks.
fn hf_options(ui: &mut Ui, tile: egui::Rect, header: bool) {
    use craft::ui::contract::{Props as _, ShowContainer as _, Trigger};
    use craft::ui::menu::{Menu, MenuItem};
    let k = super::kit::ink(ui);
    let open_key = egui::Id::unique(("sedge.hfOptions", header));
    let was_open = ui.data(|d| d.get_temp::<bool>(open_key)).unwrap_or(false);
    let pill = egui::Rect::from_center_size(egui::pos2(tile.center().x, tile.top() + 2.0), egui::vec2(tile.width() - 10.0, 18.0));
    let near = ui.rect_contains_pointer(tile.union(pill));
    if !near && !was_open {
        return;
    }
    let id = ui.scope_id().with(("sedge.hfOptions.pill", header));
    let response = ui.interact(pill, id, egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique(("sedge.hfOptions.layer", header))));
    painter.rect_filled(pill, 9.0, if response.hovered() { k.accent } else { k.accent.gamma_multiply(0.9) });
    let word = painter.layout_no_wrap(tl!("Options").to_string(), egui::FontId::proportional(11.0), egui::Color32::WHITE);
    let start = egui::pos2(pill.center().x - (word.size().x + 10.0) / 2.0, pill.center().y - word.size().y / 2.0);
    let arrow_x = start.x + word.size().x + 6.0;
    painter.galley(start, word, egui::Color32::WHITE);
    // The menu arrow, drawn: the interface font has no triangle.
    let (ax, ay) = (arrow_x, pill.center().y);
    painter.add(egui::Shape::convex_polygon(
        vec![egui::pos2(ax - 3.5, ay - 1.5), egui::pos2(ax + 3.5, ay - 1.5), egui::pos2(ax, ay + 2.5)],
        egui::Color32::WHITE,
        egui::Stroke::NONE,
    ));
    let what = if header { tl!("Header looks") } else { tl!("Footer looks") };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, what));
    let mut open = false;
    Menu::new(what.to_string()).opened_by(&response, Trigger::Click).show(ui, |ui, _| {
        open = true;
        let cmd = if header { "insert.header" } else { "insert.footer" };
        for (preset, label) in hf_looks(header) {
            MenuItem::command(craft::keymap::CommandRef::with_params(cmd, json!({"preset": preset}))).label(tl!(label).to_string()).show(ui);
        }
    });
    ui.data_mut(|d| d.insert_temp(open_key, open));
}

/// A Design card: the look's name, its two fonts and its accent colours as a swatch row; true when pressed.
fn design_card(ui: &mut Ui, name: &str, heading: &str, body: &str, accents: [quill_doc::Rgb; 6], active: bool) -> bool {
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
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 74.0), egui::Sense::click());
    ui.painter().rect_filled(rect, radius, if response.hovered() { hover } else { fill });
    let stroke = if active { egui::Stroke::new(1.5, accent) } else { egui::Stroke::new(1.0, border) };
    ui.painter().rect_stroke(rect, radius, stroke, egui::StrokeKind::Inside);
    let inner = rect.shrink2(egui::vec2(10.0, 8.0));
    // The name and the fonts each keep to one line inside the card; the swatches sit on their own row under them.
    let line = |s: String, size: f32, color: egui::Color32| {
        let mut job = egui::text::LayoutJob::simple_singleline(s, egui::FontId::proportional(size), color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(inner.width());
        ui.painter().layout_job(job)
    };
    ui.painter().galley(inner.left_top(), line(name.to_string(), 13.0, text), text);
    let fonts = if heading == body { heading.to_string() } else { format!("{heading} · {body}") };
    ui.painter().galley(inner.left_top() + egui::vec2(0.0, 19.0), line(fonts, 10.5, muted), muted);
    for (i, c) in accents.iter().enumerate() {
        let c = egui::Color32::from_rgb(c.0, c.1, c.2);
        let center = egui::pos2(inner.left() + 7.0 + i as f32 * 18.0, inner.bottom() - 6.0);
        ui.painter().circle(center, 6.0, c, egui::Stroke::new(1.0, border));
    }
    response.clicked()
}

/// The Design panel: the document's looks (heading and body fonts, accent colours), plus a make-your-own row.
fn design(app: &mut WordApp, ui: &mut Ui) {
    hint(ui, tl!("Sets the document's heading and body fonts and its accent colors."));
    let current = app.session.doc.settings.theme_name.to_lowercase();
    let mut picked = None;
    for t in quill_engine::cmd::design::THEMES {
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
    let w = ui.available_width();
    if let Some(f) = super::capped(ui, w, |ui| narrow_font_box(ui, app, tl!("Heading font"), &mut heading)) {
        run_steps(app, &[("design.themeFonts", json!({"heading": f, "body": body}))]);
    }
    ui.add_space(4.0);
    ui.label(tl!("Body"));
    let w = ui.available_width();
    if let Some(f) = super::capped(ui, w, |ui| narrow_font_box(ui, app, tl!("Body font"), &mut body)) {
        run_steps(app, &[("design.themeFonts", json!({"heading": heading, "body": f}))]);
    }
    ui.add_space(6.0);
    ui.label(tl!("Accent color"));
    super::hint(ui, tl!("Colors the headings, quotes and accents."));
    ui.add_space(4.0);
    accent_swatches(app, ui);
    super::tools::design_more(app, ui);
}

/// The accent colours Your own offers: clearly different hues, each dark enough for headings on white paper.
pub(crate) const ACCENTS: [(&str, &str); 12] = [
    ("1D665D", "Teal"),
    ("156082", "Blue"),
    ("1F3A68", "Navy"),
    ("5B3A8C", "Purple"),
    ("9C2A6E", "Magenta"),
    ("B03A2E", "Red"),
    ("C0591C", "Orange"),
    ("9A6B00", "Amber"),
    ("2E7D32", "Green"),
    ("5F6B1F", "Olive"),
    ("6D4C3D", "Brown"),
    ("333B40", "Charcoal"),
];

/// The accent swatches, the current one ringed, then More colours… for any colour.
fn accent_swatches(app: &mut WordApp, ui: &mut Ui) {
    let k = super::kit::ink(ui);
    // The current accent: the Heading 1 colour.
    let current = app.session.doc.styles.styles.iter().find(|s| s.id == "Heading1").and_then(|s| match s.chr.color {
        Some(quill_doc::TextColor::Rgb(c)) => Some(c),
        _ => None,
    });
    let (cols, gap, side) = (6, 8.0, 28.0);
    let mut picked = None;
    for row in ACCENTS.chunks(cols) {
        let (line, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), side), egui::Sense::hover());
        for (i, (hex, name)) in row.iter().enumerate() {
            let Some(c) = crate::colors::parse(hex) else { continue };
            let rect = egui::Rect::from_min_size(line.min + egui::vec2(i as f32 * (side + gap), 0.0), egui::vec2(side, side));
            let response = ui.allocate_rect(rect, egui::Sense::click()).on_hover_text(tl!(name));
            let on = current == Some(c);
            let p = ui.painter();
            p.circle_filled(rect.center(), side / 2.0 - 3.0, egui::Color32::from_rgb(c.0, c.1, c.2));
            if on {
                p.circle_stroke(rect.center(), side / 2.0 - 0.5, egui::Stroke::new(2.0, k.text));
            } else if response.hovered() {
                p.circle_stroke(rect.center(), side / 2.0 - 0.5, egui::Stroke::new(1.0, k.muted));
            }
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, tl!(name)));
            if response.clicked() {
                picked = Some(*hex);
            }
        }
        ui.add_space(gap);
    }
    if let Some(hex) = picked {
        run_steps(app, &[("design.themeColors", json!({"accent": hex}))]);
    }
    if super::kit::row_plain(ui, "colors", tl!("More colors…")).clicked() {
        let target = crate::colors::Target::at("design.themeColors", json!({"accent": null}), "/accent");
        crate::colors::open_for(app, &target, current, craft::color_ui::ui::ColorPickerTab::Custom);
    }
}

/// A font box that keeps to the width it is given: at the small control size, as in the format bar, where the field's
/// sample of a long font name fits the panel (at the standard size the box asks for more than the panel has).
/// Returns the family picked, if one was.
pub(crate) fn narrow_font_box(ui: &mut Ui, app: &mut WordApp, label: &str, family: &mut String) -> Option<String> {
    // Quill's font menu: names in their own faces, every row lined up.
    let w = ui.available_width();
    crate::widgets::font_menu(ui, app, label, family, w)
}
