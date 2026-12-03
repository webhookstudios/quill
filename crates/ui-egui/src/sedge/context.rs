//! The panels the selection calls up in the library: Table while the caret is in a table, Picture while a picture
//! is selected. Each runs the same registered commands as the classic table and picture tabs.

use craft::keymap::CommandRef;
use craft::ui::choice::Checkbox;
use craft::ui::contract::{Bind, Props as _, Show as _, ShowContainer as _, Trigger};
use craft::ui::menu::{Menu, MenuItem};
use egui::Ui;
use serde_json::{Value, json};

use crate::WordApp;
use crate::colors::{Remember, Target};
use crate::undo_marks::apply_edits;

fn run(app: &mut WordApp, id: &str, params: Value) {
    if let Err(e) = app.run(id, params) {
        app.status(format!("{id}: {e}"));
    }
}

/// A row that opens a menu of commands.
fn menu_row(ui: &mut Ui, icon: &'static str, label: &str, items: &[(&str, &str, Value)]) {
    let opener = super::kit::row_plain(ui, icon, label);
    Menu::new(label.to_string()).opened_by(&opener, Trigger::Click).show(ui, |ui, _| {
        for (text, id, params) in items {
            MenuItem::command(CommandRef::with_params(*id, params.clone())).label(tl!(text).to_string()).show(ui);
        }
    });
}

/// Table: its style, which parts the style marks, rows and columns, cells, borders and shading.
pub(crate) fn table(app: &mut WordApp, ui: &mut Ui) {
    use craft::ui::display::{Picture, PictureSize};
    use craft::ui::runtime::env::Env;

    let story = app.session.sel.focus.story;
    let Some((tp, _, _)) = app.session.sel.focus.path.cell() else {
        super::hint(ui, tl!("Put the cursor in a table to change it here."));
        return;
    };
    let (look, current) = match app.session.doc.table(story, &tp) {
        Some(t) => (t.props.look, t.props.style.clone()),
        None => return,
    };

    super::kit::caption(ui, tl!("Style"));
    let mode = Env::of(ui).view().mode();
    let ppp = ui.ctx().pixels_per_point();
    let revision = crate::previews::style_revision(app, mode);
    let mut ids: Vec<(bool, String, String)> = app
        .session
        .doc
        .styles
        .styles
        .iter()
        .filter(|s| s.kind == quill_doc::StyleKind::Table && !s.hidden)
        .map(|s| (s.builtin, s.id.clone(), crate::i18n::style_name(s)))
        .collect();
    ids.sort_by_key(|(builtin, _, _)| *builtin);
    let k = super::kit::ink(ui);
    let cols = 3;
    let gap = 6.0;
    let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
    let h = (w * 0.72).floor();
    let mut picked = None;
    {
        let doc = &app.session.doc;
        for chunk in ids.chunks(cols) {
            let (line, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::hover());
            for (c, (_, id, name)) in chunk.iter().enumerate() {
                let rect = egui::Rect::from_min_size(egui::pos2(line.left() + c as f32 * (w + gap), line.top()), egui::vec2(w, h));
                let response = ui.allocate_rect(rect, egui::Sense::click()).on_hover_text(name.as_str());
                ui.painter().rect_filled(rect, k.radius, egui::Color32::WHITE);
                let key = crate::previews::picture_key(&("sedge.tableStyle", id, ppp.to_bits()));
                let maker = || crate::ribbon::table_style_image(doc, id, ppp, false);
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt(("sedge.tableStyle", id))
                        .max_rect(rect.shrink(4.0))
                        .layout(egui::Layout::centered_and_justified(egui::Direction::TopDown)),
                );
                Picture::new(name.clone(), key, &maker).revision(revision).extent(PictureSize::DevicePixels).show(&mut child);
                let on = current.as_deref() == Some(id.as_str());
                let stroke = if on {
                    egui::Stroke::new(2.0, k.accent)
                } else if response.hovered() {
                    egui::Stroke::new(1.5, k.muted)
                } else {
                    egui::Stroke::new(1.0, k.border)
                };
                ui.painter().rect_stroke(rect, k.radius, stroke, egui::StrokeKind::Outside);
                if response.clicked() {
                    picked = Some(id.clone());
                }
            }
            ui.add_space(gap);
        }
    }
    if let Some(style) = picked {
        run(app, "table.style", json!({"style": style}));
    }

    super::kit::caption(ui, tl!("Show"));
    for (label, key, value) in [
        ("Header row", "headerRow", look.header_row),
        ("Total row", "totalRow", look.total_row),
        ("Banded rows", "bandedRows", look.banded_rows),
        ("First column", "firstColumn", look.first_column),
        ("Last column", "lastColumn", look.last_column),
        ("Banded columns", "bandedColumns", look.banded_columns),
    ] {
        let out = Checkbox::new(Bind::given(value)).label(tl!(label).to_string()).show(ui);
        apply_edits(app, out.events, |app, v: bool| {
            let _ = app.run("table.look", json!({ key: v }));
        });
    }

    super::kit::caption(ui, tl!("Rows and columns"));
    let items: [(&'static str, &str, &str, &str); 6] = [
        ("insertAbove", tl!("Row above"), tl!("Insert a row above"), "table.insertRowAbove"),
        ("insertBelow", tl!("Row below"), tl!("Insert a row below"), "table.insertRowBelow"),
        ("merge", tl!("Merge"), tl!("Merge the selected cells"), "table.merge"),
        ("insertLeft", tl!("Column left"), tl!("Insert a column to the left"), "table.insertColumnLeft"),
        ("insertRight", tl!("Column right"), tl!("Insert a column to the right"), "table.insertColumnRight"),
        ("splitCells", tl!("Split"), tl!("Split the cell"), "table.split"),
    ];
    let tiles: Vec<(&'static str, &str, &str)> = items.iter().map(|(i, l, t, _)| (*i, *l, *t)).collect();
    if let Some(i) = super::kit::tiles(ui, 3, &tiles, |_| false) {
        run(app, items[i].3, json!({}));
    }
    menu_row(
        ui,
        "deleteTable",
        tl!("Delete…"),
        &[
            ("Delete Rows", "table.deleteRow", json!({})),
            ("Delete Columns", "table.deleteColumn", json!({})),
            ("Delete Cells", "table.deleteCells", json!({})),
            ("Delete Table", "table.deleteTable", json!({})),
        ],
    );
    super::kit::row(ui, "distributeRows", tl!("Even out row heights"), CommandRef::new("table.distributeRows"));
    super::kit::row(ui, "distributeCols", tl!("Even out column widths"), CommandRef::new("table.distributeColumns"));
    menu_row(
        ui,
        "autofit",
        tl!("Fit…"),
        &[
            ("AutoFit Contents", "table.autofit", json!({"mode": "contents"})),
            ("AutoFit Window", "table.autofit", json!({"mode": "window"})),
            ("Fixed Column Width", "table.autofit", json!({"mode": "fixed"})),
        ],
    );

    super::kit::caption(ui, tl!("Borders and fill"));
    menu_row(
        ui,
        "borders",
        tl!("Borders…"),
        &[
            ("All Borders", "table.borders", json!({"kind": "all"})),
            ("Outside Borders", "table.borders", json!({"kind": "outside"})),
            ("Inside Borders", "table.borders", json!({"kind": "inside"})),
            ("Top Border", "table.borders", json!({"kind": "top"})),
            ("Bottom Border", "table.borders", json!({"kind": "bottom"})),
            ("No Border", "table.borders", json!({"kind": "none"})),
        ],
    );
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        let _ = crate::colors::shading_split(ui, app, tl!("Shading").to_string(), Target::cmd("table.shading").remember(Remember::Shading));
        super::hint(ui, tl!("Cell fill"));
    });

    super::kit::caption(ui, tl!("More"));
    super::kit::row(ui, "repeatHeader", tl!("Repeat header row on each page"), CommandRef::new("table.repeatHeader"));
    super::kit::row(ui, "sort", tl!("Sort…"), CommandRef::new("table.sort"));
    super::kit::row(ui, "toText", tl!("Convert to text…"), CommandRef::new("table.toText"));
    super::kit::row(ui, "properties", tl!("Table properties…"), CommandRef::new("table.properties"));
}

/// Picture: its frame, look, wrapping and position, size and alt text.
pub(crate) fn picture(app: &mut WordApp, ui: &mut Ui) {
    super::kit::caption(ui, tl!("Frame"));
    let frames = [tl!("Simple"), tl!("Thick"), tl!("Rounded")];
    let keys = ["simpleFrame", "thickFrame", "rounded"];
    let pick = super::kit::choice_cards(ui, &frames, None, |p, r, c, i| {
        let photo = egui::Rect::from_center_size(r.center(), egui::vec2(r.height() * 1.3, r.height() - 4.0));
        let radius = if i == 2 { 8.0 } else { 0.0 };
        p.rect_filled(photo, radius, c.gamma_multiply(0.35));
        p.rect_stroke(photo, radius, egui::Stroke::new(if i == 1 { 4.0 } else { 1.5 }, c), egui::StrokeKind::Inside);
    });
    if let Some(i) = pick {
        run(app, "picture.style", json!({"style": keys[i]}));
    }
    ui.add_space(6.0);
    let more = [tl!("Soft edge"), tl!("Shadow"), tl!("No frame")];
    let pick = super::kit::choice_cards(ui, &more, None, |p, r, c, i| {
        let photo = egui::Rect::from_center_size(r.center(), egui::vec2(r.height() * 1.3, r.height() - 6.0));
        match i {
            0 => {
                for s in 0..4 {
                    p.rect_filled(photo.shrink(s as f32 * 2.0), 4.0, c.gamma_multiply(0.12 + s as f32 * 0.08));
                }
            }
            1 => {
                p.rect_filled(photo.translate(egui::vec2(3.0, 3.0)), 0.0, c.gamma_multiply(0.25));
                p.rect_filled(photo, 0.0, c.gamma_multiply(0.45));
            }
            _ => {
                p.rect_filled(photo, 0.0, c.gamma_multiply(0.35));
            }
        }
    });
    if let Some(i) = pick {
        if i == 2 {
            run(app, "picture.reset", json!({}));
        } else {
            let style = if i == 0 { "softEdge" } else { "shadow" };
            run(app, "picture.style", json!({"style": style}));
        }
    }
    ui.add_space(6.0);
    let shaped = [tl!("Circle"), tl!("Instant photo"), tl!("Double line")];
    let pick = super::kit::choice_cards(ui, &shaped, None, |p, r, c, i| {
        let photo = egui::Rect::from_center_size(r.center(), egui::vec2(r.height() * 1.1, r.height() - 6.0));
        match i {
            0 => {
                let rad = photo.height() / 2.0;
                p.circle_filled(photo.center(), rad, c.gamma_multiply(0.35));
                p.circle_stroke(photo.center(), rad, egui::Stroke::new(1.5, c));
            }
            1 => {
                p.rect_stroke(photo, 1.0, egui::Stroke::new(1.0, c), egui::StrokeKind::Inside);
                let inner = egui::Rect::from_min_max(photo.min + egui::vec2(3.0, 3.0), egui::pos2(photo.max.x - 3.0, photo.max.y - 8.0));
                p.rect_filled(inner, 0.0, c.gamma_multiply(0.4));
            }
            _ => {
                p.rect_stroke(photo, 0.0, egui::Stroke::new(1.2, c), egui::StrokeKind::Inside);
                p.rect_stroke(photo.shrink(3.0), 0.0, egui::Stroke::new(1.2, c), egui::StrokeKind::Inside);
                p.rect_filled(photo.shrink(5.0), 0.0, c.gamma_multiply(0.35));
            }
        }
    });
    if let Some(i) = pick {
        let style = ["circle", "instant", "double"].get(i).copied().unwrap_or("circle");
        run(app, "picture.style", json!({"style": style}));
    }

    super::kit::caption(ui, tl!("Adjust"));
    menu_row(
        ui,
        "picture",
        tl!("Brightness and contrast…"),
        &[
            ("Brighter +20%", "picture.corrections", json!({"brightness": 20.0, "contrast": 0.0})),
            ("Darker −20%", "picture.corrections", json!({"brightness": -20.0, "contrast": 0.0})),
            ("More Contrast +20%", "picture.corrections", json!({"brightness": 0.0, "contrast": 20.0})),
            ("Less Contrast −20%", "picture.corrections", json!({"brightness": 0.0, "contrast": -20.0})),
            ("Sharpen", "picture.corrections", json!({"sharpen": 40.0})),
            ("Soften", "picture.corrections", json!({"sharpen": -40.0})),
        ],
    );
    menu_row(
        ui,
        "colors",
        tl!("Color…"),
        &[
            ("Full Saturation 100%", "picture.color", json!({"mode": "saturation", "saturation": 100.0})),
            ("Muted 50%", "picture.color", json!({"mode": "saturation", "saturation": 50.0})),
            ("Vivid 200%", "picture.color", json!({"mode": "saturation", "saturation": 200.0})),
            ("Grayscale", "picture.color", json!({"mode": "grayscale"})),
            ("Sepia", "picture.color", json!({"mode": "sepia"})),
            ("Washout", "picture.color", json!({"mode": "washout"})),
        ],
    );
    menu_row(
        ui,
        "shadingNoBar",
        tl!("Transparency…"),
        &[
            ("0%", "picture.transparency", json!({"percent": 0.0})),
            ("15%", "picture.transparency", json!({"percent": 15.0})),
            ("30%", "picture.transparency", json!({"percent": 30.0})),
            ("50%", "picture.transparency", json!({"percent": 50.0})),
            ("65%", "picture.transparency", json!({"percent": 65.0})),
            ("80%", "picture.transparency", json!({"percent": 80.0})),
        ],
    );
    menu_row(
        ui,
        "thickness",
        tl!("Border…"),
        &[
            ("Thin", "picture.border", json!({"width": 2})),
            ("Medium", "picture.border", json!({"width": 4})),
            ("Thick", "picture.border", json!({"width": 8})),
        ],
    );
    super::kit::row(ui, "crop", tl!("Crop"), CommandRef::new("ui.crop"));
    super::kit::row(ui, "picture", tl!("Change picture…"), CommandRef::new("ui.changePicture"));
    super::kit::row(ui, "resetGraphic", tl!("Reset picture"), CommandRef::new("picture.reset"));

    super::kit::caption(ui, tl!("Place on the page"));
    let wraps: Vec<(&str, &str, Value)> = crate::ribbon::WRAP_STYLES.iter().map(|(l, _, v)| (*l, "arrange.wrap", json!({"wrap": v}))).collect();
    menu_row(ui, "wrapText", tl!("Text wrapping…"), &wraps);
    super::kit::row(ui, "position", tl!("Position…"), CommandRef::new("arrange.position"));
    super::kit::row(ui, "size", tl!("Size…"), CommandRef::new("picture.size"));

    super::kit::caption(ui, tl!("Description"));
    super::kit::row(ui, "altText", tl!("Alt text…"), CommandRef::with_params("view.altTextPane", json!({"value": true})));
}
