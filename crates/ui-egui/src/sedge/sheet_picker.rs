//! The window that picks a chart's data from a spreadsheet: the sheet's cells in a grid, a drag over them picks the
//! range (its first row names the series, its first column the categories), and Use these cells runs
//! `chart.fromSheet`. It opens once `ui.chartFromSheet` has read a file into `Prefs::chart_sheet`.

use craft::ui::contract::{Bind, Entry, Props as _, Show as _};
use egui::{Color32, Pos2, Rect, Sense, Stroke, vec2};
use serde_json::{Value, json};

use crate::WordApp;

const CELL: egui::Vec2 = egui::vec2(92.0, 24.0);
const HEAD: egui::Vec2 = egui::vec2(40.0, 22.0);

/// The range being picked: (first row, first column, last row, last column), 0-based; and the corner a drag holds.
#[derive(Clone, Copy, Default)]
struct Pick {
    range: Option<(usize, usize, usize, usize)>,
    anchor: Option<(usize, usize)>,
}

fn pick_id() -> egui::Id {
    egui::Id::unique("sedge.sheetPicker.pick")
}

/// Column `c` (0-based) as spreadsheet letters: A, B, … Z, AA…
fn letters(mut c: usize) -> String {
    let mut s = Vec::new();
    loop {
        s.push(b'A' + (c % 26) as u8);
        if c < 26 {
            break;
        }
        c = c / 26 - 1;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

fn range_text((r0, c0, r1, c1): (usize, usize, usize, usize)) -> String {
    format!("{}{}:{}{}", letters(c0), r0 + 1, letters(c1), r1 + 1)
}

pub(crate) fn show(app: &mut WordApp, ctx: &egui::Context) {
    let Some(held) = app.ui.chart_sheet.clone() else {
        ctx.data_mut(|d| d.remove::<Pick>(pick_id()));
        return;
    };
    let rows: Vec<Vec<String>> = held["rows"]
        .as_array()
        .map(|rs| {
            rs.iter().map(|r| r.as_array().map(|c| c.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default()).collect()
        })
        .unwrap_or_default();
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut pick = ctx.data(|d| d.get_temp::<Pick>(pick_id())).unwrap_or_default();
    if pick.range.is_none() && !rows.is_empty() && cols > 0 {
        pick.range = Some((0, 0, rows.len() - 1, cols - 1));
    }
    let tokens = &craft::ui::runtime::env::Env::of_root(ctx).tokens;
    let (fill, border) = (super::kit::rgb(tokens.color.surface.panel), super::kit::rgb(tokens.color.line.border));
    let mut action: Option<Value> = None;
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::unique("sedge.sheetPicker"))
        .frame(egui::Frame::new().fill(fill).stroke(Stroke::new(1.0, border)).corner_radius(12).inner_margin(egui::Margin::same(20)))
        .show(ctx, |ui| {
            let k = super::kit::ink(ui);
            ui.set_width(720.0);
            super::heading(ui, tl!("Chart data from a spreadsheet"));
            super::hint(
                ui,
                tl!("Drag across the cells to chart. The first row of the range names the series and the first column names the categories."),
            );
            ui.add_space(6.0);
            // The workbook's sheets, when it has more than one.
            let sheets: Vec<String> =
                held["sheets"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
            if sheets.len() > 1 {
                let entries: Vec<Entry<String>> = sheets.iter().map(|s| Entry::new(s.clone(), s.clone())).collect();
                let mut sheet = held["sheet"].as_str().unwrap_or_default().to_string();
                let before = sheet.clone();
                ui.horizontal(|ui| {
                    ui.label(tl!("Sheet"));
                    super::capped(ui, 220.0, |ui| {
                        craft::ui::pickers::ComboBox::new(tl!("Sheet").to_string(), Bind::bound(&mut sheet), &entries).show(ui)
                    });
                });
                if sheet != before {
                    let mut source = held["source"].clone();
                    source["sheet"] = json!(sheet);
                    action = Some(json!({"read": source}));
                }
                ui.add_space(6.0);
            }
            egui::ScrollArea::both().max_height(ctx.content_rect().height() * 0.55).auto_shrink([false, true]).show(ui, |ui| {
                grid(ui, &rows, cols, &mut pick, k);
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let shown = pick.range.map(range_text).unwrap_or_default();
                ui.label(egui::RichText::new(crate::i18n::fmt(tl!("Range: {range}"), &[("range", &shown)])).size(12.5).color(k.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let ok = craft::ui::buttons::Button::new(tl!("Use these cells").to_string()).variant(craft::theme::Variant::PRIMARY).show(ui);
                    if ok.response.clicked()
                        && let Some(r) = pick.range
                    {
                        let mut params = held["source"].clone();
                        if let Some(sheet) = held["sheet"].as_str() {
                            params["sheet"] = json!(sheet);
                        }
                        params["range"] = json!(range_text(r));
                        action = Some(json!({"chart": params}));
                    }
                    if craft::ui::buttons::Button::new(tl!("Cancel").to_string()).show(ui).response.clicked() {
                        close = true;
                    }
                });
            });
        });
    if modal.should_close() {
        close = true;
    }
    ctx.data_mut(|d| d.insert_temp(pick_id(), pick));
    if let Some(a) = action {
        if let Some(read) = a.get("read") {
            ctx.data_mut(|d| d.remove::<Pick>(pick_id()));
            if let Err(e) = app.read_chart_sheet(read.clone()) {
                app.status(e);
            }
        } else if let Some(params) = a.get("chart") {
            match app.run("chart.fromSheet", params.clone()) {
                Ok(_) => close = true,
                // The window stays, and the status line says why the range didn't chart.
                Err(e) => app.status(e),
            }
        }
    }
    if close {
        app.ui.chart_sheet = None;
    }
}

/// The cells, with column letters over them and row numbers beside them; a drag picks the range.
fn grid(ui: &mut egui::Ui, rows: &[Vec<String>], cols: usize, pick: &mut Pick, k: super::kit::Ink) {
    let size = vec2(HEAD.x + CELL.x * cols as f32, HEAD.y + CELL.y * rows.len() as f32);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let p = ui.painter();
    let origin = rect.min + vec2(HEAD.x, HEAD.y);
    let cell_at = |pos: Pos2| -> Option<(usize, usize)> {
        let d = pos - origin;
        if d.x < 0.0 || d.y < 0.0 {
            return None;
        }
        let (r, c) = ((d.y / CELL.y) as usize, (d.x / CELL.x) as usize);
        (r < rows.len() && c < cols).then_some((r, c))
    };
    if (response.drag_started() || response.clicked())
        && let Some(at) = response.interact_pointer_pos().and_then(cell_at)
    {
        pick.anchor = Some(at);
        pick.range = Some((at.0, at.1, at.0, at.1));
    }
    if response.dragged()
        && let (Some(a), Some(b)) = (pick.anchor, response.interact_pointer_pos().and_then(cell_at))
    {
        pick.range = Some((a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)));
    }
    if response.drag_stopped() {
        pick.anchor = None;
    }
    let paper = Color32::WHITE;
    let ink = Color32::from_gray(30);
    let line = Color32::from_gray(214);
    p.rect_filled(Rect::from_min_size(origin, vec2(CELL.x * cols as f32, CELL.y * rows.len() as f32)), 0.0, paper);
    let font = egui::FontId::proportional(11.5);
    for c in 0..cols {
        let head = Rect::from_min_size(Pos2::new(origin.x + c as f32 * CELL.x, rect.top()), vec2(CELL.x, HEAD.y));
        p.text(head.center(), egui::Align2::CENTER_CENTER, letters(c), font.clone(), k.muted);
    }
    for (r, row) in rows.iter().enumerate() {
        let head = Rect::from_min_size(Pos2::new(rect.left(), origin.y + r as f32 * CELL.y), vec2(HEAD.x, CELL.y));
        p.text(head.center(), egui::Align2::CENTER_CENTER, (r + 1).to_string(), font.clone(), k.muted);
        for c in 0..cols {
            let cell = Rect::from_min_size(origin + vec2(c as f32 * CELL.x, r as f32 * CELL.y), CELL);
            if let Some((r0, c0, r1, c1)) = pick.range
                && (r0..=r1).contains(&r)
                && (c0..=c1).contains(&c)
            {
                // The names row and column of the range read as headings; the numbers as the picked body.
                let heading = r == r0 || c == c0;
                p.rect_filled(cell, 0.0, k.accent.gamma_multiply(if heading { 0.32 } else { 0.18 }));
            }
            p.rect_stroke(cell, 0.0, Stroke::new(1.0, line), egui::StrokeKind::Inside);
            if let Some(text) = row.get(c).filter(|t| !t.is_empty()) {
                let galley = p.layout_no_wrap(text.clone(), font.clone(), ink);
                let clip = cell.shrink(3.0);
                p.with_clip_rect(clip).galley(Pos2::new(clip.left(), cell.center().y - galley.size().y / 2.0), galley, ink);
            }
        }
    }
    if let Some((r0, c0, r1, c1)) = pick.range {
        let outline = Rect::from_min_max(
            origin + vec2(c0 as f32 * CELL.x, r0 as f32 * CELL.y),
            origin + vec2((c1 + 1) as f32 * CELL.x, (r1 + 1) as f32 * CELL.y),
        );
        p.rect_stroke(outline, 0.0, Stroke::new(2.0, k.accent), egui::StrokeKind::Inside);
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Grid, true, tl!("Spreadsheet cells")));
}
