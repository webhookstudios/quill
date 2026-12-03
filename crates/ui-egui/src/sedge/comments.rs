//! The Comments list in the Format column: one card per comment, in the column beside the page instead of a pane
//! that narrows the page. A press on a card takes the caret to the comment's text, marks the card, and draws a faint
//! line from the card to that text so it is plain which words the comment is about.

use craft::ui::buttons::IconButton;
use craft::ui::contract::{Props as _, Show as _};
use egui::{Color32, Pos2, Rect, Sense, Stroke, Ui};
use serde_json::{Value, json};

use crate::WordApp;

/// Draws the cards. Returns the marked comment's card and the place of its text on screen, when both show.
pub(crate) fn list(app: &mut WordApp, ui: &mut Ui) -> Option<(Rect, Rect)> {
    let ctx = ui.ctx().clone();
    let k = super::kit::ink(ui);
    let mut st = super::state(&ctx, app);
    super::kit::row(ui, "newComment", tl!("New comment"), craft::keymap::CommandRef::with_params("review.newComment", json!({"text": ""})));
    ui.add_space(6.0);
    let list = app.session.run("review.comments", &json!({})).unwrap_or_default();
    let items = list.as_array().cloned().unwrap_or_default();
    if items.is_empty() {
        super::hint(ui, tl!("No comments yet. Select some text and add one."));
    }
    let document = app.session.document_id();
    let mut marked = None;
    for c in items {
        let Some(id) = c.get("id").and_then(Value::as_u64).and_then(|id| u32::try_from(id).ok()) else { continue };
        let author = c.get("author").and_then(Value::as_str).unwrap_or("").to_owned();
        let resolved = c.get("resolved").and_then(Value::as_bool).unwrap_or(false);
        let reply = c.get("parent").is_some_and(|p| !p.is_null());
        let on = st.comment == Some(id);
        let when = app.session.doc.comments.get(&id).map(crate::local_time::comment_time).unwrap_or_default();
        let open_key = egui::Id::unique(("sedge.comment.reply", document, id));
        let mut replying = ui.data(|d| d.get_temp::<bool>(open_key)).unwrap_or(false);
        ui.horizontal(|ui| {
            // A reply sits indented under the comment it answers.
            if reply {
                ui.add_space(14.0);
            }
            let frame = egui::Frame::new()
                .fill(if on { k.soft } else { k.fill })
                .stroke(Stroke::new(if on { 1.5 } else { 1.0 }, if on { k.accent } else { k.border }))
                .corner_radius(k.radius)
                .inner_margin(egui::Margin::symmetric(10, 8));
            // The card's inside: the row's width less its margins and border, so the card ends at the column's edge.
            let room = ui.available_width().min(ui.clip_rect().right() - super::EDGE_ROOM - ui.cursor().min.x);
            let inner = (room - 2.0 * 10.0 - 2.0 * 1.5 - 2.0).max(60.0);
            let shown = frame.show(ui, |ui| {
                ui.set_width(inner);
                ui.set_max_width(inner);
                // The frame takes the row's layout: its contents stack.
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(author.as_str()).size(12.5).strong().color(k.text));
                        if resolved {
                            ui.label(egui::RichText::new(tl!("Resolved")).size(11.0).color(k.muted));
                        }
                    });
                    ui.label(egui::RichText::new(when.as_str()).size(11.0).color(k.muted));
                    ui.add_space(4.0);
                    let text = c.get("text").and_then(Value::as_str).unwrap_or("").to_owned();
                    let edit_key = egui::Id::unique(("sedge.comment.edit", document, id));
                    let more_key = egui::Id::unique(("sedge.comment.more", document, id));
                    let mut editing = ui.data(|d| d.get_temp::<bool>(edit_key)).unwrap_or(false);
                    if editing || text.is_empty() {
                        // The field is a craft text field, which takes the slot's width unless boxed.
                        let w = ui.available_width();
                        super::capped(ui, w, |ui| crate::panes::comment_field(app, ui, document, id, false));
                    } else {
                        // The comment reads as wrapped text: four lines, then "…" that shows the rest.
                        let mut more = ui.data(|d| d.get_temp::<bool>(more_key)).unwrap_or(false);
                        let mut job = egui::text::LayoutJob::simple(text.clone(), egui::FontId::proportional(12.5), k.text, ui.available_width());
                        if !more {
                            job.wrap.max_rows = 4;
                            job.wrap.overflow_character = Some('…');
                        }
                        let galley = ui.painter().layout_job(job);
                        let cut = galley.elided;
                        ui.add(egui::Label::new(galley).selectable(false));
                        if cut || more {
                            let word = if more { tl!("Show less") } else { tl!("… Show all") };
                            let link = ui.add(egui::Label::new(egui::RichText::new(word).size(11.5).color(k.accent)).sense(Sense::click()));
                            if link.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                more = !more;
                                ui.data_mut(|d| d.insert_temp(more_key, more));
                            }
                        }
                    }
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        if !text.is_empty() {
                            let tip = if editing { tl!("Done editing") } else { tl!("Edit") };
                            if IconButton::new(craft::behavior::IconId::new("pencil"))
                                .label(tip.to_string())
                                .tooltip(tip.to_string())
                                .show(ui)
                                .response
                                .clicked()
                            {
                                editing = !editing;
                                ui.data_mut(|d| d.insert_temp(edit_key, editing));
                            }
                        }
                        let tip = tl!("Reply");
                        if IconButton::new(craft::behavior::IconId::new("comment"))
                            .label(tip.to_string())
                            .tooltip(tip.to_string())
                            .show(ui)
                            .response
                            .clicked()
                        {
                            replying = true;
                            ui.data_mut(|d| d.insert_temp(open_key, true));
                            craft::ui::runtime::focus::request(
                                &ctx,
                                craft::ui::runtime::focus::FocusTarget::Id(crate::panes::reply_id(document, id)),
                            );
                        }
                        let tip = if resolved { tl!("Reopen") } else { tl!("Resolve") };
                        if IconButton::new(craft::behavior::IconId::new("resolve"))
                            .label(tip.to_string())
                            .tooltip(tip.to_string())
                            .show(ui)
                            .response
                            .clicked()
                        {
                            let _ = app.run("review.resolveComment", json!({"id": id}));
                        }
                        let tip = tl!("Delete");
                        if IconButton::new(craft::behavior::IconId::new("deleteComment"))
                            .label(tip.to_string())
                            .tooltip(tip.to_string())
                            .show(ui)
                            .response
                            .clicked()
                        {
                            let _ = app.run("review.deleteComment", json!({"id": id}));
                            if st.comment == Some(id) {
                                st.comment = None;
                            }
                        }
                    });
                    let w = ui.available_width();
                    if replying && super::capped(ui, w, |ui| crate::panes::reply_field(app, ui, document, id, false)) {
                        ui.data_mut(|d| d.remove::<bool>(open_key));
                    }
                });
            });
            let rect = shown.response.rect;
            // A press anywhere on the card picks it (its buttons and its text field still take their own press).
            let pressed = ui.input(|i| i.pointer.primary_clicked() && i.pointer.interact_pos().is_some_and(|p| rect.contains(p)));
            let hovered = ui.rect_contains_pointer(rect);
            if hovered && !on {
                ui.painter().rect_stroke(rect, k.radius, Stroke::new(1.0, k.muted), egui::StrokeKind::Inside);
            }
            if pressed {
                st.comment = Some(id);
                if let Some(a) = c.get("anchor").filter(|a| !a.is_null()) {
                    let _ = app.run("caret.set", json!({"pos": a}));
                }
            }
            if st.comment == Some(id)
                && let Some(text) =
                    c.get("anchor").and_then(|a| serde_json::from_value::<quill_doc::Pos>(a.clone()).ok()).and_then(|pos| text_rect(app, &pos))
            {
                marked = Some((rect, text));
            }
            ui.interact(rect, egui::Id::unique(("sedge.comment.card", document, id)), Sense::hover()).widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::Button, true, on, format!("{author}: {}", c.get("text").and_then(Value::as_str).unwrap_or("")))
            });
        });
        ui.add_space(8.0);
    }
    super::set_state(&ctx, app, st);
    marked
}

/// Where the text at `pos` shows on screen: its line's height at the caret there. `None` while its page is not shown.
fn text_rect(app: &mut WordApp, pos: &quill_doc::Pos) -> Option<Rect> {
    let caret = app.session.layout().caret_on(pos, app.session.page_hint)?;
    let placed = app.canvas.shown.pages.iter().find(|pp| pp.page == caret.page)?;
    let scale = placed.scale;
    let x = placed.rect.min.x + (f64::from(caret.x) * scale) as f32;
    let top = placed.rect.min.y + (f64::from(caret.top) * scale) as f32;
    let h = (f64::from(caret.height) * scale) as f32;
    let r = Rect::from_min_size(Pos2::new(x, top), egui::vec2(2.0, h.max(4.0)));
    app.canvas.shown.rect.intersects(r).then_some(r)
}

/// Paints the line from the marked card to its text, half see-through, over everything but popups: from the card's
/// edge facing the page, along the gap, to a dot at the start of the commented words.
pub(crate) fn paint_line(ui: &Ui, card: Rect, text: Rect, accent: Color32) {
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("sedge.comment.line")));
    let faint = accent.gamma_multiply(0.55);
    // From the card's edge facing the page: its left edge when comments are on the right, its right edge when left.
    let page_right = text.center().x > card.center().x;
    let (edge, step) = if page_right { (card.right(), 10.0) } else { (card.left(), -10.0) };
    let start = Pos2::new(edge, card.top() + 16.0);
    // The line runs just under the commented line of text, so it never strikes through the words.
    let end = text.left_bottom() + egui::vec2(0.0, 2.0);
    let elbow = Pos2::new(start.x + step, start.y);
    let level = Pos2::new(start.x + step, end.y);
    let stroke = Stroke::new(2.0, faint);
    painter.line_segment([start, elbow], stroke);
    painter.line_segment([elbow, level], stroke);
    painter.line_segment([level, end], stroke);
    painter.circle_filled(end, 3.5, faint);
    painter.rect_filled(text.expand2(egui::vec2(1.0, 1.0)), 1.0, accent.gamma_multiply(0.25));
}
