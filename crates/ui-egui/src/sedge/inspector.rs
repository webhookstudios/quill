//! The Format panel at the end of the window: settings for the paragraph with the cursor, the page and the
//! document, as short sections of buttons that run commands, and the document's live facts on a card.

use craft::keymap::CommandRef;
use craft::ui::contract::{Bind, Entry, Props as _, Show as _};
use craft::ui::pickers::ComboBox;
use egui::Ui;
use serde_json::json;

use crate::WordApp;

const WIDTH: f32 = 248.0;

/// A spacing multiple or length without a trailing ".0".
fn fmt_multiple(x: f32) -> String {
    // f32 carries 1.15 as 1.1499999…: round to hundredths before printing.
    let x = (f64::from(x) * 100.0).round() / 100.0;
    if x.fract() == 0.0 { format!("{x:.0}") } else { format!("{x}") }
}

fn label(ui: &mut Ui, text: &str) {
    super::kit::caption(ui, text);
}

/// A checkbox that runs `id` with `{"value": on}` when it changes.
pub(crate) fn check(app: &mut WordApp, ui: &mut Ui, text: &str, on: bool, id: &str) {
    let out = craft::ui::choice::Checkbox::new(Bind::given(on)).label(tl!(text).to_string()).show(ui);
    crate::undo_marks::apply_edits(app, out.events, |app, v: bool| {
        if v != on {
            let _ = app.run(id, json!({}));
        }
    });
}

/// A combo box of presets that also takes a typed value: the picked or typed text is handed to `commit`,
/// which maps it to a command run.
fn combo(app: &mut WordApp, ui: &mut Ui, label: &str, current: String, entries: &[Entry<String>], commit: impl FnOnce(&mut WordApp, &str)) {
    let mut shown = current;
    let width = ui.available_width();
    let out = super::capped(ui, width, |ui| ComboBox::new(label.to_string(), Bind::bound(&mut shown), entries).show(ui));
    if let Some(v) = out.edit.events.committed() {
        commit(app, v.trim());
    }
}

fn entries(labels: &[&str]) -> Vec<Entry<String>> {
    labels.iter().map(|l| Entry::new(tl!(l).to_string(), tl!(l).to_string())).collect()
}

pub(crate) fn show(app: &mut WordApp, ui: &mut Ui) {
    if app.session.view.comments_pane {
        comments_column(app, ui);
    }
}

/// The Format panel's body, inside the library side panel: paragraph, page and document.
pub(crate) fn format_body(app: &mut WordApp, ui: &mut Ui) {
    paragraph(app, ui);
    ui.add_space(14.0);
    page(app, ui);
    ui.add_space(14.0);
    document(app, ui);
    super::tools::format_more(app, ui);
}

fn paragraph(app: &mut WordApp, ui: &mut Ui) {
    super::heading(ui, tl!("Paragraph"));
    let rp = app.session.doc.para_at(&app.session.sel.focus).map(|_| quill_engine::cmd::para::selection_para(&app.session));
    if let Some(rp) = &rp {
        let name = app.session.doc.styles.styles.iter().find(|s| s.id == rp.style).map_or(rp.style.as_str(), |s| s.name.as_str());
        super::hint(ui, &format!("{} {name}", tl!("Style:")));
    }
    label(ui, tl!("Line spacing"));
    let current = rp.as_ref().map_or_else(
        || "1".to_string(),
        |r| match r.line_spacing {
            quill_doc::props::LineSpacing::Multiple(x) => fmt_multiple(x),
            quill_doc::props::LineSpacing::AtLeast(pt) => crate::i18n::fmt(tl!("At least {pt} pt"), &[("pt", &fmt_multiple(pt))]),
            quill_doc::props::LineSpacing::Exactly(pt) => crate::i18n::fmt(tl!("Exactly {pt} pt"), &[("pt", &fmt_multiple(pt))]),
        },
    );
    combo(app, ui, tl!("Line spacing"), current, &entries(&["1", "1.15", "1.5", "2", "2.5", "3"]), |app, v| {
        if let Ok(x) = v.parse::<f64>()
            && (0.05..=132.0).contains(&x)
        {
            let _ = app.run("para.lineSpacing", json!({"value": x}));
        }
    });
    label(ui, tl!("Space between paragraphs"));
    super::kit::row(ui, "spaceBefore", tl!("Add space before"), CommandRef::new("para.addSpaceBefore"));
    super::kit::row(ui, "spaceAfter", tl!("Remove space after"), CommandRef::new("para.removeSpaceAfter"));
    label(ui, tl!("Keep together"));
    let (next, lines) = rp.as_ref().map_or((false, false), |r| (r.keep_next, r.keep_lines));
    check(app, ui, tl!("Keep with the next paragraph"), next, "para.keepNext");
    check(app, ui, tl!("Keep its lines on one page"), lines, "para.keepLines");
    ui.add_space(4.0);
    super::kit::row(ui, "paraSpacing", tl!("More paragraph settings…"), CommandRef::new("para.dialog"));
}

fn page(app: &mut WordApp, ui: &mut Ui) {
    super::heading(ui, tl!("Page"));
    label(ui, tl!("Orientation"));
    let landscape = quill_engine::cmd::page::sect(&app.session).landscape;
    let pick = super::kit::choice_cards(ui, &[tl!("Portrait"), tl!("Landscape")], Some(usize::from(landscape)), |p, r, c, i| {
        let size = if i == 0 { egui::vec2(20.0, 28.0) } else { egui::vec2(28.0, 20.0) };
        let sheet = egui::Rect::from_center_size(r.center(), size);
        p.rect_stroke(sheet, 2.0, egui::Stroke::new(1.5, c), egui::StrokeKind::Inside);
        for l in 0..3 {
            let y = sheet.top() + 6.0 + l as f32 * 5.0;
            p.line_segment([egui::pos2(sheet.left() + 4.0, y), egui::pos2(sheet.right() - 4.0, y)], egui::Stroke::new(1.0, c));
        }
    });
    if let Some(i) = pick {
        let _ = app.run("layout.orientation", json!({"value": if i == 0 { "portrait" } else { "landscape" }}));
    }
    label(ui, tl!("Margins"));
    const MARGIN_PRESETS: [(&str, &str); 5] =
        [("Normal", "normal"), ("Narrow", "narrow"), ("Moderate", "moderate"), ("Wide", "wide"), ("Mirrored", "mirrored")];
    let custom_margins = tl!("Custom Margins…").to_string();
    let current = match quill_engine::cmd::page::margins_preset_at(&app.session) {
        Some(id) => MARGIN_PRESETS.iter().find(|(_, k)| *k == id).map_or_else(|| tl!("Custom").to_string(), |(l, _)| tl!(l).to_string()),
        None => tl!("Custom").to_string(),
    };
    let mut margin_entries = entries(&MARGIN_PRESETS.map(|(l, _)| l));
    margin_entries.push(Entry::new(custom_margins.clone(), custom_margins.clone()));
    combo(app, ui, tl!("Margins"), current, &margin_entries, |app, v| {
        if v == custom_margins {
            let _ = app.run("ui.dialog", json!({"name": "pageSetup"}));
        } else if let Some((_, k)) = MARGIN_PRESETS.iter().find(|(l, _)| tl!(l) == v) {
            let _ = app.run("layout.margins", json!({"preset": k}));
        }
    });
    label(ui, tl!("Size"));
    let sect = quill_engine::cmd::page::sect(&app.session);
    let current = quill_geom::paper_name(sect.page_w, sect.page_h).unwrap_or("Custom").to_string();
    let more_sizes = tl!("More Sizes…").to_string();
    let mut size_entries: Vec<Entry<String>> = quill_geom::PAPER_SIZES.iter().map(|(n, _, _)| Entry::new(n.to_string(), n.to_string())).collect();
    size_entries.push(Entry::new(more_sizes.clone(), more_sizes.clone()));
    combo(app, ui, tl!("Size"), current, &size_entries, |app, v| {
        if v == more_sizes {
            let _ = app.run("ui.dialog", json!({"name": "pageSetup"}));
        } else if quill_geom::paper_by_name(v).is_some() {
            let _ = app.run("layout.size", json!({"name": v}));
        }
    });
    label(ui, tl!("Columns"));
    const COLUMN_PRESETS: [(&str, &str); 5] = [("One", "one"), ("Two", "two"), ("Three", "three"), ("Left", "left"), ("Right", "right")];
    let column_params = |k: &str| match k {
        "one" => json!({"count": 1}),
        "two" => json!({"count": 2}),
        "three" => json!({"count": 3}),
        other => json!({"preset": other}),
    };
    let more_columns = tl!("More Columns…").to_string();
    let current = match quill_engine::cmd::page::columns_preset_at(&app.session) {
        Some(id) => COLUMN_PRESETS.iter().find(|(_, k)| *k == id).map_or_else(|| tl!("Custom").to_string(), |(l, _)| tl!(l).to_string()),
        None => tl!("Custom").to_string(),
    };
    let mut column_entries = entries(&COLUMN_PRESETS.map(|(l, _)| l));
    column_entries.push(Entry::new(more_columns.clone(), more_columns.clone()));
    combo(app, ui, tl!("Columns"), current, &column_entries, |app, v| {
        if v == more_columns {
            let _ = app.run("ui.dialog", json!({"name": "columns"}));
        } else if let Some((_, k)) = COLUMN_PRESETS.iter().find(|(l, _)| tl!(l) == v) {
            let _ = app.run("layout.columns", column_params(k));
        } else if let Ok(n) = v.parse::<u32>()
            && (1..=12).contains(&n)
        {
            let _ = app.run("layout.columns", json!({"count": n}));
        }
    });
}

fn document(app: &mut WordApp, ui: &mut Ui) {
    use craft::ui::contract::{ShowContainer as _, Trigger};
    use craft::ui::menu::Menu;

    super::heading(ui, tl!("Document"));
    ui.add_space(4.0);
    // The live facts of the document on a card, every row at the same inset: a click on the words opens Word
    // Count, one on the language the proofing-language menu, as the status bar's items do.
    let counts = app.cached_status_counts();
    let words = crate::chrome::status_count_text(crate::StatusCount::Words, counts.words, None);
    let pages = crate::i18n::fmt(tl!("{pages} pages"), &[("pages", &app.session.layout().pages.len().to_string())]);
    let language = crate::ribbon::caret_language(app);
    let k = super::kit::ink(ui);
    egui::Frame::new().fill(k.fill).stroke(egui::Stroke::new(1.0, k.border)).corner_radius(k.radius).inner_margin(egui::Margin::same(4)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            if super::kit::info_row(ui, "wordCount", &words, true).clicked() {
                let _ = app.run("ui.dialog", json!({"name": "wordCount"}));
            }
            super::kit::info_row(ui, "multiplePages", &pages, false);
            let opener = super::kit::info_row(ui, "language", &language, true);
            let menu =
                Menu::new(tl!("Language").to_string()).opened_by(&opener, Trigger::Click).show(ui, |ui, _| crate::ribbon::language_menu(ui, app));
            use craft::ui::runtime::overlay::CloseReason;
            if matches!(menu.closed, Some(CloseReason::Outside | CloseReason::Escape)) {
                app.canvas.focus_page_after_menu(ui.ctx(), opener.id);
            }
        },
    );
    ui.add_space(6.0);
    super::kit::row(ui, "properties", tl!("Properties…"), CommandRef::new("file.properties"));
}

/// The column while comments are shown: the Comments list in place of the Format panel, so the page keeps its width.
fn comments_column(app: &mut WordApp, ui: &mut Ui) {
    let accent = super::kit::ink(ui).accent;
    let mut marked = None;
    super::column(ui, "inspector.comments", WIDTH, |ui| {
        ui.add_space(8.0);
        if super::kit::panel_header(ui, tl!("Comments"), "close", tl!("Close comments")) {
            let _ = app.run("view.commentsPane", serde_json::json!({"value": false}));
            return;
        }
        ui.add_space(2.0);
        egui::ScrollArea::vertical().id_salt("sedge.comments").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.set_width(WIDTH - 12.0 - 16.0);
                    marked = super::comments::list(app, ui).filter(|(card, _)| ui.clip_rect().intersects(*card));
                });
            });
        });
    });
    if let Some((card, text)) = marked {
        super::comments::paint_line(ui, card, text, accent);
    }
}

/// Under Track changes while it is on: Review changes, which opens the tools to step through the tracked changes
/// and accept or reject them one by one or all at once.
pub(crate) fn review_changes(app: &mut WordApp, ui: &mut Ui) {
    use craft::keymap::CommandRef;
    let open_key = egui::Id::unique("sedge.reviewChanges.open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_key)).unwrap_or(false);
    let count = app.session.run("review.changes", &serde_json::json!({})).ok().and_then(|v| v.as_array().map(Vec::len)).unwrap_or(0);
    let label = if count == 0 {
        tl!("Review changes").to_string()
    } else {
        crate::i18n::fmt(tl!("Review changes ({count})"), &[("count", &count.to_string())])
    };
    if super::kit::row_plain(ui, if open { "chevronDown" } else { "chevronRight" }, &label).clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_key, open));
    }
    if !open {
        return;
    }
    if count == 0 {
        super::hint(ui, tl!("No tracked changes yet. Edits you make now are marked for review."));
        return;
    }
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        for (icon, tip, id) in [
            ("prevChange", "Previous change", "review.previousChange"),
            ("nextChange", "Next change", "review.nextChange"),
            ("accept", "Accept this change", "review.accept"),
            ("reject", "Reject this change", "review.reject"),
        ] {
            craft::ui::buttons::IconButton::command(crate::icons::id(icon), CommandRef::new(id))
                .label(tl!(tip).to_string())
                .tooltip(tl!(tip).to_string())
                .show(ui);
        }
    });
    super::kit::row(ui, "accept", tl!("Accept all changes"), CommandRef::new("review.acceptAll"));
    super::kit::row(ui, "reject", tl!("Reject all changes"), CommandRef::new("review.rejectAll"));
}

/// The accessibility checker's findings, and with the Assistant set up, a review and a fix by it.
pub(crate) fn accessibility(app: &mut WordApp, ui: &mut Ui) {
    super::hint(
        ui,
        tl!("Things that make the document harder to read with a screen reader or for people with low vision. Click a finding to go to it."),
    );
    ui.add_space(6.0);
    findings(app, ui);
    ui.add_space(10.0);
    if super::assistant::ready(app) {
        super::heading(ui, tl!("With the Assistant"));
        let review = super::kit::row_plain(ui, "assistant", tl!("Review accessibility"));
        let fix = super::kit::row_plain(ui, "assistant", tl!("Fix accessibility problems"));
        let ask = if review.clicked() {
            Some(
                "Review this document for accessibility. Check it, then explain each problem in plain words and how it could be fixed. Don't change anything yet.",
            )
        } else if fix.clicked() {
            Some("Fix this document's accessibility problems. Check it, then propose the fixes, explaining each one first.")
        } else {
            None
        };
        if let Some(text) = ask {
            let mut st = super::state(ui.ctx(), app);
            st.panel = Some(super::Panel::Assistant);
            super::set_state(ui.ctx(), app, st);
            super::assistant::ask(app, ui.ctx(), text.to_string());
        }
    } else {
        super::hint(ui, tl!("Set up the Assistant to have Claude explain and fix these for you."));
    }
}

/// The checker's findings as cards that wrap to the column: what is wrong, how to fix it, a fix button when the
/// checker has one; a press on a card goes to the place it is about.
fn findings(app: &mut WordApp, ui: &mut Ui) {
    let k = super::kit::ink(ui);
    let issues: Vec<serde_json::Value> = app.session.accessibility_findings().to_vec();
    if issues.is_empty() {
        super::kit::info_row(ui, "check", tl!("No accessibility issues found."), false);
        return;
    }
    let (errors, warnings) = issues.iter().fold((0, 0), |(e, w), i| match i["kind"].as_str() {
        Some("error") => (e + 1, w),
        Some("warning") => (e, w + 1),
        _ => (e, w),
    });
    let count = |n: usize, one: &str, many: &str| if n == 1 { tl!(one).to_string() } else { crate::i18n::fmt(tl!(many), &[("n", &n.to_string())]) };
    let line = format!("{}, {}", count(errors, "1 error", "{n} errors"), count(warnings, "1 warning", "{n} warnings"));
    ui.label(egui::RichText::new(line).size(12.0).color(k.muted));
    ui.add_space(4.0);
    let ctx = ui.ctx().clone();
    let mut go = None;
    let mut act = None;
    for (i, issue) in issues.iter().enumerate() {
        let color = match issue["kind"].as_str() {
            Some("error") => egui::Color32::from_rgb(0xC0, 0x39, 0x2B),
            Some("warning") => egui::Color32::from_rgb(0xC9, 0x8A, 0x1E),
            _ => k.muted,
        };
        let shown = egui::Frame::new()
            .fill(k.fill)
            .stroke(egui::Stroke::new(1.0, k.border))
            .corner_radius(k.radius)
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    let (dot, _) = ui.allocate_exact_size(egui::vec2(10.0, 16.0), egui::Sense::hover());
                    ui.painter().circle_filled(dot.center(), 4.0, color);
                    ui.vertical(|ui| {
                        ui.add(egui::Label::new(egui::RichText::new(issue["issue"].as_str().unwrap_or("")).size(12.5).color(k.text)).wrap());
                        if let Some(fix) = issue["fix"].as_str() {
                            ui.add(egui::Label::new(egui::RichText::new(fix).size(11.5).color(k.muted)).wrap());
                        }
                        if let Some(label) = issue.get("action").filter(|a| a.is_object()).and_then(|a| a["label"].as_str())
                            && craft::ui::buttons::Button::new(tl!(label).to_string()).show(ui).response.clicked()
                        {
                            act = Some(i);
                        }
                    });
                });
            });
        let pressed = ui.input(|inp| inp.pointer.primary_clicked() && inp.pointer.interact_pos().is_some_and(|p| shown.response.rect.contains(p)));
        if pressed && act.is_none() {
            go = Some(i);
        }
        ui.add_space(6.0);
    }
    if let Some(i) = act.or(go)
        && let Some(issue) = issues.get(i)
    {
        crate::a11y_pane::go_to(app, &ctx, issue);
        if act.is_some()
            && let Some(action) = issue.get("action").filter(|a| a.is_object())
            && let Some(cmd) = action["command"].as_str()
        {
            let _ = app.run(cmd, action.get("params").cloned().unwrap_or_else(|| serde_json::json!({})));
        }
    }
}
