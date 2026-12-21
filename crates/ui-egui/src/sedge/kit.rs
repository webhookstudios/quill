//! The pieces the Sedge panels are built from: flat list rows with an icon, tiles in a grid, choice cards and
//! info rows. Everything takes its colours from the theme tokens, so every palette applies.

use craft::behavior::IconId;
use craft::behavior::{Input, Metrics};
use craft::keymap::CommandRef;
use craft::theme::Variant;
use craft::ui::buttons::Button;
use craft::ui::contract::{Access, Common, Component, Cx, MeasureCx, PaintUi, Props as _, Role, Show as _, Sizing};
use craft::ui::display::Icon;
use craft::ui::primitives::HAlign;
use craft::ui::runtime::env::Env;
use craft::ui::style::{ComponentStyle, StyleCx};
use egui::{Color32, Rect, Response, Sense, Ui};

/// A token colour as egui's.
pub(crate) fn rgb(c: craft::theme::Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c.0[0], c.0[1], c.0[2], c.0[3])
}

/// The theme colours the panels paint with.
#[derive(Clone, Copy)]
pub(crate) struct Ink {
    pub(crate) fill: Color32,
    pub(crate) border: Color32,
    pub(crate) hover: Color32,
    pub(crate) text: Color32,
    pub(crate) muted: Color32,
    pub(crate) accent: Color32,
    pub(crate) soft: Color32,
    pub(crate) radius: f32,
}

pub(crate) fn ink(ui: &Ui) -> Ink {
    let tokens = &Env::of(ui).tokens;
    Ink {
        fill: rgb(tokens.color.surface.panel),
        border: rgb(tokens.color.line.border),
        hover: rgb(tokens.color.state.hover),
        text: rgb(tokens.color.text.normal),
        muted: rgb(tokens.color.text.muted),
        accent: rgb(tokens.color.accent.solid),
        soft: rgb(tokens.color.accent.soft),
        radius: tokens.shape.radius.control,
    }
}

/// A full-width flat row: the icon, then the label. It runs `cmd` when pressed.
pub(crate) fn row(ui: &mut Ui, icon: &'static str, label: &str, cmd: CommandRef) -> Response {
    let width = ui.available_width();
    super::capped(ui, width, |ui| row_in(ui, icon, label, cmd))
}

/// `label` cut with "…" to fit the room a full-width row leaves for its text (beside the icon and padding), or `None`
/// when it fits: a longer translation stays inside the panel, and the row's name and tooltip keep the whole label.
fn fitted(ui: &Ui, label: &str) -> Option<String> {
    let room = ui.available_width() - 44.0;
    let font = egui::FontId::proportional(13.0);
    let width = |t: &str| ui.fonts_mut(|f| f.layout_no_wrap(t.to_string(), font.clone(), Color32::WHITE).size().x);
    if room <= 0.0 || width(label) <= room {
        return None;
    }
    let chars: Vec<char> = label.chars().collect();
    let mut n = chars.len();
    while n > 1 {
        n -= 1;
        let cut: String = chars[..n].iter().collect::<String>().trim_end().to_string() + "…";
        if width(&cut) <= room {
            return Some(cut);
        }
    }
    Some("…".into())
}

fn row_in(ui: &mut Ui, icon: &'static str, label: &str, cmd: CommandRef) -> Response {
    let short = fitted(ui, label);
    let button = Button::command(cmd).label(label.to_string());
    let button = match &short {
        Some(s) => button.painted(s.clone()),
        None => button,
    };
    let response = button.icon(crate::icons::id(icon)).variant(Variant::GHOST).sizing(Sizing::FillWidth).align(HAlign::Start).show(ui).response;
    if short.is_some() { response.on_hover_text(label) } else { response }
}

/// A full-width flat row with no command of its own: the caller acts on its response.
pub(crate) fn row_plain(ui: &mut Ui, icon: &'static str, label: &str) -> Response {
    let width = ui.available_width();
    super::capped(ui, width, |ui| row_plain_in(ui, icon, label))
}

fn row_plain_in(ui: &mut Ui, icon: &'static str, label: &str) -> Response {
    let short = fitted(ui, label);
    let button = Button::new(label.to_string());
    let button = match &short {
        Some(s) => button.painted(s.clone()),
        None => button,
    };
    let response = button.icon(crate::icons::id(icon)).variant(Variant::GHOST).sizing(Sizing::FillWidth).align(HAlign::Start).show(ui).response;
    if short.is_some() { response.on_hover_text(label) } else { response }
}

/// A small caption over a group of controls.
pub(crate) fn caption(ui: &mut Ui, text: &str) {
    ui.add_space(8.0);
    super::hint(ui, text);
    ui.add_space(3.0);
}

/// Paints the icon `id` centred at `center` inside `ui`.
pub(crate) fn icon_at(ui: &mut Ui, id: IconId, center: egui::Pos2, side: f32) {
    let rect = Rect::from_center_size(center, egui::vec2(side, side));
    // Its own id from where it is drawn: icons drawn in one pass (a grid in a popup) never share one.
    let salt = ("sedge.kit.icon", id.clone(), (center.x * 4.0) as i32, (center.y * 4.0) as i32);
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(salt).max_rect(rect).layout(egui::Layout::top_down(egui::Align::Center)));
    Icon::new(id.into()).show(&mut child);
}

/// True during `craft`'s measuring / sizing pass, where raw `egui` widgets must sense only hover
/// so the measuring pass and painted pass do not clash widget IDs.
pub(crate) fn measuring(ui: &Ui) -> bool {
    ui.is_sizing_pass() || !ui.is_visible() || craft::ui::runtime::measure::active(ui.ctx())
}

fn click_sense(ui: &Ui) -> Sense {
    if measuring(ui) { Sense::hover() } else { Sense::click() }
}

/// A tile: a bordered card with an icon over its label. `on` marks the chosen one.
fn tile(ui: &mut Ui, rect: Rect, icon: &'static str, label: &str, tip: &str, on: bool) -> Response {
    let k = ink(ui);
    let measuring = measuring(ui);
    let response = ui.allocate_rect(rect, click_sense(ui));
    let response = if measuring || tip.is_empty() { response } else { response.on_hover_text(tip) };
    let fill = if on {
        k.soft
    } else if response.hovered() {
        k.hover
    } else {
        k.fill
    };
    ui.painter().rect_filled(rect, k.radius, fill);
    let stroke = if on { egui::Stroke::new(1.5, k.accent) } else { egui::Stroke::new(1.0, k.border) };
    ui.painter().rect_stroke(rect, k.radius, stroke, egui::StrokeKind::Inside);
    icon_at(ui, crate::icons::id(icon), egui::pos2(rect.center().x, rect.top() + 18.0), 20.0);
    // The label wraps to at most two centred lines under the icon, inside the tile.
    let mut job = egui::text::LayoutJob::simple(label.to_string(), egui::FontId::proportional(11.5), k.text, rect.width() - 10.0);
    job.halign = egui::Align::Center;
    job.wrap.max_rows = 2;
    job.wrap.break_anywhere = false;
    job.wrap.overflow_character = Some('…');
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(egui::pos2(rect.center().x, rect.top() + 32.0), galley, k.text);
    if !measuring {
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    }
    response
}

/// A grid of tiles, `cols` across. Each item is (icon, label, tooltip). Returns the pressed one.
pub(crate) fn tiles(ui: &mut Ui, cols: usize, items: &[(&'static str, &str, &str)], on: impl Fn(usize) -> bool) -> Option<usize> {
    tiles_at(ui, cols, items, on).0
}

/// [`tiles`], with each tile's rectangle, for a caller that draws over them.
pub(crate) fn tiles_at(ui: &mut Ui, cols: usize, items: &[(&'static str, &str, &str)], on: impl Fn(usize) -> bool) -> (Option<usize>, Vec<Rect>) {
    let mut rects = Vec::with_capacity(items.len());
    let gap = 6.0;
    let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
    let h = 66.0;
    let mut picked = None;
    for (r, chunk) in items.chunks(cols).enumerate() {
        let (line, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), Sense::hover());
        for (c, (icon, label, tip)) in chunk.iter().enumerate() {
            let rect = Rect::from_min_size(egui::pos2(line.left() + c as f32 * (w + gap), line.top()), egui::vec2(w, h));
            if tile(ui, rect, icon, label, tip, on(r * cols + c)).clicked() {
                picked = Some(r * cols + c);
            }
            rects.push(rect);
        }
        ui.add_space(gap);
    }
    (picked, rects)
}

/// Two or three cards side by side, each with a drawn glyph over its label; `chosen` marks the current one.
pub(crate) fn choice_cards(
    ui: &mut Ui,
    labels: &[&str],
    chosen: Option<usize>,
    glyph: impl Fn(&egui::Painter, Rect, Color32, usize),
) -> Option<usize> {
    let k = ink(ui);
    let gap = 6.0;
    let n = labels.len().max(1) as f32;
    let w = ((ui.available_width() - gap * (n - 1.0)) / n).floor();
    let h = 64.0;
    let (line, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), Sense::hover());
    let mut picked = None;
    for (i, label) in labels.iter().enumerate() {
        let rect = Rect::from_min_size(egui::pos2(line.left() + i as f32 * (w + gap), line.top()), egui::vec2(w, h));
        let measuring = measuring(ui);
        let response = ui.allocate_rect(rect, click_sense(ui));
        let on = chosen == Some(i);
        let fill = if on {
            k.soft
        } else if response.hovered() {
            k.hover
        } else {
            k.fill
        };
        ui.painter().rect_filled(rect, k.radius, fill);
        let stroke = if on { egui::Stroke::new(1.5, k.accent) } else { egui::Stroke::new(1.0, k.border) };
        ui.painter().rect_stroke(rect, k.radius, stroke, egui::StrokeKind::Inside);
        let art = Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + 24.0), egui::vec2(w - 16.0, 30.0));
        glyph(ui.painter(), art, if on { k.accent } else { k.muted }, i);
        ui.painter().text(
            egui::pos2(rect.center().x, rect.bottom() - 8.0),
            egui::Align2::CENTER_BOTTOM,
            *label,
            egui::FontId::proportional(11.5),
            k.text,
        );
        if !measuring {
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, *label));
        }
        if response.clicked() {
            picked = Some(i);
        }
    }
    picked
}

/// A row of facts on a card, all at the same inset: the icon, then the text. With `sense` it reads as a button.
pub(crate) fn info_row(ui: &mut Ui, icon: &'static str, text: &str, sense: bool) -> Response {
    let k = ink(ui);
    let h = 28.0;
    let measuring = measuring(ui);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), if sense { click_sense(ui) } else { Sense::hover() });
    if sense && response.hovered() {
        ui.painter().rect_filled(rect, k.radius, k.hover);
    }
    icon_at(ui, crate::icons::id(icon), egui::pos2(rect.left() + 16.0, rect.center().y), 16.0);
    ui.painter().text(egui::pos2(rect.left() + 32.0, rect.center().y), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(12.5), k.text);
    if !measuring {
        if sense {
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
        } else {
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
        }
    }
    response
}

/// A panel's header: its title, and at the end a chevron that folds the panel away. True when the chevron is pressed.
pub(crate) fn panel_header(ui: &mut Ui, title: &str, fold_icon: &'static str, fold_tip: &str) -> bool {
    let mut fold = false;
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        // Room for the fold arrow after the title.
        let w = (ui.available_width() - 40.0).max(40.0);
        super::heading_in(ui, title, w);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(6.0);
            fold = craft::ui::buttons::IconButton::new(crate::icons::id(fold_icon))
                .label(fold_tip.to_string())
                .tooltip(fold_tip.to_string())
                .show(ui)
                .response
                .clicked();
        });
    });
    fold
}

/// The look of [`SizedIcon`]: none of its own.
#[derive(Clone, Debug, PartialEq, ComponentStyle)]
struct SizedIconStyle {
    #[style(metrics)]
    metrics: Metrics,
}

/// An icon painted at the size of the rectangle it is shown at, not the control size's: the rail's larger icons.
/// Display only; the button around it carries the name and the press.
#[derive(craft::ui::contract::Component, craft::ui::contract::Props)]
#[component(canvas_control)]
struct SizedIcon {
    #[common]
    common: Common,
    id: IconId,
}

impl Component for SizedIcon {
    const ROLE: Role = Role::GRAPHICS_OBJECT;
    const ALT_ROLES: &'static [Role] = &[Role::None];
    const INPUT: Input = Input::Display;
    const PARTS: bool = false;
    const STOPS: bool = false;
    const OVERLAYS: bool = false;
    type Style = SizedIconStyle;
    type Output = Response;

    fn style(_: &StyleCx<'_>, _: SizedIconStyleKey) -> SizedIconStyle {
        SizedIconStyle { metrics: Metrics::new() }
    }

    fn measure(&mut self, _: &MeasureCx<'_, Self>) -> egui::Vec2 {
        egui::Vec2::ZERO
    }

    fn paint(&mut self, ui: &mut PaintUi<'_>, cx: &Cx<'_, Self>) {
        let rect = cx.response.rect;
        ui.draw().icon(rect, &craft::ui::primitives::IconSpec::svg(self.id.clone()));
    }

    fn access(&self, access: &mut Access, _: &Cx<'_, Self>) {
        access.role(Role::None);
    }

    fn finish(self, cx: Cx<'_, Self>) -> Response {
        cx.response.clone()
    }
}

/// A rail button: a square with a larger icon than a toolbar's, its name as the tooltip and accessible name, marked
/// while `on`. Returns its response (a click toggles).
pub(crate) fn rail_button(ui: &mut Ui, icon: &'static str, name: &str, on: bool) -> Response {
    let k = ink(ui);
    let measuring = measuring(ui);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(36.0, 34.0), click_sense(ui));
    let response = if measuring { response } else { response.on_hover_text(name) };
    let fill = if on {
        Some(k.soft)
    } else if response.hovered() {
        Some(k.hover)
    } else {
        None
    };
    if let Some(f) = fill {
        ui.painter().rect_filled(rect, k.radius, f);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(rect, k.radius, egui::Stroke::new(1.5, k.accent), egui::StrokeKind::Inside);
    }
    let icon_rect = Rect::from_center_size(rect.center(), egui::vec2(22.0, 22.0));
    SizedIcon { common: Common::new(), id: crate::icons::id(icon) }.show_at(ui, icon_rect);
    if !measuring {
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
    }
    response
}
