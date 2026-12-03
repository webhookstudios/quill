//! The Decorative text panel: sixteen looks for headline text, each shown on a white card as it will look. A press adds
//! the text at the cursor with that look (`insert.wordArt`), or, with decorative text selected, restyles it
//! (`wordArt.style` and `wordArt.transform`).

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui, vec2};
use quill_doc::Rgb;
use quill_doc::wordart::{TextFill, art_style};
use serde_json::json;

use crate::WordApp;

/// A look: its name, its text style and its shape (a preset text warp, or none).
struct Look {
    name: &'static str,
    style: &'static str,
    warp: Option<&'static str>,
}

const LOOKS: [Look; 16] = [
    Look { name: "Solid accent", style: "solid", warp: None },
    Look { name: "Bold outline", style: "sticker", warp: None },
    Look { name: "Hollow", style: "hollow", warp: None },
    Look { name: "Gradient", style: "gradient", warp: None },
    Look { name: "Shadow", style: "shadowed", warp: None },
    Look { name: "Soft glow", style: "glowing", warp: None },
    Look { name: "Reflection", style: "reflected", warp: None },
    Look { name: "Sunset", style: "sunset", warp: None },
    Look { name: "Arch", style: "gradient", warp: Some("textArchUp") },
    Look { name: "Wave", style: "shadowed", warp: Some("textWave1") },
    Look { name: "Arch down", style: "solid", warp: Some("textArchDown") },
    Look { name: "Slant up", style: "pop", warp: Some("textSlantUp") },
    Look { name: "Slant down", style: "reflected", warp: Some("textSlantDown") },
    Look { name: "Peak", style: "sunset", warp: Some("textChevron") },
    Look { name: "Valley", style: "neon", warp: Some("textChevronInverted") },
    Look { name: "Inflate", style: "chrome", warp: Some("textInflate") },
];

fn c32(c: Rgb) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}

/// Paints `look` in `r`: the word with its fill, outline, shadow, glow and reflection, along its shape.
fn paint(ui: &Ui, r: Rect, look: &Look, theme: &[Rgb]) {
    let p = ui.painter();
    let Some(fx) = art_style(look.style, theme) else { return };
    let word = "Abc";
    let size = r.height() * 0.5;
    let font = FontId::proportional(size);
    // Where each letter sits and how it is turned: on a line, an arch or a wave.
    let n = word.chars().count();
    let spacing = size * 0.62;
    // Each letter's place, turn and size: on a line, an arch, a wave, a slant, a peak or a swell.
    let places: Vec<(Pos2, f32, f32)> = (0..n)
        .map(|i| {
            let t = i as f32 - (n as f32 - 1.0) / 2.0;
            let x = r.center().x + t * spacing;
            let y = r.center().y;
            match look.warp {
                Some("textArchUp") => (Pos2::new(x, y + (t * t) * size * 0.16 - size * 0.05), t * 0.32, 1.0),
                Some("textArchDown") => (Pos2::new(x, y - (t * t) * size * 0.16 + size * 0.05), -t * 0.32, 1.0),
                Some("textWave1") => (Pos2::new(x, y + (t * 1.6).sin() * size * 0.18), (t * 1.6).cos() * 0.25, 1.0),
                Some("textSlantUp") => (Pos2::new(x, y - t * size * 0.22), -0.2, 1.0),
                Some("textSlantDown") => (Pos2::new(x, y + t * size * 0.22), 0.2, 1.0),
                Some("textChevron") => (Pos2::new(x, y + t.abs() * size * 0.3 - size * 0.1), t.signum() * 0.25, 1.0),
                Some("textChevronInverted") => (Pos2::new(x, y - t.abs() * size * 0.3 + size * 0.1), -t.signum() * 0.25, 1.0),
                Some("textInflate") => (Pos2::new(x, y), 0.0, 1.25 - t.abs() * 0.3),
                _ => (Pos2::new(x, y), 0.0, 1.0),
            }
        })
        .collect();
    let letter = |i: usize, dx: f32, dy: f32, c: Color32, clip: Option<Rect>| {
        let ch = word.chars().nth(i).unwrap_or(' ').to_string();
        let (at, angle, scale) = places[i];
        let galley = p.layout_no_wrap(ch, FontId::proportional(font.size * scale), c);
        let half = galley.size() / 2.0;
        // Turned about the letter's centre.
        let (s, co) = angle.sin_cos();
        let corner = at + vec2(dx, dy) - vec2(half.x * co - half.y * s, half.x * s + half.y * co);
        let shape = egui::epaint::TextShape::new(corner, galley, c).with_angle(angle);
        match clip {
            Some(clip) => {
                p.with_clip_rect(clip).add(shape);
            }
            None => {
                p.add(shape);
            }
        }
    };
    let each = |dx: f32, dy: f32, c: Color32, clip: Option<Rect>| (0..n).for_each(|i| letter(i, dx, dy, c, clip));
    if let Some(g) = fx.glow {
        let c = c32(g.color).gamma_multiply(0.3);
        for (dx, dy) in [(-2.5, 0.0), (2.5, 0.0), (0.0, -2.5), (0.0, 2.5), (-1.8, -1.8), (1.8, 1.8), (-1.8, 1.8), (1.8, -1.8)] {
            each(dx, dy, c, None);
        }
    }
    if fx.shadow.is_some() {
        each(2.0, 2.0, Color32::from_black_alpha(90), None);
    }
    if fx.reflection.is_some() {
        // A faint upside-down echo under the word, cut to its top part.
        let below = Rect::from_min_max(Pos2::new(r.left(), r.center().y + size * 0.55), r.max);
        each(0.0, size * 0.75, Color32::from_black_alpha(28), Some(below));
    }
    let ink = Color32::from_gray(40);
    if let Some(o) = fx.outline.and_then(|o| o.color) {
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            each(dx, dy, c32(o), None);
        }
    }
    match &fx.fill {
        Some(TextFill::None) => each(0.0, 0.0, Color32::WHITE, None),
        Some(f) => {
            each(0.0, 0.0, f.main_color().map_or(ink, c32), None);
            if let TextFill::Gradient { stops, .. } = f
                && let Some(first) = stops.first()
            {
                let top = Rect::from_min_max(r.min, Pos2::new(r.max.x, r.center().y));
                each(0.0, 0.0, c32(first.color), Some(top));
            }
        }
        None => each(0.0, 0.0, ink, None),
    }
}

pub(crate) fn panel(app: &mut WordApp, ui: &mut Ui) {
    // Decorative text selected as a box, or its words highlighted inside it (as right after adding it).
    let in_box = match app.session.sel.focus.story {
        quill_doc::StoryRef::Part(id) => app.session.doc.parts.get(&id).is_some_and(|p| p.kind == quill_doc::PartKind::TextBox),
        _ => false,
    };
    let selected = in_box || quill_engine::cmd::wordart::box_story(&app.session).is_some();
    super::hint(
        ui,
        if selected { tl!("Click a look to restyle the selected text.") } else { tl!("Click a look to add it at the cursor, then type your words.") },
    );
    ui.add_space(6.0);
    let k = super::kit::ink(ui);
    let theme = app.session.doc.settings.theme_colors.clone();
    let (cols, gap, h) = (2, 8.0, 92.0);
    let w = ((ui.available_width() - gap) / cols as f32).floor();
    let mut picked = None;
    for (r, row) in LOOKS.chunks(cols).enumerate() {
        let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        for (c, look) in row.iter().enumerate() {
            let rect = Rect::from_min_size(line.min + vec2(c as f32 * (w + gap), 0.0), vec2(w, h));
            let response = ui.allocate_rect(rect, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let paper = Rect::from_min_max(rect.min + vec2(4.0, 4.0), Pos2::new(rect.max.x - 4.0, rect.max.y - 24.0));
            ui.painter().rect_filled(rect, k.radius, if response.hovered() { k.hover } else { k.fill });
            ui.painter().rect_stroke(rect, k.radius, Stroke::new(1.0, if response.hovered() { k.muted } else { k.border }), egui::StrokeKind::Inside);
            ui.painter().rect_filled(paper, 4.0, Color32::WHITE);
            paint(ui, paper, look, &theme);
            ui.painter().text(
                Pos2::new(rect.center().x, rect.max.y - 12.0),
                Align2::CENTER_CENTER,
                tl!(look.name),
                FontId::proportional(11.5),
                k.text,
            );
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!(look.name)));
            if response.clicked() {
                picked = Some(r * cols + c);
            }
        }
        ui.add_space(gap);
    }
    colours(app, ui, selected);
    if let Some(look) = picked.and_then(|i| LOOKS.get(i)) {
        let warp = look.warp.unwrap_or("none");
        if selected {
            super::library::run_steps(app, &[("wordArt.style", json!({"style": look.style})), ("wordArt.transform", json!({"preset": warp}))]);
        } else {
            // On its own lines, pushing the text above and below it aside, rather than over the words.
            let mut params = json!({"text": tl!("Your words"), "style": look.style, "wrap": "topAndBottom"});
            if let Some(w) = look.warp {
                params["transform"] = json!(w);
            }
            super::library::run_steps(app, &[("insert.wordArt", params)]);
            // The words are selected: the page takes the keyboard so typing replaces them at once.
            app.canvas.focus_page(ui.ctx());
        }
    }
}

/// A row of colour dots; the pressed one's `RRGGBB`.
pub(crate) fn swatch_row(ui: &mut Ui, enabled: bool) -> Option<&'static str> {
    let k = super::kit::ink(ui);
    let (cols, gap, side) = (6, 8.0, 26.0);
    let mut picked = None;
    for row in super::library::ACCENTS.chunks(cols) {
        let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), side), Sense::hover());
        for (i, (hex, name)) in row.iter().enumerate() {
            let Some(c) = crate::colors::parse(hex) else { continue };
            let rect = Rect::from_min_size(line.min + vec2(i as f32 * (side + gap), 0.0), vec2(side, side));
            let sense = if enabled { Sense::click() } else { Sense::hover() };
            let response = ui.allocate_rect(rect, sense).on_hover_text(tl!(name));
            let fill = if enabled { c32(c) } else { c32(c).gamma_multiply(0.35) };
            ui.painter().circle_filled(rect.center(), side / 2.0 - 3.0, fill);
            if enabled && response.hovered() {
                ui.painter().circle_stroke(rect.center(), side / 2.0 - 0.5, Stroke::new(1.0, k.muted));
            }
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tl!(name)));
            if response.clicked() {
                picked = Some(*hex);
            }
        }
        ui.add_space(gap);
    }
    picked
}

/// A color typed as a hex code (`#1D665D` or `1D665D`): the field, a dot showing it, and Use. The code, without
/// `#`, once the user uses it.
pub(crate) fn own_color(ui: &mut Ui, label: &str) -> Option<String> {
    use craft::ui::contract::Show as _;
    let id = egui::Id::unique(("sedge.decor.own", label.to_string()));
    let mut text = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
    let hex = text.trim().trim_start_matches('#').to_uppercase();
    let valid = hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit());
    let mut used = None;
    ui.horizontal(|ui| {
        let (dot, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
        match crate::colors::parse(&hex).filter(|_| valid) {
            Some(c) => ui.painter().circle_filled(dot.center(), 8.0, c32(c)),
            None => ui.painter().circle_stroke(dot.center(), 7.5, Stroke::new(1.0, super::kit::ink(ui).muted)),
        };
        let field = craft::ui::text::TextField::new(label.to_string(), craft::ui::contract::Bind::bound(&mut text))
            .placeholder("#1D665D".to_string())
            .width_chars(8)
            .show(ui);
        let entered = field.response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let button = craft::ui::buttons::Button::new(tl!("Use").to_string()).show(ui);
        if valid && (entered || button.response.clicked()) {
            used = Some(hex.clone());
        }
    });
    ui.data_mut(|d| d.insert_temp(id, text));
    used
}

/// The selected decorative text's colours: its letters and its outline.
fn colours(app: &mut WordApp, ui: &mut Ui, selected: bool) {
    ui.add_space(4.0);
    super::heading(ui, tl!("Colors"));
    if !selected {
        super::hint(ui, tl!("Select decorative text on the page to change its colors."));
    }
    super::kit::caption(ui, tl!("Letters"));
    if let Some(hex) = swatch_row(ui, selected) {
        // The look's effect stays: a gradient is shaded in the new colour, hollow letters are outlined in it.
        super::library::run_steps(app, &[("wordArt.textFill", json!({"fill": hex, "keep": true}))]);
    }
    if selected {
        if let Some(hex) = own_color(ui, tl!("Your own letter color")) {
            super::library::run_steps(app, &[("wordArt.textFill", json!({"fill": hex, "keep": true}))]);
        }
        if super::kit::row_plain(ui, "colors", tl!("Pick any letter color…")).clicked() {
            let target = crate::colors::Target::at("wordArt.textFill", json!({"fill": null, "keep": true}), "/fill");
            crate::colors::open_for(app, &target, None, craft::color_ui::ui::ColorPickerTab::Custom);
        }
    }
    super::kit::caption(ui, tl!("Outline"));
    if let Some(hex) = swatch_row(ui, selected) {
        super::library::run_steps(app, &[("wordArt.textOutline", json!({"color": hex, "width": 1.0}))]);
    }
    if selected {
        if let Some(hex) = own_color(ui, tl!("Your own outline color")) {
            super::library::run_steps(app, &[("wordArt.textOutline", json!({"color": hex, "width": 1.0}))]);
        }
        if super::kit::row_plain(ui, "colors", tl!("Pick any outline color…")).clicked() {
            let target = crate::colors::Target::at("wordArt.textOutline", json!({"color": null, "width": 1.0}), "/color");
            crate::colors::open_for(app, &target, None, craft::color_ui::ui::ColorPickerTab::Custom);
        }
        if super::kit::row_plain(ui, "highlightNoColor", tl!("No outline")).clicked() {
            super::library::run_steps(app, &[("wordArt.textOutline", json!({"outline": "none"}))]);
        }
    }
    ui.add_space(8.0);
}
