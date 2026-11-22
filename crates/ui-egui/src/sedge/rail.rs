//! The icon rail: one button per library panel (a second press closes it), then the outline and comments panes.

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::ui::buttons::{IconButton, ToggleButton};
use craft::ui::contract::{Bind, Props as _, Show as _};
use egui::Ui;

use super::Panel;
use crate::WordApp;

pub(crate) fn show(app: &mut WordApp, ui: &mut Ui) {
    super::column(ui, 44.0, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(6.0);
            let mut st = super::state(ui.ctx(), app);
            for panel in Panel::ALL {
                let was = st.panel == Some(panel);
                let mut on = was;
                ToggleButton::new(panel.title().to_string(), Bind::bound(&mut on))
                    .icon(crate::icons::id(panel.icon()))
                    .icon_only()
                    .tooltip(panel.title().to_string())
                    .show(ui);
                if on != was {
                    st.panel = if on { Some(panel) } else { None };
                    super::set_state(ui.ctx(), app, st.clone());
                }
                ui.add_space(2.0);
            }
            ui.add_space(10.0);
            for (icon, tip, id) in [("navPane", "Outline", "view.navigationPane"), ("showComments", "Comments", "view.commentsPane")] {
                IconButton::command(IconId::new(icon), CommandRef::new(id)).label(tl!(tip).to_string()).tooltip(tl!(tip).to_string()).show(ui);
                ui.add_space(2.0);
            }
        });
    });
}
