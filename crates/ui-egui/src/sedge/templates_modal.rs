//! Template management dialog: add multiple templates, remove one or many, open one, and pick custom icons.

use std::collections::BTreeSet;

use craft::behavior::IconId;
use craft::ui::buttons::{Button, IconButton};
use craft::ui::choice::Checkbox;
use craft::ui::contract::{Bind, Props as _, Show as _, ShowContainer as _};
use craft::ui::dialog::Dialog;
use craft::ui::display::Text;
use craft::ui::sections::{DialogRole, FooterButton};
use egui::{Rect, Sense, Ui};
use serde_json::json;

use crate::WordApp;

/// Icons users can assign to personal templates: `(icon_id, accessible_label)`.
pub(crate) const TEMPLATE_ICONS: [(&str, &str); 16] = [
    ("documentTemplate", "Document template"),
    ("blankPage", "Blank page"),
    ("file", "Document"),
    ("bookLayout", "Book"),
    ("envelope", "Letter"),
    ("user", "Person"),
    ("pencil", "Notes"),
    ("chart", "Chart"),
    ("check", "Checklist"),
    ("showNotes", "List"),
    ("readMode", "Reading"),
    ("toc", "Table of contents"),
    ("table", "Table"),
    ("picture", "Picture"),
    ("coverPage", "Cover page"),
    ("themes", "Theme"),
];

#[derive(Clone, Default)]
struct TemplateModalState {
    open: bool,
    selected: BTreeSet<String>,
    picking_icon_for: Option<String>,
    error: Option<String>,
}

fn state_id() -> egui::Id {
    egui::Id::unique("sedge.templates.modal.state")
}

fn load_state(ctx: &egui::Context) -> TemplateModalState {
    ctx.data(|d| d.get_temp::<TemplateModalState>(state_id())).unwrap_or_default()
}

fn save_state(ctx: &egui::Context, state: TemplateModalState) {
    ctx.data_mut(|d| d.insert_temp(state_id(), state));
}

/// Returns the user-chosen icon id for the template at `path`, falling back to `documentTemplate`.
pub(crate) fn template_icon(app: &WordApp, path: &str) -> &'static str {
    let Some(saved) = app.ui.template_icons.get(path) else {
        return "documentTemplate";
    };
    TEMPLATE_ICONS.iter().find(|(id, _)| *id == saved.as_str()).map_or("documentTemplate", |(id, _)| *id)
}

/// Opens the template management dialog on `ctx`.
pub(crate) fn open(ctx: &egui::Context) {
    let mut state = load_state(ctx);
    state.open = true;
    state.error = None;
    save_state(ctx, state);
}

/// Shows the template management dialog when open.
pub(crate) fn show(app: &mut WordApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut state = load_state(&ctx);
    if !state.open {
        return;
    }

    let templates = crate::backstage::personal_templates(app);
    state.selected.retain(|p| templates.iter().any(|t| &t.path == p));
    if state.picking_icon_for.as_deref().is_some_and(|p| !templates.iter().any(|t| t.path == p)) {
        state.picking_icon_for = None;
    }

    let mut add_clicked = false;
    let mut remove_selected_clicked = false;
    let mut toggle_all_clicked = false;
    let mut remove_one: Option<String> = None;
    let mut open_one: Option<String> = None;
    let mut set_icon: Option<(String, &'static str)> = None;

    let close = [FooterButton::new(tl!("Close").to_string(), DialogRole::Cancel)];
    let shown = Dialog::new(tl!("Manage Templates").to_string())
        .id_salt("sedge.templates.modal")
        .opened(Bind::bound(&mut state.open))
        .buttons(close)
        .show(ui, |ui, _| {
            ui.horizontal(|ui| {
                if app.user_templates_dir().is_some()
                    && Button::new(tl!("Add templates…").to_string()).icon(IconId::new("documentTemplate")).show(ui).response.clicked()
                {
                    add_clicked = true;
                }
                let remove_label = if state.selected.is_empty() {
                    tl!("Remove selected").to_string()
                } else {
                    crate::i18n::fmt(tl!("Remove selected ({n})"), &[("n", &state.selected.len().to_string())])
                };
                if Button::new(remove_label).enabled(!state.selected.is_empty()).show(ui).response.clicked() {
                    remove_selected_clicked = true;
                }
                if !templates.is_empty() {
                    let all_selected = state.selected.len() == templates.len();
                    let label = if all_selected { tl!("Clear selection") } else { tl!("Select all") };
                    if Button::new(label.to_string()).show(ui).response.clicked() {
                        toggle_all_clicked = true;
                    }
                }
            });

            if let Some(err) = state.error.as_deref().or(app.backstage_state.personal_error.as_deref()) {
                ui.add_space(4.0);
                ui.colored_label(super::kit::ink(ui).accent, err);
            }

            ui.add_space(6.0);
            if templates.is_empty() {
                super::hint(
                    ui,
                    tl!("No personal templates yet. Click Add templates… to import .dotx, .dotm, or .docx files, or use Save as Word Template."),
                );
                return;
            }

            let mut picking = state.picking_icon_for.clone();
            egui::ScrollArea::vertical().id_salt("sedge.templates.modal.list").max_height(340.0).show(ui, |ui| {
                for t in &templates {
                    let is_picking = picking.as_deref() == Some(&t.path);
                    ui.horizontal(|ui| {
                        let mut checked = state.selected.contains(&t.path);
                        let _ = Checkbox::new(Bind::bound(&mut checked)).id_salt(("tpl-sel", &t.path)).show(ui);
                        if checked {
                            state.selected.insert(t.path.clone());
                        } else {
                            state.selected.remove(&t.path);
                        }

                        let icon = template_icon(app, &t.path);
                        if IconButton::new(crate::icons::id(icon))
                            .id_salt(("tpl-icon-btn", &t.path))
                            .label(tl!("Choose icon").to_string())
                            .tooltip(tl!("Choose icon").to_string())
                            .show(ui)
                            .response
                            .clicked()
                        {
                            picking = if is_picking { None } else { Some(t.path.clone()) };
                        }

                        ui.vertical(|ui| {
                            let _ = Text::new(t.label.clone()).show(ui);
                            if !t.category.is_empty() {
                                super::kit::caption(ui, &t.category);
                            }
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if Button::new(tl!("Remove").to_string()).id_salt(("tpl-rm", &t.path)).show(ui).response.clicked() {
                                remove_one = Some(t.path.clone());
                            }
                            if Button::new(tl!("Open").to_string()).id_salt(("tpl-open", &t.path)).show(ui).response.clicked() {
                                open_one = Some(t.path.clone());
                            }
                        });
                    });

                    if is_picking {
                        let k = super::kit::ink(ui);
                        let current_icon = template_icon(app, &t.path);
                        ui.add_space(2.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.add_space(28.0);
                            for (icon_id, icon_label) in TEMPLATE_ICONS {
                                let (rect, resp) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), Sense::click());
                                let active = icon_id == current_icon;
                                let fill = if active {
                                    k.soft
                                } else if resp.hovered() {
                                    k.hover
                                } else {
                                    k.fill
                                };
                                ui.painter().rect_filled(rect, k.radius, fill);
                                let stroke = if active { egui::Stroke::new(1.5, k.accent) } else { egui::Stroke::new(1.0, k.border) };
                                ui.painter().rect_stroke(rect, k.radius, stroke, egui::StrokeKind::Inside);
                                super::kit::icon_at(
                                    ui,
                                    crate::icons::id(icon_id),
                                    Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0)).center(),
                                    16.0,
                                );
                                let resp = resp.on_hover_text(tl!(icon_label));
                                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!(icon_label)));
                                if resp.clicked() {
                                    set_icon = Some((t.path.clone(), icon_id));
                                }
                            }
                        });
                        ui.add_space(4.0);
                    }
                    ui.add_space(2.0);
                }
            });
            state.picking_icon_for = picking;
        });

    if shown.output.closed.is_some() {
        state.open = false;
    }

    if add_clicked {
        state.error = None;
        let _ = app.run("ui.addTemplate", json!({}));
    }
    if toggle_all_clicked {
        if state.selected.len() == templates.len() {
            state.selected.clear();
        } else {
            state.selected = templates.iter().map(|t| t.path.clone()).collect();
        }
    }
    if remove_selected_clicked {
        let targets: Vec<String> = state.selected.iter().cloned().collect();
        match app.remove_user_templates(&targets) {
            Ok(_) => {
                state.selected.clear();
                state.error = None;
            }
            Err(err) => state.error = Some(err),
        }
    }
    if let Some(path) = remove_one {
        match app.remove_user_templates(std::slice::from_ref(&path)) {
            Ok(_) => {
                state.selected.remove(&path);
                if state.picking_icon_for.as_deref() == Some(path.as_str()) {
                    state.picking_icon_for = None;
                }
                state.error = None;
            }
            Err(err) => state.error = Some(err),
        }
    }
    if let Some((path, icon_id)) = set_icon {
        app.ui.template_icons.insert(path, icon_id.to_string());
        let _ = app.flush_prefs();
        state.picking_icon_for = None;
    }
    if let Some(path) = open_one {
        match app.run("file.newFromTemplate", json!({"path": path})) {
            Ok(_) => {
                app.ui.backstage = false;
                app.canvas.focus_page(&ctx);
                state.open = false;
                state.error = None;
            }
            Err(err) => state.error = Some(err),
        }
    }

    save_state(&ctx, state);
}
