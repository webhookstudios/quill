//! The icon rail: one button per library panel (a second press closes it), then the outline and comments panes.

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::ui::buttons::{IconButton, ToggleButton};
use craft::ui::contract::{Bind, Props as _, Show as _};
use craft::ui::runtime::env::Env;
use egui::{Color32, Ui};

use super::Panel;
use crate::WordApp;

/// A token colour as egui's.
fn c(c: craft::theme::Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c.0[0], c.0[1], c.0[2], c.0[3])
}

pub(crate) fn show(app: &mut WordApp, ui: &mut Ui) {
    let tokens = &Env::of(ui).tokens;
    let accent = c(tokens.color.accent.solid);
    let rule = c(tokens.color.line.divider);
    super::column(ui, 44.0, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(6.0);
            let mut st = super::state(ui.ctx(), app);
            for panel in Panel::ALL {
                let was = st.panel == Some(panel);
                let mut on = was;
                let out = ToggleButton::new(panel.title().to_string(), Bind::bound(&mut on))
                    .icon(crate::icons::id(panel.icon()))
                    .icon_only()
                    .tooltip(panel.title().to_string())
                    .show(ui);
                if on != was {
                    st.panel = if on { Some(panel) } else { None };
                    super::set_state(ui.ctx(), app, st.clone());
                }
                if on {
                    // The pill at the rail's edge marks the open panel.
                    let rect = out.response.rect;
                    let pill = egui::Rect::from_center_size(egui::pos2(rect.left() - 8.0, rect.center().y), egui::vec2(4.0, rect.height() * 0.55));
                    ui.painter().rect_filled(pill, 2.0, accent);
                }
                ui.add_space(2.0);
            }
            ui.add_space(6.0);
            let (rule_rect, _) = ui.allocate_exact_size(egui::vec2(24.0, 1.0), egui::Sense::hover());
            ui.painter().rect_filled(rule_rect, 0.0, rule);
            ui.add_space(7.0);
            for (icon, tip, id) in [("navPane", "Outline", "view.navigationPane"), ("showComments", "Comments", "view.commentsPane")] {
                IconButton::command(IconId::new(icon), CommandRef::new(id)).label(tl!(tip).to_string()).tooltip(tl!(tip).to_string()).show(ui);
                ui.add_space(2.0);
            }
        });
    });
}
