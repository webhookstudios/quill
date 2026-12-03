//! The setup window: on the first run, and from the main menu's Change defaults. How Quill looks (theme, light or
//! dark) and how new documents start (font, size, paper, units), with the name comments are signed with. Every
//! choice runs a command (`ui.palette`, `ui.theme`, `ui.defaults`, `ui.startScreen`), so it applies at once.

use craft::ui::contract::{Bind, Entry, Props as _, Show as _};
use egui::{Color32, Rect, Sense, Stroke, Ui, vec2};
use serde_json::json;

use crate::WordApp;

/// Shows the window while it is open, and opens it on a first run.
pub(crate) fn show(app: &mut WordApp, ctx: &egui::Context) {
    // Opens by itself once, on the first run; it counts as seen as soon as it shows, so quitting with it open never
    // brings it back. After that only Change defaults… opens it.
    if !app.ui.setup_done && !app.ui.setup_open && app.settings.is_some() {
        app.ui.setup_open = true;
        app.ui.setup_done = true;
    }
    if !app.ui.setup_open {
        return;
    }
    let k = {
        let tokens = &craft::ui::runtime::env::Env::of_root(ctx).tokens;
        (super::kit::rgb(tokens.color.surface.panel), super::kit::rgb(tokens.color.line.border))
    };
    let modal = egui::Modal::new(egui::Id::unique("sedge.setup"))
        .frame(egui::Frame::new().fill(k.0).stroke(Stroke::new(1.0, k.1)).corner_radius(12).inner_margin(egui::Margin::same(24)))
        .show(ctx, |ui| {
            ui.set_width(560.0);
            body(app, ui)
        });
    if modal.inner || modal.should_close() {
        let _ = app.run("ui.setup", json!({"value": false}));
    }
}

/// The window's contents; true when Done is pressed.
fn body(app: &mut WordApp, ui: &mut Ui) -> bool {
    let ink = super::kit::ink(ui);
    super::heading(ui, tl!("Welcome to Quill"));
    super::hint(ui, tl!("Pick how Quill looks and how new documents start. You can change all of this later from the main menu, Change defaults."));
    let mut done = false;
    egui::ScrollArea::vertical().max_height(ui.ctx().content_rect().height() * 0.7).show(ui, |ui| {
        // Room for the scroll bar at the end.
        ui.set_width(544.0);
        super::kit::caption(ui, tl!("Language"));
        language(app, ui);
        super::kit::caption(ui, tl!("Theme"));
        themes(app, ui);
        super::kit::caption(ui, tl!("Light / Dark"));
        let modes = ["system", "light", "dark"];
        let labels = [tl!("Follow the system"), tl!("Light"), tl!("Dark")];
        let current = modes.iter().position(|m| *m == app.ui.theme.code());
        let pick = super::kit::choice_cards(ui, &labels, current, |p, r, c, i| {
            let half = Rect::from_center_size(r.center(), vec2(r.height() * 1.4, r.height() - 6.0));
            let (light, dark) = (Color32::from_gray(235), Color32::from_gray(40));
            match i {
                0 => {
                    let (l, rr) = half.split_left_right_at_fraction(0.5);
                    p.rect_filled(l, 3.0, light);
                    p.rect_filled(rr, 3.0, dark);
                }
                1 => {
                    p.rect_filled(half, 3.0, light);
                }
                _ => {
                    p.rect_filled(half, 3.0, dark);
                }
            }
            p.rect_stroke(half, 3.0, Stroke::new(1.0, c), egui::StrokeKind::Outside);
        });
        if let Some(i) = pick {
            let _ = app.run("ui.theme", json!({"value": modes[i]}));
        }

        super::kit::caption(ui, tl!("Side bar"));
        let sides = [tl!("On the left"), tl!("On the right")];
        let current = Some(if app.ui.format_left { 0 } else { 1 });
        let pick = super::kit::choice_cards(ui, &sides, current, |p, r, c, i| {
            // A window with the panel drawn on its side.
            let win = Rect::from_center_size(r.center(), vec2(r.height() * 1.5, r.height() - 6.0));
            p.rect_stroke(win, 3.0, Stroke::new(1.0, c), egui::StrokeKind::Inside);
            let w = win.width() * 0.3;
            let panel = if i == 0 {
                Rect::from_min_size(win.min, vec2(w, win.height()))
            } else {
                Rect::from_min_size(egui::pos2(win.max.x - w, win.min.y), vec2(w, win.height()))
            };
            p.rect_filled(panel.shrink(2.0), 2.0, c.gamma_multiply(0.6));
        });
        if let Some(i) = pick {
            let _ = app.run("ui.formatSide", json!({"value": if i == 0 { "left" } else { "right" }}));
        }

        ui.add_space(10.0);
        super::heading(ui, tl!("New documents"));
        documents(app, ui);

        ui.add_space(10.0);
        super::heading(ui, tl!("You"));
        you(app, ui);
    });
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let b = craft::ui::buttons::Button::new(tl!("Done").to_string()).variant(craft::theme::Variant::PRIMARY).show(ui);
            if b.response.clicked() {
                done = true;
            }
            ui.label(egui::RichText::new(tl!("Changes apply as you pick them.")).size(11.5).color(ink.muted));
        });
    });
    done
}

/// The themes as cards, four across: a small picture of the app in each, the current one marked.
/// The interface language: the system's, or one of the languages Quill's menus come in. It changes at once.
fn language(app: &mut WordApp, ui: &mut Ui) {
    let system = tl!("Follow the system").to_string();
    let mut names: Vec<(String, String)> = vec![(crate::i18n::AUTO.to_string(), system)];
    names.extend(crate::i18n::Lang::for_picker().into_iter().map(|l| (l.code().to_string(), l.name().to_string())));
    let entries: Vec<Entry<String>> = names.iter().map(|(_, n)| Entry::new(n.clone(), n.clone())).collect();
    let current = crate::i18n::normalize_pref(&app.ui.language).unwrap_or(crate::i18n::AUTO);
    let mut shown = names.iter().find(|(c, _)| c == current).map(|(_, n)| n.clone()).unwrap_or_default();
    let before = shown.clone();
    super::capped(ui, 260.0, |ui| craft::ui::pickers::ComboBox::new(tl!("Language").to_string(), Bind::bound(&mut shown), &entries).show(ui));
    if shown != before
        && let Some((code, _)) = names.iter().find(|(_, n)| *n == shown)
    {
        let _ = app.run("ui.language", serde_json::json!({ "value": code }));
    }
    super::hint(ui, tl!("Menus and buttons change; your documents don't."));
}

fn themes(app: &mut WordApp, ui: &mut Ui) {
    let ink = super::kit::ink(ui);
    let dark = ui.visuals().dark_mode;
    let (cols, gap, h) = (4, 8.0, 74.0);
    let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
    let mut picked = None;
    for chunk in crate::app::SEDGE_THEMES.chunks(cols) {
        let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        for (c, (id, label, _)) in chunk.iter().enumerate() {
            let rect = Rect::from_min_size(line.min + vec2(c as f32 * (w + gap), 0.0), vec2(w, h));
            let response = ui.allocate_rect(rect, Sense::click());
            let on = app.ui.palette == *id;
            let Some([chrome, panel, canvas, accent, text]) = super::theme_preview::swatch(id, dark) else { continue };
            let art = Rect::from_min_size(rect.min + vec2(6.0, 6.0), vec2(w - 12.0, h - 30.0));
            let p = ui.painter();
            p.rect_filled(art, 4.0, chrome);
            let (side, rest) = art.split_left_right_at_fraction(0.28);
            p.rect_filled(side.shrink(3.0), 2.0, panel);
            p.rect_filled(rest.shrink(3.0), 2.0, canvas);
            p.rect_filled(Rect::from_center_size(rest.shrink(3.0).center(), vec2(rest.width() * 0.4, rest.height() - 10.0)), 0.0, Color32::WHITE);
            p.rect_filled(Rect::from_min_size(art.right_top() + vec2(-18.0, 4.0), vec2(12.0, 6.0)), 2.0, accent);
            p.rect_filled(Rect::from_min_size(side.min + vec2(6.0, 8.0), vec2(side.width() - 12.0, 3.0)), 1.0, text);
            p.text(rect.center_bottom() - vec2(0.0, 12.0), egui::Align2::CENTER_CENTER, *label, egui::FontId::proportional(12.0), ink.text);
            let stroke = if on {
                Stroke::new(2.0, ink.accent)
            } else if response.hovered() {
                Stroke::new(1.0, ink.muted)
            } else {
                Stroke::new(1.0, ink.border)
            };
            p.rect_stroke(rect, ink.radius, stroke, egui::StrokeKind::Inside);
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, *label));
            if response.clicked() {
                picked = Some(*id);
            }
        }
        ui.add_space(gap);
    }
    if let Some(id) = picked {
        let _ = app.run("ui.palette", json!({"value": id}));
    }
}

/// Font, size, paper and units of new documents.
fn documents(app: &mut WordApp, ui: &mut Ui) {
    let prefs = app.session.prefs.clone();
    egui::Grid::new("sedge.setup.documents").num_columns(2).spacing(vec2(16.0, 10.0)).show(ui, |ui| {
        ui.label(tl!("Font"));
        let mut font = prefs.default_font.clone().unwrap_or_else(|| quill_doc::styles::BODY_FONT.to_string());
        let picked = super::capped(ui, 300.0, |ui| super::library::narrow_font_box(ui, app, tl!("Default font"), &mut font));
        if let Some(f) = picked {
            let _ = app.run("ui.defaults", json!({"font": f}));
        }
        ui.end_row();

        ui.label(tl!("Size"));
        let sizes = ["9", "10", "10.5", "11", "12", "13", "14", "16", "18"];
        let entries: Vec<Entry<String>> = sizes.iter().map(|s| Entry::new(s.to_string(), s.to_string())).collect();
        let mut size = prefs.default_size.map_or_else(|| "12".to_string(), |s| if s.fract() == 0.0 { format!("{s:.0}") } else { s.to_string() });
        let before = size.clone();
        super::capped(ui, 120.0, |ui| craft::ui::pickers::ComboBox::new(tl!("Default size").to_string(), Bind::bound(&mut size), &entries).show(ui));
        if size != before
            && let Ok(v) = size.parse::<f64>()
        {
            let _ = app.run("ui.defaults", json!({"size": v}));
        }
        ui.end_row();

        ui.label(tl!("Paper"));
        let follow = tl!("Follow my region").to_string();
        let mut entries: Vec<Entry<String>> = vec![Entry::new(follow.clone(), follow.clone())];
        entries.extend(quill_geom::PAPER_SIZES.iter().take(6).map(|(n, _, _)| Entry::new(n.to_string(), n.to_string())));
        let mut paper = prefs.default_paper.clone().unwrap_or_else(|| follow.clone());
        let before = paper.clone();
        super::capped(ui, 220.0, |ui| {
            craft::ui::pickers::ComboBox::new(tl!("Default paper").to_string(), Bind::bound(&mut paper), &entries).show(ui)
        });
        if paper != before {
            let value = if paper == follow { serde_json::Value::Null } else { json!(paper) };
            let _ = app.run("ui.defaults", json!({"paper": value}));
        }
        ui.end_row();

        ui.label(tl!("Measure in"));
        let units = [("inches", tl!("Inches")), ("centimeters", tl!("Centimeters")), ("millimeters", tl!("Millimeters")), ("points", tl!("Points"))];
        let entries: Vec<Entry<String>> = units.iter().map(|(_, l)| Entry::new(l.to_string(), l.to_string())).collect();
        let now = serde_json::to_value(app.session.units()).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
        let mut shown = units.iter().find(|(k, _)| *k == now).map_or_else(|| tl!("Inches").to_string(), |(_, l)| l.to_string());
        let before = shown.clone();
        super::capped(ui, 220.0, |ui| craft::ui::pickers::ComboBox::new(tl!("Units").to_string(), Bind::bound(&mut shown), &entries).show(ui));
        if shown != before
            && let Some((key, _)) = units.iter().find(|(_, l)| *l == shown)
        {
            let _ = app.run("ui.defaults", json!({"units": key}));
        }
        ui.end_row();
    });
    let mut start = app.ui.start_screen;
    craft::ui::choice::Checkbox::new(Bind::bound(&mut start)).label(tl!("Show the start screen when Quill opens").to_string()).show(ui);
    if start != app.ui.start_screen {
        let _ = app.run("ui.startScreen", json!({"value": start}));
    }
}

/// The name and initials comments and tracked changes are signed with.
fn you(app: &mut WordApp, ui: &mut Ui) {
    super::hint(ui, tl!("Your name signs your comments and tracked changes."));
    egui::Grid::new("sedge.setup.you").num_columns(2).spacing(vec2(16.0, 10.0)).show(ui, |ui| {
        ui.label(tl!("Name"));
        let mut name = app.session.author.clone();
        super::capped(ui, 300.0, |ui| craft::ui::text::TextField::new(tl!("Name").to_string(), Bind::bound(&mut name)).show(ui));
        if name != app.session.author {
            let _ = app.run("ui.defaults", json!({"author": name}));
        }
        ui.end_row();
        ui.label(tl!("Initials"));
        let mut initials = app.session.initials.clone();
        super::capped(ui, 100.0, |ui| craft::ui::text::TextField::new(tl!("Initials").to_string(), Bind::bound(&mut initials)).show(ui));
        if initials != app.session.initials {
            let _ = app.run("ui.defaults", json!({"initials": initials}));
        }
        ui.end_row();
    });
}
