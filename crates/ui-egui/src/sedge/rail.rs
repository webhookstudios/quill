//! The icon rail: an arrow that folds the library away or brings it back, one button per library panel (a second
//! press closes it), a button for the selection's own panel (table, picture, shape, chart, diagram, equation, header
//! and footer) while it calls for one, then the outline pane.

use craft::ui::buttons::IconButton;
use craft::ui::contract::{Props as _, Show as _};
use egui::Ui;

use super::Panel;
use crate::WordApp;

const WIDTH: f32 = 44.0;

/// The context panel the selection calls for: an equation, a picture, a chart, a diagram or a shape that is
/// selected, a table the caret is in, or a header or footer being edited.
fn context_now(app: &WordApp) -> Option<Panel> {
    use quill_doc::para::InlineObject;
    use quill_engine::cmd::{canvas, objects};
    let s = &app.session;
    // Only an object that is really selected (clicked, or just placed) opens its panel: a caret
    // that merely sits beside a shape or chart keeps the panel the person chose.
    let picked = canvas::selected_member(s).map(|(_, _, o)| o).or_else(|| objects::object_selection(s).map(|(_, o)| o));
    if s.math.is_some() {
        return Some(Panel::Equation);
    }
    match picked {
        Some(InlineObject::Image { .. }) => return Some(Panel::Picture),
        Some(InlineObject::Graphic { graphic, .. }) if graphic.chart.is_some() => return Some(Panel::Chart),
        Some(InlineObject::Graphic { graphic, .. }) if graphic.smart_art.is_some() => return Some(Panel::Diagram),
        Some(InlineObject::Shape { .. }) => return Some(Panel::Shape),
        Some(o) if o.is_canvas() => return Some(Panel::Shape),
        _ => {}
    }
    if crate::ribbon::in_table_public(app) {
        Some(Panel::Table)
    } else if s.in_header_footer() {
        Some(Panel::HeaderFooter)
    } else {
        None
    }
}

/// Opens the context panel when the selection enters a table or picks a picture, and puts the earlier panel back
/// when it leaves. Returns whether `st` changed.
fn follow_context(app: &WordApp, st: &mut super::ShellState) -> bool {
    let now = context_now(app);
    if now == st.context {
        return false;
    }
    match now {
        Some(p) => {
            if !st.panel.is_some_and(Panel::is_context) {
                st.before_context = st.panel;
            }
            st.panel = Some(p);
        }
        None => {
            if st.panel.is_some_and(Panel::is_context) {
                st.panel = st.before_context.take();
            }
        }
    }
    st.context = now;
    true
}

/// Keeps the open context panel in sync with the selection before either the measure pass or the paint pass
/// lays out the side bar, so both passes agree on the side bar's width.
pub(crate) fn sync_context(app: &WordApp, ctx: &egui::Context) {
    let mut st = super::state(ctx, app);
    if follow_context(app, &mut st) {
        super::set_state(ctx, app, st);
    }
}

/// `left`: the side bar is at the window's left edge (the panel opens to the rail's right), else at its right.
pub(crate) fn show(app: &mut WordApp, ui: &mut Ui, left: bool) {
    let k = super::kit::ink(ui);
    super::column(ui, "rail", WIDTH, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(6.0);
            let mut st = super::state(ui.ctx(), app);
            // The user's order, without the buttons they hid.
            let mut panels: Vec<Panel> =
                super::rail_panels(&app.ui).into_iter().filter(|p| !app.ui.rail_hidden.iter().any(|k| k == p.key())).collect();
            if let Some(p) = st.context {
                panels.push(p);
            }
            // The fold arrow: the clearest way to put the library away and get it back.
            let (icon, tip) = match (st.panel.is_some(), left) {
                (true, true) | (false, false) => {
                    ("chevronLeft", if st.panel.is_some() { tl!("Hide the side panel") } else { tl!("Show the side panel") })
                }
                _ => ("chevronRight", if st.panel.is_some() { tl!("Hide the side panel") } else { tl!("Show the side panel") }),
            };
            if IconButton::new(crate::icons::id(icon)).label(tip.to_string()).tooltip(tip.to_string()).show(ui).response.clicked() {
                st.panel = match st.panel {
                    Some(_) => None,
                    None => Some(st.context.unwrap_or_else(|| {
                        if panels.contains(&st.last_panel) { st.last_panel } else { panels.first().copied().unwrap_or(st.last_panel) }
                    })),
                };
            }
            ui.add_space(4.0);
            let (rule_rect, _) = ui.allocate_exact_size(egui::vec2(24.0, 1.0), egui::Sense::hover());
            ui.painter().rect_filled(rule_rect, 0.0, k.border);
            ui.add_space(6.0);
            for panel in panels {
                let on = st.panel == Some(panel);
                let response = super::kit::rail_button(ui, panel.icon(), panel.title(), on);
                if response.clicked() {
                    st.panel = if on { None } else { Some(panel) };
                }
                if on {
                    // The pill at the rail's outer edge marks the open panel.
                    let rect = response.rect;
                    let px = if left { rect.left() - 4.0 } else { rect.right() + 4.0 };
                    let pill = egui::Rect::from_center_size(egui::pos2(px, rect.center().y), egui::vec2(4.0, rect.height() * 0.55));
                    ui.painter().rect_filled(pill, 2.0, k.accent);
                }
                ui.add_space(1.0);
            }
            if let Some(p) = st.panel
                && !p.is_context()
            {
                st.last_panel = p;
            }
            super::set_state(ui.ctx(), app, st);
            ui.add_space(6.0);
            let (rule_rect, _) = ui.allocate_exact_size(egui::vec2(24.0, 1.0), egui::Sense::hover());
            ui.painter().rect_filled(rule_rect, 0.0, k.border);
            ui.add_space(7.0);
            // The outline of headings; Comments is in the top bar.
            if super::kit::rail_button(ui, "navPane", tl!("Outline"), app.session.view.nav_pane).clicked() {
                let _ = app.run("view.navigationPane", serde_json::json!({}));
            }
            // Help sits at the foot of the rail.
            let room = ui.available_height() - 40.0;
            if room > 0.0 {
                ui.add_space(room);
            }
            if super::kit::rail_button(ui, "help", tl!("Help and guides"), false).clicked() {
                super::help::open(ui.ctx());
            }
        });
    });
    // The rule between the rail and the library (or the page), on the rail's inner side.
    let r = ui.min_rect();
    let x = if left { r.right() - 0.5 } else { r.left() + 0.5 };
    ui.painter().vline(x, r.y_range(), egui::Stroke::new(1.0, k.border));
}
