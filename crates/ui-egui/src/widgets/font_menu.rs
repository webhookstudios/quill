//! Quill's font menu: a field with the font's name, and a list that opens under it with a search box, the recent
//! fonts and every font, each name drawn in its own face. Every row lines up the same: a check column, then the name.
//! There are no sample boxes and no style arrows (bold, italic and the rest are on the format bar). The list comes from
//! the font picker's own filtering (`family_rows`), so search and recents behave as in the picker it stands in for.

use craft::font_manager::Catalog;
use craft::font_manager::picker::{FontFilters, family_rows};
use craft::ui::contract::{Bind, Props as _, Scroll, Show as _, ShowContainer as _, Sizing};
use craft::ui::layout_components::Stack;
use craft::ui::primitives::TextureCache;
use egui::{Rect, RichText, Sense, Stroke, Ui, pos2, vec2};

use crate::WordApp;

const ROW_H: f32 = 28.0;
const LIST_H: f32 = 540.0;

/// The open menu's state: which field it belongs to and what is typed in its search box.
#[derive(Clone, Debug, Default)]
struct Open {
    field: Option<egui::Id>,
    query: String,
    anchor: Option<Rect>,
    width: f32,
}

fn open_id() -> egui::Id {
    egui::Id::unique("quill.fontMenu.open")
}

/// The name of `family` drawn in its own face, as wide as `w` and as tall as a row.
fn name_picture(ui: &Ui, family: &str, shown: &str, w: f32) -> Option<egui::TextureId> {
    use quill_doc::{Block, CharProps, Paragraph};
    let ctx = ui.ctx();
    let ppp = ctx.pixels_per_point();
    let key = ("quill.fontMenu.name", family.to_string(), (w * ppp) as i32, (ppp * 100.0) as i32);
    let (family, shown) = (family.to_string(), shown.to_string());
    Some(TextureCache::texture(ctx, key, move || {
        let chr = CharProps { font: Some(family.clone()), size: Some(12.5), ..CharProps::default() };
        let mut p = Paragraph::with_text(&shown, chr);
        p.props.align = Some(quill_doc::props::Align::Left);
        p.props.space_before = Some(0.0);
        p.props.space_after = Some(0.0);
        p.props.indent_first = Some(0.0);
        // Dark text on white, turned into a white mask the menu tints with its text colour: no box behind the name,
        // in any theme, and nothing shows when the row is hovered.
        let options = crate::previews::SnippetOptions {
            width: w,
            height: ROW_H - 6.0,
            pixels_per_point: ppp,
            margin: 0.0,
            paper: Some(quill_doc::Rgb(255, 255, 255)),
            dark: false,
        };
        let mut img = crate::previews::snippet_blocks(&quill_doc::Document::new(), vec![Block::Para(p)], options)
            .unwrap_or_else(|| egui::ColorImage::filled([1, 1], egui::Color32::TRANSPARENT));
        for px in &mut img.pixels {
            let a = 255 - px.r().min(px.g()).min(px.b());
            *px = egui::Color32::from_white_alpha(a);
        }
        img
    }))
}

/// The font field `width` wide over `family`; the family picked this pass, if any. Add Font… at the end of the list
/// runs `font.add`.
pub(crate) fn font_menu(ui: &mut Ui, app: &mut WordApp, label: &str, family: &mut String, width: f32) -> Option<String> {
    let k = crate::sedge::kit::ink(ui);
    let measuring = crate::sedge::kit::measuring(ui);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 26.0), Sense::hover());
    let response = ui.interact(rect, ui.make_persistent_id(("quill-font-menu", label)), if measuring { Sense::hover() } else { Sense::click() });
    let field_id = response.id;
    let mut st = ui.ctx().data(|d| d.get_temp::<Open>(open_id())).unwrap_or_default();
    let open = st.field == Some(field_id);
    // The field: the name in the interface face, the arrow at the end.
    let stroke = if open || response.has_focus() { Stroke::new(1.5, k.accent) } else { Stroke::new(1.0, k.border) };
    ui.painter().rect_filled(rect, k.radius, k.fill);
    ui.painter().rect_stroke(rect, k.radius, stroke, egui::StrokeKind::Inside);
    let text_rect = Rect::from_min_max(rect.min + vec2(8.0, 0.0), pos2(rect.max.x - 24.0, rect.max.y));
    let galley = ui.painter().layout_no_wrap(family.clone(), egui::FontId::proportional(13.0), k.text);
    ui.painter().with_clip_rect(text_rect).galley(pos2(text_rect.min.x, rect.center().y - galley.size().y / 2.0), galley, k.text);
    let (ax, ay) = (rect.max.x - 13.0, rect.center().y);
    ui.painter().add(egui::Shape::convex_polygon(
        vec![pos2(ax - 4.0, ay - 2.0), pos2(ax + 4.0, ay - 2.0), pos2(ax, ay + 2.5)],
        k.muted,
        Stroke::NONE,
    ));
    if measuring {
        return None;
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, format!("{label}: {family}")));
    if response.clicked() {
        st = if open { Open::default() } else { Open { field: Some(field_id), query: String::new(), anchor: Some(rect), width: width.max(240.0) } };
        ui.ctx().data_mut(|d| d.insert_temp(open_id(), st.clone()));
    }
    if st.field != Some(field_id) {
        return None;
    }
    st.anchor = Some(rect);
    // The field can be laid out more than once in a pass; the list, a window of its own, is drawn once.
    let pass = ui.ctx().cumulative_pass_nr();
    let drawn = egui::Id::unique(("quill.fontMenu.pass", field_id));
    if ui.ctx().data(|d| d.get_temp::<u64>(drawn)) == Some(pass) {
        return None;
    }
    ui.ctx().data_mut(|d| d.insert_temp(drawn, pass));
    let (picked, add, close) = list(ui, app, &mut st, family);
    if let Some(f) = &picked {
        *family = f.clone();
        app.ui.font_picker.note_recent(f);
    }
    if add {
        let _ = app.run("font.add", serde_json::json!({}));
    }
    if picked.is_some() || add || close {
        st = Open::default();
    }
    ui.ctx().data_mut(|d| d.insert_temp(open_id(), st));
    picked
}

/// The open list under the field; (the family picked, Add Font… pressed, the list should close). Keeps the search text,
/// the scroll and where the list is in `st`.
fn list(ui: &mut Ui, app: &mut WordApp, st: &mut Open, current: &str) -> (Option<String>, bool, bool) {
    let k = crate::sedge::kit::ink(ui);
    let Some(anchor) = st.anchor else { return (None, false, true) };
    let mut query = st.query.clone();
    let catalog = Catalog::global();
    let lang = crate::i18n::current().code();
    let rows = family_rows(catalog, &query, Some(&app.ui.font_picker), &FontFilters::default(), current, lang);
    let mut picked = None;
    let mut add = false;
    let w = st.width;
    let area = egui::Area::new(egui::Id::unique("quill.fontMenu.list"))
        .order(egui::Order::Foreground)
        .fixed_pos(anchor.left_bottom() + vec2(0.0, 4.0))
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(k.fill)
                .stroke(Stroke::new(1.0, k.border))
                .corner_radius(k.radius)
                // No side or bottom margin: the scrolling list reaches the menu's edges, so the wheel anywhere over it
                // scrolls the list, not the page under the menu.
                .inner_margin(egui::Margin { left: 0, right: 0, top: 6, bottom: 0 })
                .shadow(ui.visuals().popup_shadow)
                .show(ui, |ui| {
                    ui.set_width(w);
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        crate::sedge::capped(ui, w - 12.0, |ui| {
                            craft::ui::text::TextField::search(tl!("Search fonts").to_string(), Bind::bound(&mut query))
                                .placeholder(tl!("Search fonts").to_string())
                                .show(ui)
                        });
                    });
                    ui.add_space(4.0);
                    // The rows in order, with a heading before the recent ones and before all fonts.
                    enum Item {
                        Heading(String),
                        Family(String, String),
                        Add,
                    }
                    let mut items = Vec::new();
                    let recent: Vec<_> = rows.iter().filter(|r| r.recent).collect();
                    if !recent.is_empty() {
                        items.push(Item::Heading(tl!("Recently used").to_string()));
                        items.extend(recent.iter().map(|r| Item::Family(r.family.clone(), r.shown.clone())));
                        items.push(Item::Heading(tl!("All fonts").to_string()));
                    }
                    items.extend(rows.iter().filter(|r| !r.recent).map(|r| Item::Family(r.family.clone(), r.shown.clone())));
                    items.push(Item::Add);
                    // The rows scroll in the toolkit's own scroll container, which takes the wheel over the list from
                    // the page under it. Only the names in view are drawn.
                    let room = LIST_H.min(ui.ctx().content_rect().height() - anchor.bottom() - 80.0).max(200.0);
                    let list_h = (items.len() as f32 * ROW_H).min(room);
                    let (list_rect, _) = ui.allocate_exact_size(vec2(w, list_h), Sense::hover());
                    let mut holder = ui.new_child(
                        egui::UiBuilder::new().id_salt("quill.fontMenu.rows").max_rect(list_rect).layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    Stack::new().sizing(Sizing::Fill).scroll(Scroll::vertical()).show(&mut holder, |ui, _| {
                        for item in &items {
                            let (row, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
                            match item {
                                Item::Heading(text) => {
                                    ui.painter().text(
                                        pos2(row.min.x + 8.0, row.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        text,
                                        egui::FontId::proportional(11.0),
                                        k.muted,
                                    );
                                }
                                Item::Family(family, shown) => {
                                    if resp.hovered() {
                                        ui.painter().rect_filled(row, k.radius, k.hover);
                                    }
                                    // The check column is there on every row, so every name starts at the same place.
                                    if family.eq_ignore_ascii_case(current) {
                                        let c = pos2(row.min.x + 12.0, row.center().y);
                                        ui.painter().line_segment([c + vec2(-4.0, 0.0), c + vec2(-1.0, 3.5)], Stroke::new(1.8, k.accent));
                                        ui.painter().line_segment([c + vec2(-1.0, 3.5), c + vec2(5.0, -4.0)], Stroke::new(1.8, k.accent));
                                    }
                                    use egui::emath::GuiRounding as _;
                                    let name_rect =
                                        Rect::from_min_size(pos2(row.min.x + 26.0, row.min.y + 3.0), vec2(row.width() - 30.0, ROW_H - 6.0))
                                            .round_to_pixels(ui.ctx().pixels_per_point());
                                    if ui.is_rect_visible(row)
                                        && let Some(tex) = name_picture(ui, family, shown, name_rect.width())
                                    {
                                        ui.painter().image(tex, name_rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), k.text);
                                    }
                                    resp.widget_info(|| {
                                        egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, family.eq_ignore_ascii_case(current), shown)
                                    });
                                    if resp.clicked() {
                                        picked = Some(family.clone());
                                    }
                                }
                                Item::Add => {
                                    if resp.hovered() {
                                        ui.painter().rect_filled(row, k.radius, k.hover);
                                    }
                                    ui.painter().text(
                                        pos2(row.min.x + 26.0, row.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        tl!("Add Font…"),
                                        egui::FontId::proportional(13.0),
                                        k.text,
                                    );
                                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Add Font…")));
                                    if resp.clicked() {
                                        add = true;
                                    }
                                }
                            }
                        }
                    });
                    if rows.is_empty() {
                        ui.label(RichText::new(tl!("No fonts match.")).size(12.0).color(k.muted));
                    }
                })
                .response
                .rect
        });
    // The whole menu as drawn (its frame and the scroll bar beside the rows), with a little room around it: a press
    // outside it closes the menu.
    let menu_rect = area.inner.union(area.response.rect).expand(8.0);
    // A press outside the field and the list, or Escape, closes it.
    let outside =
        ui.ctx().input(|i| i.pointer.any_pressed()) && ui.ctx().pointer_interact_pos().is_some_and(|p| !menu_rect.contains(p) && !anchor.contains(p));
    let escape = ui.ctx().input(|i| i.key_pressed(egui::Key::Escape));
    st.query = query;
    (picked, add, outside || escape)
}
