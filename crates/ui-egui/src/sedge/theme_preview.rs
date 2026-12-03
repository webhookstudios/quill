//! The picture of the app in a theme the Theme menu shows beside the highlighted theme: the bars, a side panel, a
//! page and an accent button in that theme's colours, in the light or dark mode the app is in.

use std::collections::HashMap;
use std::sync::LazyLock;

use egui::{Color32, Pos2, Rect, Stroke, vec2};

/// Each theme's colours by mode: `(light, dark)`, each a map of token to colour.
type Modes = (HashMap<String, Color32>, HashMap<String, Color32>);

static THEMES: LazyLock<HashMap<&'static str, Modes>> = LazyLock::new(|| {
    crate::app::SEDGE_THEMES
        .iter()
        .filter_map(|(id, _, bytes)| {
            let v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
            let mode = |m: &str| -> HashMap<String, Color32> {
                v.get(m)
                    .and_then(serde_json::Value::as_object)
                    .map(|o| o.iter().filter_map(|(k, c)| Some((k.clone(), hex(c.as_str()?)?))).collect())
                    .unwrap_or_default()
            };
            Some((*id, (mode("light"), mode("dark"))))
        })
        .collect()
});

fn hex(s: &str) -> Option<Color32> {
    let s = s.trim_start_matches('#');
    let n = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
    Some(Color32::from_rgb(n(0)?, n(2)?, n(4)?))
}

/// Shows the picture of theme `id` beside the menu row `row`.
pub(crate) fn show(ctx: &egui::Context, id: &str, label: &str, dark: bool, row: Rect) {
    let Some((light_mode, dark_mode)) = THEMES.get(id) else { return };
    // A theme made for one mode only still shows in that mode.
    let colors = if dark && !dark_mode.is_empty() || light_mode.is_empty() { dark_mode } else { light_mode };
    let c = |k: &str, fallback: Color32| colors.get(k).copied().unwrap_or(fallback);
    let size = vec2(248.0, 168.0);
    // Beside the menu, on whichever side has room.
    let screen = ctx.content_rect();
    let x = if row.right() + 16.0 + size.x <= screen.right() { row.right() + 16.0 } else { row.left() - 16.0 - size.x };
    let at = Pos2::new(x.max(screen.left() + 4.0), (row.top() - 40.0).clamp(screen.top() + 4.0, screen.bottom() - size.y - 4.0));
    egui::Area::new(egui::Id::unique("sedge.themePreview")).order(egui::Order::Tooltip).fixed_pos(at).interactable(false).show(ctx, |ui| {
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let p = ui.painter();
        let frame = Rect::from_min_size(rect.min, size);
        let chrome = c("surface.chrome", Color32::GRAY);
        let border = c("line.border", Color32::DARK_GRAY);
        let text = c("text.normal", Color32::BLACK);
        let muted = c("text.muted", Color32::GRAY);
        let accent = c("accent.solid", Color32::BLUE);
        p.rect_filled(frame.expand(1.0), 7.0, border);
        p.rect_filled(frame, 6.0, chrome);
        // The title bar and the format bar.
        let bar = Rect::from_min_size(frame.min, vec2(size.x, 18.0));
        p.text(bar.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(9.0), text);
        let button = Rect::from_min_size(Pos2::new(frame.right() - 36.0, frame.top() + 4.0), vec2(28.0, 10.0));
        p.rect_filled(button, 3.0, accent);
        let tools = Rect::from_min_size(Pos2::new(frame.left(), bar.bottom()), vec2(size.x, 14.0));
        for i in 0..9 {
            let x = tools.left() + 10.0 + i as f32 * 14.0;
            p.rect_filled(Rect::from_center_size(Pos2::new(x, tools.center().y), vec2(8.0, 6.0)), 1.5, muted);
        }
        p.hline(frame.x_range(), tools.bottom(), Stroke::new(1.0, border));
        // The side panel with a selected rail button, the canvas with its page, and the Format panel.
        let body = Rect::from_min_max(Pos2::new(frame.left(), tools.bottom() + 1.0), frame.max);
        let panel = c("surface.panel", chrome);
        let side = Rect::from_min_size(body.min, vec2(56.0, body.height()));
        p.rect_filled(side, egui::CornerRadius { sw: 6, ..Default::default() }, panel);
        p.rect_filled(Rect::from_min_size(side.min + vec2(4.0, 6.0), vec2(3.0, 10.0)), 1.0, accent);
        for i in 0..4 {
            p.rect_filled(Rect::from_min_size(side.min + vec2(14.0, 8.0 + i as f32 * 22.0), vec2(36.0, 16.0)), 3.0, chrome);
        }
        let format = Rect::from_min_max(Pos2::new(body.right() - 56.0, body.top()), body.max);
        p.rect_filled(format, egui::CornerRadius { se: 6, ..Default::default() }, panel);
        for i in 0..5 {
            p.rect_filled(Rect::from_min_size(format.min + vec2(6.0, 8.0 + i as f32 * 14.0), vec2(40.0 - (i % 2) as f32 * 12.0, 5.0)), 1.5, muted);
        }
        let canvas = Rect::from_min_max(Pos2::new(side.right(), body.top()), Pos2::new(format.left(), body.bottom()));
        p.rect_filled(canvas, 0.0, c("surface.canvas", Color32::DARK_GRAY));
        let page = Rect::from_min_max(canvas.min + vec2(14.0, 8.0), Pos2::new(canvas.right() - 14.0, canvas.bottom()));
        p.rect_filled(page, 0.0, Color32::WHITE);
        p.rect_filled(Rect::from_min_size(page.min + vec2(10.0, 10.0), vec2(70.0, 7.0)), 1.5, Color32::from_gray(40));
        for i in 0..6 {
            let w = if i % 3 == 2 { 60.0 } else { page.width() - 20.0 };
            p.rect_filled(Rect::from_min_size(page.min + vec2(10.0, 24.0 + i as f32 * 9.0), vec2(w, 4.0)), 1.0, Color32::from_gray(170));
        }
    });
}

/// The colours a theme card shows for theme `id` in the light or dark mode: chrome, panel, canvas, accent and text.
pub(crate) fn swatch(id: &str, dark: bool) -> Option<[Color32; 5]> {
    let (light_mode, dark_mode) = THEMES.get(id)?;
    let colors = if dark && !dark_mode.is_empty() || light_mode.is_empty() { dark_mode } else { light_mode };
    let c = |k: &str| colors.get(k).copied().unwrap_or(Color32::GRAY);
    Some([c("surface.chrome"), c("surface.panel"), c("surface.canvas"), c("accent.solid"), c("text.normal")])
}
