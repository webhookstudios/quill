//! Quill's start screen: the File › Home page body, in the suite's look (as Fireside's, Fleece's,
//! Dais's and Plot's): a greeting in the display face, a short line, quick actions as buttons, then
//! the templates with page previews and the recent documents. The side bar shows the app's mark and
//! name ([`brand`]) and holds New document. The File page's other pages (New, Open, Info, Print,
//! Export, Options…) are the upstream ones.

use craft::ui::shell::StartAction;
use egui::{Align2, Rect, Sense, Ui, pos2, vec2};
use serde_json::json;

use crate::WordApp;

/// The File › Home body: the Sedge start screen.
pub(crate) fn home(ui: &mut Ui, app: &mut WordApp) {
    let k = super::kit::ink(ui);
    ui.label(egui::RichText::new(tl!(greeting())).font(display(36.0)).color(k.text));
    ui.add_space(4.0);
    ui.label(egui::RichText::new(tl!("Write letters, reports, handbooks and anything with pages.")).size(14.5).color(k.muted));
    ui.add_space(18.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
        if pill(ui, "open", tl!("Open…")).clicked() {
            let _ = app.run("ui.openFileDialog", json!({}));
        }
        if app.user_templates_dir().is_some() && pill(ui, "folder", tl!("Your templates…")).clicked() {
            super::templates_modal::open(ui.ctx());
        }
        if app.user_templates_dir().is_some() && pill(ui, "documentTemplate", tl!("Add a template")).clicked() {
            let _ = app.run("ui.addTemplate", json!({}));
        }
        if pill(ui, "options", tl!("Preferences")).clicked() {
            app.ui.backstage_page = "options".into();
        }
        if crate::backstage::came_from_document(app) && pill(ui, "chevronLeft", tl!("Back to the document")).clicked() {
            let _ = app.run("ui.backstage", json!({"value": false}));
            app.canvas.focus_page(ui.ctx());
        }
    });
    ui.add_space(34.0);
    crate::backstage::start_body(ui, app, tl!("Start from a template"));
}

/// The display face (Young Serif) at `size`.
fn display(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name(craft::ui::fonts::DISPLAY.into()))
}

/// The semibold interface face at `size`.
fn semibold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name(craft::ui::fonts::SEMIBOLD.into()))
}

/// The theme colour `pick` chooses from the craft tokens.
fn token(ui: &Ui, pick: impl Fn(&craft::ui::style::UiTokens) -> craft::theme::Rgba) -> egui::Color32 {
    super::kit::rgb(pick(&craft::ui::runtime::env::Env::of(ui).tokens))
}

/// A quick action on the start screen: a rounded pill with the action's icon and name.
pub(crate) fn pill(ui: &mut Ui, icon: &'static str, label: &str) -> egui::Response {
    let k = super::kit::ink(ui);
    let rest = token(ui, |t| t.color.surface.chrome);
    let font = semibold(13.0);
    let text_w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), k.text).size().x;
    let rect = ui.allocate_exact_size(vec2(text_w + 54.0, 36.0), Sense::hover()).0;
    let resp = interact(ui, rect, ui.make_persistent_id(("sedge-pill", icon)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let fill = if resp.hovered() { k.hover } else { rest };
    ui.painter().rect_filled(rect, 18.0, fill);
    if resp.has_focus() {
        ui.painter().rect_stroke(rect, 18.0, egui::Stroke::new(1.5, k.accent), egui::StrokeKind::Inside);
    }
    super::kit::icon_at(ui, crate::icons::id(icon), pos2(rect.left() + 22.0, rect.center().y), 15.0);
    ui.painter().text(pos2(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, label, font, k.text);
    resp
}

/// A section heading in the display face, with an optional link at the right. Returns whether the link was clicked.
pub(crate) fn section(ui: &mut Ui, title: &str, link: Option<&str>) -> bool {
    let k = super::kit::ink(ui);
    let mut clicked = false;
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(title).font(display(19.0)).color(k.text));
        if let Some(link) = link {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let text = format!("{link}  →");
                let galley = ui.painter().layout_no_wrap(text, egui::FontId::proportional(12.5), k.accent);
                let rect = ui.allocate_exact_size(galley.size(), Sense::hover()).0;
                let resp = interact(ui, rect, ui.make_persistent_id(("sedge-section-link", link)), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, link));
                ui.painter().galley(rect.min, galley, k.accent);
                clicked = resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
            });
        }
    });
    ui.add_space(12.0);
    clicked
}

/// Gap between cards in a row.
pub(crate) const CARD_GAP: f32 = 20.0;

/// How many cards fit across `width` and how wide each is (at least `min_w`, at most `max_w`).
pub(crate) fn card_fit(width: f32, min_w: f32, max_w: f32) -> (usize, f32) {
    // A little slack: egui rounds each card to whole pixels, and a row that is exactly full wraps.
    let width = width - 4.0;
    let cols = (((width + CARD_GAP) / (min_w + CARD_GAP)).floor() as usize).max(1);
    (cols, ((width - CARD_GAP * (cols as f32 - 1.0)) / cols as f32).min(max_w).max(1.0))
}

/// A template card: a rounded card on the desk colour with the top of the template's first page (painted by
/// `page` into the rect it gets), then the name and a caption. Lit with the accent while hovered or focused.
pub(crate) fn card(ui: &mut Ui, name: &str, caption: &str, width: f32, page: impl FnOnce(&egui::Painter, Rect)) -> egui::Response {
    let k = super::kit::ink(ui);
    let desk = token(ui, |t| t.color.surface.canvas);
    let shadow_c = token(ui, |t| t.color.surface.shadow);
    let thumb_h = (width * 0.62).round();
    let rect = ui.allocate_exact_size(vec2(width, thumb_h + 50.0), Sense::hover()).0;
    let resp = interact(ui, rect, ui.make_persistent_id(("sedge-card", name)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let lit = resp.hovered() || resp.has_focus();
    let p = ui.painter();
    let thumb = Rect::from_min_size(rect.min, vec2(rect.width(), thumb_h));
    let shadow = egui::epaint::Shadow {
        offset: [0, if lit { 6 } else { 2 }],
        blur: if lit { 18 } else { 8 },
        spread: 0,
        color: if lit { shadow_c } else { shadow_c.gamma_multiply(0.6) },
    };
    p.add(shadow.as_shape(thumb, 10.0));
    p.rect_filled(thumb, 10.0, desk);
    // The page: letter-shaped, centred, its top a little below the card's and its foot cut off by the card's.
    let page_w = (thumb.width() * 0.58).round();
    let sheet = Rect::from_min_size(pos2(thumb.center().x - page_w / 2.0, thumb.top() + 14.0), vec2(page_w, page_w * 1.294));
    let clip = p.with_clip_rect(thumb.intersect(p.clip_rect()));
    clip.rect_filled(sheet.translate(vec2(0.0, 1.5)), 2.0, shadow_c.gamma_multiply(0.5));
    page(&clip, sheet);
    let ring = if lit { egui::Stroke::new(2.0, k.accent) } else { egui::Stroke::new(1.0, k.border) };
    p.rect_stroke(thumb, 10.0, ring, egui::StrokeKind::Outside);
    let galley = p.layout(name.to_string(), semibold(13.0), k.text, rect.width());
    let name_h = galley.size().y.min(18.0);
    p.galley(pos2(rect.left() + 2.0, thumb.bottom() + 10.0), galley, k.text);
    if !caption.is_empty() {
        p.text(pos2(rect.left() + 2.0, thumb.bottom() + 14.0 + name_h), Align2::LEFT_TOP, caption, egui::FontId::proportional(11.5), k.muted);
    }
    resp
}

/// The recent documents in a rounded box, as Plot's: a row per file (its name over its folder) that opens it; Delete
/// on a focused row or its menu takes it off the list. With none, a quiet card says where they will show.
pub(crate) fn recent_box(ui: &mut Ui, recent: &[String], max: usize) -> Vec<StartAction> {
    let k = super::kit::ink(ui);
    let boxed = token(ui, |t| t.color.surface.chrome);
    let mut actions = Vec::new();
    let width = ui.available_width();
    if recent.is_empty() || max == 0 {
        let (rect, _) = ui.allocate_exact_size(vec2(width, 84.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 14.0, boxed);
        let mark = Rect::from_center_size(pos2(rect.left() + 42.0, rect.center().y), vec2(42.0, 42.0));
        p.rect_filled(mark, 21.0, k.soft);
        super::kit::icon_at(ui, crate::icons::id("file"), mark.center(), 20.0);
        let p = ui.painter();
        p.text(pos2(rect.left() + 78.0, rect.center().y - 9.0), Align2::LEFT_CENTER, tl!("No recent documents yet."), semibold(14.0), k.text);
        p.text(
            pos2(rect.left() + 78.0, rect.center().y + 11.0),
            Align2::LEFT_CENTER,
            tl!("Documents you open show up here. Use Open to browse for one."),
            egui::FontId::proportional(12.5),
            k.muted,
        );
        return actions;
    }
    egui::Frame::NONE.fill(boxed).corner_radius(14.0).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
        ui.set_width(width - 12.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        let row_w = ui.available_width();
        for path in recent.iter().take(max) {
            let p = std::path::Path::new(path);
            let name = p.file_name().map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned());
            let folder = p.parent().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
            let rect = ui.allocate_exact_size(vec2(row_w, 52.0), Sense::hover()).0;
            let resp = interact(ui, rect, ui.make_persistent_id(("sedge-recent", path.as_str())), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
            if resp.hovered() || resp.has_focus() {
                ui.painter().rect_filled(rect, 10.0, k.hover);
            }
            let mark = Rect::from_center_size(pos2(rect.left() + 28.0, rect.center().y), vec2(34.0, 34.0));
            ui.painter().rect_filled(mark, 8.0, k.soft);
            super::kit::icon_at(ui, crate::icons::id("file"), mark.center(), 18.0);
            let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
            p.text(pos2(rect.left() + 56.0, rect.center().y - 8.0), Align2::LEFT_CENTER, &name, semibold(13.5), k.text);
            p.text(pos2(rect.left() + 56.0, rect.center().y + 10.0), Align2::LEFT_CENTER, &folder, egui::FontId::proportional(11.5), k.muted);
            let path_buf = std::path::PathBuf::from(path);
            if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Delete)) {
                actions.push(StartAction::RemoveRecent(path_buf.clone()));
            }
            resp.context_menu(|ui| {
                if ui.button(tl!("Remove from list")).clicked() {
                    actions.push(StartAction::RemoveRecent(path_buf.clone()));
                }
                if ui.button(tl!("Clear Recent Files")).clicked() {
                    actions.push(StartAction::ClearRecent);
                }
            });
            let resp = resp.on_hover_text(path.as_str());
            if resp.clicked() {
                actions.push(StartAction::OpenRecent(path_buf));
            }
        }
    });
    actions
}

/// The greeting at the top of Home, by the hour of the day (English; translated when drawn).
fn greeting() -> &'static str {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use chrono::Timelike;
        match chrono::Local::now().hour() {
            5..=11 => "Good morning",
            12..=17 => "Good afternoon",
            _ => "Good evening",
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        "Welcome back"
    }
}

/// The side bar's head: Quill's mark and its name in the display face.
pub(crate) fn brand(ui: &mut Ui) {
    let ink = super::kit::ink(ui).text;
    let (r, _) = ui.allocate_exact_size(vec2(SIDE_W, 56.0), Sense::hover());
    let logo = Rect::from_center_size(pos2(r.left() + SIDE_PAD + 18.0, r.center().y), vec2(30.0, 30.0));
    if let Some(tex) = mark(ui.ctx()) {
        ui.painter().image(tex.id(), logo, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
    }
    let font = egui::FontId::new(22.0, egui::FontFamily::Name(craft::ui::fonts::DISPLAY.into()));
    ui.painter().text(pos2(logo.right() + 10.0, r.center().y + 1.0), Align2::LEFT_CENTER, "Quill", font, ink);
}

/// Quill's app icon as a texture, decoded once.
fn mark(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let id = egui::Id::unique("quill.start.mark");
    if let Some(tex) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(tex);
    }
    let png = include_bytes!("../../../../assets/app-icon/hicolor/64x64/apps/io.github.webhookstudios.Quill.png");
    let rgba = image::load_from_memory(png).ok()?.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let tex = ctx.load_texture("quill.start.mark", egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()), egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
}

/// Width of the File page's side bar.
pub(crate) const SIDE_W: f32 = 236.0;
/// Space between the side bar's edge and its rows.
const SIDE_PAD: f32 = 12.0;

/// One side-bar row: a rounded pill with the page's icon and name, tinted with the accent for the
/// page shown. A page that needs a document is dimmed and does nothing while none is open.
pub(crate) fn side_row(ui: &mut Ui, icon: &'static str, label: &str, selected: bool, enabled: bool) -> egui::Response {
    let k = super::kit::ink(ui);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let rect = ui.allocate_exact_size(vec2(SIDE_W, 38.0), Sense::hover()).0;
    let resp = interact(ui, rect, ui.make_persistent_id(("sedge-side-row", label)), sense);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, selected, label));
    let row = rect.shrink2(vec2(SIDE_PAD, 2.0));
    if selected {
        ui.painter().rect_filled(row, 10.0, k.soft);
    } else if enabled && resp.hovered() {
        ui.painter().rect_filled(row, 10.0, k.hover);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(row, 10.0, egui::Stroke::new(1.5, k.accent), egui::StrokeKind::Inside);
    }
    let ink = if enabled { k.text } else { k.muted.gamma_multiply(0.7) };
    super::kit::icon_at(ui, crate::icons::id(icon), pos2(row.left() + 20.0, row.center().y), 17.0);
    let family = if selected { egui::FontFamily::Name(craft::ui::fonts::SEMIBOLD.into()) } else { egui::FontFamily::Proportional };
    let font = egui::FontId::new(13.5, family);
    ui.painter().text(pos2(row.left() + 42.0, row.center().y), Align2::LEFT_CENTER, label, font, ink);
    resp
}

/// The side bar's New document button: the accent, the bar's full width.
pub(crate) fn side_new(ui: &mut Ui, label: &str) -> egui::Response {
    let k = super::kit::ink(ui);
    let on_accent = {
        let tokens = &craft::ui::runtime::env::Env::of(ui).tokens;
        super::kit::rgb(tokens.color.text.on_accent)
    };
    let rect = ui.allocate_exact_size(vec2(SIDE_W, 42.0), Sense::hover()).0;
    let resp = interact(ui, rect, ui.make_persistent_id("sedge-side-new"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let b = rect.shrink2(vec2(SIDE_PAD, 1.0));
    let fill = if resp.hovered() { k.accent.gamma_multiply(0.9) } else { k.accent };
    ui.painter().rect_filled(b, 10.0, fill);
    if resp.has_focus() {
        ui.painter().rect_stroke(b.expand(2.0), 12.0, egui::Stroke::new(1.5, k.accent), egui::StrokeKind::Outside);
    }
    let font = egui::FontId::new(13.5, egui::FontFamily::Name(craft::ui::fonts::SEMIBOLD.into()));
    ui.painter().text(pos2(b.left() + 20.0, b.center().y), Align2::CENTER_CENTER, "+", egui::FontId::proportional(18.0), on_accent);
    ui.painter().text(pos2(b.left() + 38.0, b.center().y), Align2::LEFT_CENTER, label, font, on_accent);
    resp
}

/// A small muted caption over a group of side-bar rows.
pub(crate) fn side_caption(ui: &mut Ui, text: &str) {
    let k = super::kit::ink(ui);
    let (rect, _) = ui.allocate_exact_size(vec2(SIDE_W, 34.0), Sense::hover());
    ui.painter().text(pos2(rect.left() + SIDE_PAD + 10.0, rect.bottom() - 8.0), Align2::LEFT_BOTTOM, text, semibold(11.5), k.muted);
}

/// The response of `rect` under `id`. The framework lays some regions out twice in a frame (a measuring run, then the
/// shown one) with the same ids; only the shown run senses clicks, so the two never clash.
fn interact(ui: &mut Ui, rect: Rect, id: egui::Id, sense: Sense) -> egui::Response {
    let measuring = ui.is_sizing_pass() || !ui.is_visible() || craft::ui::runtime::measure::active(ui.ctx());
    let mut resp = ui.interact(rect, id, if measuring { Sense::hover() } else { sense });
    // The side bar's container keeps egui's click from its rows (the press goes to the container), so a primary click
    // released over the row, with no window, menu or dialog above it there, counts as the row's click too.
    if !measuring && sense.senses_click() && ui.is_enabled() && !resp.clicked() {
        let clip = ui.clip_rect().intersect(rect);
        let released = ui.input(|i| i.pointer.primary_clicked().then(|| i.pointer.interact_pos()).flatten());
        if let Some(pos) = released
            && clip.contains(pos)
            && ui.ctx().layer_id_at(pos) == Some(ui.layer_id())
        {
            resp.flags |= egui::response::Flags::CLICKED;
        }
    }
    resp
}
