//! Quill's own window: the Sedge shell. A header bar (document name, undo, the inspector switch, Export and the
//! main menu), an icon rail with a library panel beside it, a format bar over the page, the page itself, an
//! inspector at the end and the status bar. It replaces the ribbon chrome; the page, the dialogs and every
//! command underneath are the engine's, so everything here runs through registered commands.

pub(crate) mod assistant;
mod book;
mod comments;
mod context;
mod decor;
mod format_bar;
mod header;
mod help;
mod inspector;
pub(crate) mod kit;
mod library;
pub(crate) mod local_models;
mod rail;
mod references;
mod setup;
/// The shared theme (copied from sedge-design/rust/shared.rs).
pub(crate) mod shared;
mod sheet_picker;
pub(crate) mod start;
mod templates_modal;
pub(crate) mod theme_follow;
mod theme_preview;
mod tools;

use craft::ui::contract::Bind;
use craft::ui::runtime::env::ShellRegions;
use craft::ui::shell::{AppShell, ScreenModeSet, Slot, SlotSize};

use crate::{WordApp, canvas, chrome, panes, read_aloud};

/// The library panels the rail opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Panel {
    Templates,
    /// The paragraph, page and document settings, when the user keeps them on the left (the default).
    Format,
    Blocks,
    Styles,
    Insert,
    Brand,
    /// Decorative text: headline looks.
    Decor,
    /// Tables of contents, notes, citations and the bibliography (with Zotero's tools, unless turned off), captions,
    /// the index and the table of authorities.
    References,
    /// The accessibility checker's findings.
    Accessibility,
    /// Print-ready book formatting: trim size, margins, type and chapter openings.
    Book,
    /// Pens, the eraser and ink tools.
    Draw,
    /// Proofing, speech, tracked changes, comparing and protecting.
    Review,
    /// Mail merge, envelopes and labels.
    Mailings,
    /// Views, what shows on screen, zoom and windows.
    View,
    /// The AI assistant.
    Assistant,
    /// Shown while the caret is in a table.
    Table,
    /// Shown while a picture is selected.
    Picture,
    /// Shown while a shape, text box or drawing canvas is selected.
    Shape,
    /// Shown while a chart is selected.
    Chart,
    /// Shown while a diagram is selected.
    Diagram,
    /// Shown while the caret is in an equation.
    Equation,
    /// Shown while a header or footer is being edited.
    HeaderFooter,
}

/// A block card's drag out of the library: which card, and whether it has left the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BlockDrag {
    pub(crate) index: usize,
}

impl Panel {
    pub(crate) const ALL: [Panel; 15] = [
        Panel::Assistant,
        Panel::Templates,
        Panel::Format,
        Panel::Blocks,
        Panel::Styles,
        Panel::Insert,
        Panel::Decor,
        Panel::Brand,
        Panel::References,
        Panel::Book,
        Panel::Draw,
        Panel::Review,
        Panel::Mailings,
        Panel::View,
        Panel::Accessibility,
    ];

    /// The panel's key in the settings and the automation interface.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Panel::Templates => "templates",
            Panel::Format => "format",
            Panel::Blocks => "blocks",
            Panel::Styles => "styles",
            Panel::Insert => "insert",
            Panel::Decor => "decorativeText",
            Panel::Brand => "design",
            Panel::References => "references",
            Panel::Book => "bookLayout",
            Panel::Draw => "draw",
            Panel::Review => "review",
            Panel::Mailings => "mailings",
            Panel::View => "view",
            Panel::Accessibility => "accessibility",
            Panel::Assistant => "assistant",
            Panel::Table => "table",
            Panel::Picture => "picture",
            Panel::Shape => "shape",
            Panel::Chart => "chart",
            Panel::Diagram => "diagram",
            Panel::Equation => "equation",
            Panel::HeaderFooter => "headerFooter",
        }
    }

    fn of_key(key: &str) -> Option<Panel> {
        Panel::ALL.iter().copied().find(|p| p.key() == key)
    }

    /// The panels the selection calls up, which come and go with it.
    pub(crate) fn is_context(self) -> bool {
        matches!(self, Panel::Table | Panel::Picture | Panel::Shape | Panel::Chart | Panel::Diagram | Panel::Equation | Panel::HeaderFooter)
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            Panel::Templates => tl!("Templates"),
            Panel::Format => tl!("Format"),
            Panel::Blocks => tl!("Blocks"),
            Panel::Styles => tl!("Styles"),
            Panel::Insert => tl!("Insert"),
            Panel::Brand => tl!("Design"),
            Panel::Decor => tl!("Decorative text"),
            Panel::References => tl!("References"),
            Panel::Accessibility => tl!("Accessibility"),
            Panel::Book => tl!("Book layout"),
            Panel::Draw => tl!("Draw"),
            Panel::Review => tl!("Review"),
            Panel::Mailings => tl!("Mailings"),
            Panel::View => tl!("View"),
            Panel::Assistant => tl!("Assistant"),
            Panel::Table => tl!("Table"),
            Panel::Picture => tl!("Picture"),
            Panel::Shape => tl!("Shape"),
            Panel::Chart => tl!("Chart"),
            Panel::Diagram => tl!("Diagram"),
            Panel::Equation => tl!("Equation"),
            Panel::HeaderFooter => tl!("Header and footer"),
        }
    }

    pub(crate) fn icon(self) -> &'static str {
        match self {
            Panel::Templates => "railTemplates",
            Panel::Format => "formatPanel",
            Panel::Blocks => "quickParts",
            Panel::Styles => "styles",
            Panel::Insert => "insertPanel",
            Panel::Brand => "colors",
            Panel::Decor => "railDecor",
            Panel::References => "bookmark",
            Panel::Accessibility => "accessibility",
            Panel::Book => "bookLayout",
            Panel::Draw => "draw",
            Panel::Review => "spelling",
            Panel::Mailings => "envelope",
            Panel::View => "railView",
            Panel::Assistant => "assistant",
            Panel::Table => "table",
            Panel::Picture => "picture",
            Panel::Shape => "shapes",
            Panel::Chart => "chart",
            Panel::Diagram => "smartArt",
            Panel::Equation => "equation",
            Panel::HeaderFooter => "header",
        }
    }
}

/// What the shell shows, kept per window in egui's memory: the open library panel, active drag, and comment focus.
#[derive(Clone, Debug)]
pub(crate) struct ShellState {
    pub(crate) panel: Option<Panel>,
    /// A block card being dragged toward the page, if any.
    pub(crate) block_drag: Option<BlockDrag>,
    /// The panel the rail last had open, which its expand arrow brings back.
    pub(crate) last_panel: Panel,
    /// The context panel (table or picture) the selection called for in the last frame.
    pub(crate) context: Option<Panel>,
    /// The panel open before a context panel took over, restored when the context ends.
    pub(crate) before_context: Option<Panel>,
    /// The comment whose card was pressed last: the Comments list marks it and draws a line to its text.
    pub(crate) comment: Option<u32>,
    /// An Insert tile being dragged toward the page: its group and place in the group.
    pub(crate) insert_drag: Option<(usize, usize)>,
}

impl Default for ShellState {
    fn default() -> Self {
        Self { panel: None, block_drag: None, last_panel: Panel::Blocks, context: None, before_context: None, comment: None, insert_drag: None }
    }
}

fn state_id(app: &WordApp) -> egui::Id {
    egui::Id::unique(("sedge.shell", app.windows.window_key()))
}

pub(crate) fn state(ctx: &egui::Context, app: &WordApp) -> ShellState {
    ctx.data(|d| d.get_temp::<ShellState>(state_id(app))).unwrap_or_default()
}

pub(crate) fn set_state(ctx: &egui::Context, app: &WordApp, s: ShellState) {
    ctx.data_mut(|d| d.insert_temp(state_id(app), s));
}

/// The Sedge shell is on unless `QUILL_CLASSIC_UI=1` asks for the upstream ribbon (kept for comparing behaviour).
pub(crate) fn enabled() -> bool {
    !matches!(std::env::var("QUILL_CLASSIC_UI").as_deref(), Ok("1"))
}

/// Draws the window as the Sedge shell. Mirrors `WordApp::paint_window`: a window another command swapped in
/// mid-draw returns no regions.
pub(crate) fn paint_window(app: &mut WordApp, ui: &mut egui::Ui) -> ShellRegions {
    crate::announce::expose(app, ui.ctx());
    // The shell's tooltips come up quickly, and its lists stop at their ends instead of springing back.
    ui.ctx().all_styles_mut(|style| {
        style.interaction.tooltip_delay = 0.15;
        style.spacing.scroll.kinetic.rubber_band = false;
    });
    let window = app.windows.shown();
    let stale = move |app: &WordApp| app.windows.shown() != window;
    let mode = app.screen_mode();
    let key = app.windows.window_key();
    let has_doc = app.has_document();
    // The side bar (the rail and its open panel) is on the side the user chose; comments open on the other side.
    let side_left = app.ui.format_left;
    let comments = app.session.view.comments_pane;
    crate::backstage::note_document_shown(app);
    let shell = AppShell::new(key)
        .mode_set(ScreenModeSet::Document)
        .screen_mode(Bind::given(mode))
        .window_title(app.window_title())
        .page(app.ui.backstage, crate::backstage::scope(), crate::backstage::show)
        .title_bar(header::show)
        .top(Slot::new("sedgeFormat").size(SlotSize::OptionsBar).visible(has_doc), move |ui, _cx, app: &mut WordApp| {
            if !stale(app) {
                format_bar::show(app, ui);
            }
        })
        // The rail and the library share one slot, so the window lays out again only when the library opens or
        // closes, never when it switches panels: each column has a fixed width. The comments column takes the other
        // side.
        .start(
            Slot::new(if side_left { "sedgeSide" } else { "sedgeComments" }).size(SlotSize::Content).visible(has_doc && (side_left || comments)),
            move |ui, _cx, app: &mut WordApp| {
                if !stale(app) {
                    if side_left { side_bar(app, ui, true) } else { inspector::show(app, ui) }
                }
            },
        )
        .end(
            Slot::new(if side_left { "sedgeComments" } else { "sedgeSide" }).size(SlotSize::Content).visible(has_doc && (!side_left || comments)),
            move |ui, _cx, app: &mut WordApp| {
                if !stale(app) {
                    if side_left { inspector::show(app, ui) } else { side_bar(app, ui, false) }
                }
            },
        )
        .status(true, chrome::status_bar::show)
        .body(move |ui, _cx, app: &mut WordApp| {
            if !app.has_document() || stale(app) {
                return;
            }
            panes::show(app, ui, |ui, _cx, app| {
                if app.session.md_source.is_some() {
                    crate::md_source::show(app, ui);
                } else {
                    canvas::show(app, ui);
                }
            });
            if app.session.read_aloud.open && !stale(app) {
                read_aloud::show(app, ui);
            }
        });
    let out = shell.show(ui, app);
    assistant::tick(app, ui.ctx());
    setup::show(app, ui);
    help::show(ui);
    sheet_picker::show(app, ui);
    local_models::show(app, ui);
    templates_modal::show(app, ui);
    if stale(app) {
        return ShellRegions::new(egui::Rect::NOTHING);
    }
    if out.screen_mode != mode {
        app.follow_screen_mode(out.screen_mode);
    }
    out.regions
}

/// The side bar: the rail at the window's edge and the open panel beside it, on the left or the right.
fn side_bar(app: &mut WordApp, ui: &mut egui::Ui, left: bool) {
    rail::sync_context(app, ui.ctx());
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if left {
            rail::show(app, ui, true);
            if state(ui.ctx(), app).panel.is_some() {
                library::show(app, ui, true);
            }
        } else {
            if state(ui.ctx(), app).panel.is_some() {
                library::show(app, ui, false);
            }
            rail::show(app, ui, false);
        }
    });
}

/// A fixed-width column for a side slot. Its content is clipped to the column and the column always takes exactly
/// `width`, so the `Content` slot it sits in measures the same every frame and never lays the window out again.
pub(crate) fn column(ui: &mut egui::Ui, salt: &str, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    if craft::ui::runtime::measure::active(ui.ctx()) {
        // Fixed-width columns always claim `width`; skipping their inner widgets during craft's multi-sweep
        // measuring pass avoids duplicate ScrollArea / widget ID clashes without changing the measured extent.
        let h = ui.available_height().max(1.0);
        if ui.layout().main_dir() == egui::Direction::RightToLeft || !ui.cursor().min.x.is_finite() {
            ui.allocate_space(egui::vec2(width, h));
        } else {
            let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(width, h));
            ui.advance_cursor_after_rect(rect);
        }
        return;
    }
    // A row laid out right to left (a mirrored interface) has no left edge to place the column from: the layout puts it.
    if ui.layout().main_dir() == egui::Direction::RightToLeft || !ui.cursor().min.x.is_finite() {
        let h = ui.available_height().max(1.0);
        let clip = ui.clip_rect();
        ui.push_id(("sedge.column", salt), |ui| {
            ui.allocate_ui_with_layout(egui::vec2(width, h), egui::Layout::top_down(egui::Align::Min), |child| {
                child.set_clip_rect(child.max_rect().intersect(clip));
                child.set_width(width);
                add(child);
            });
        });
        return;
    }
    let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(width, ui.available_height().max(1.0)));
    let mut child =
        ui.new_child(egui::UiBuilder::new().id_salt(("sedge.column", salt)).max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child.set_width(width);
    add(&mut child);
    ui.advance_cursor_after_rect(rect);
}

/// A section heading in the Sedge display face.
/// The heading is boxed to the room left in the panel: a craft text claims its slot's whole width, and the `Ui` it sat
/// in then offered every control under it more room than the panel has, so they ran past its edge.
pub(crate) fn heading(ui: &mut egui::Ui, text: &str) {
    let w = ui.available_width();
    heading_in(ui, text, w);
}

/// [`heading`] in a box `width` wide, for a row that keeps room after it (a panel's title and its fold arrow).
pub(crate) fn heading_in(ui: &mut egui::Ui, text: &str, width: f32) {
    use craft::ui::contract::Show as _;
    let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(width.max(1.0), 26.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    craft::ui::display::Text::new(text.to_string()).role(craft::theme::TypeRole::Heading).show(&mut child);
    let h = child.min_rect().height().max(rect.height());
    ui.advance_cursor_after_rect(egui::Rect::from_min_size(rect.min, egui::vec2(width, h)));
}

/// Muted small text under a heading, in the theme's colours. It wraps at the width of the `Ui` it is in, so a long
/// hint never widens its panel.
pub(crate) fn hint(ui: &mut egui::Ui, text: &str) {
    let muted = kit::rgb(craft::ui::runtime::env::Env::of(ui).tokens.color.text.muted);
    ui.add(egui::Label::new(egui::RichText::new(text).size(11.5).color(muted)).wrap());
}

/// The room kept free at a panel's end edge, where its scroll bar runs.
const EDGE_ROOM: f32 = 16.0;

/// A width cap for a control that would otherwise take the whole row: the control is laid out in a box exactly
/// `width` wide, and the row moves on by that width whatever the control asked for.
pub(crate) fn capped<R>(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    // Never past the visible edge of the panel, less the room its scroll bar takes: a craft widget that claimed its
    // slot's width can leave the `Ui` offering more room than the panel shows.
    let h = if ui.layout().is_horizontal() { ui.available_height() } else { ui.spacing().interact_size.y.max(28.0) };
    // A row laid out right to left (a mirrored interface) fills from its right edge: its cursor has no left edge to
    // measure from, so the box goes where the layout puts it.
    if ui.layout().main_dir() == egui::Direction::RightToLeft || !ui.cursor().min.x.is_finite() {
        let width = width.min(ui.available_width()).max(1.0);
        let layout = egui::Layout::left_to_right(egui::Align::Center).with_main_justify(true);
        return ui.allocate_ui_with_layout(egui::vec2(width, h), layout, add).inner;
    }
    let horiz = ui.layout().is_horizontal();
    let edge = if horiz { 0.0 } else { EDGE_ROOM };
    let width = width.min(ui.clip_rect().right() - edge - ui.cursor().min.x).max(1.0);
    let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(width, h));
    let layout = egui::Layout::left_to_right(egui::Align::Center).with_main_justify(true);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(layout));
    let out = add(&mut child);
    let used = child.min_rect().union(rect);
    let advance_w = if horiz { used.width().max(width) } else { width };
    ui.advance_cursor_after_rect(egui::Rect::from_min_size(rect.min, egui::vec2(advance_w, used.height())));
    out
}

/// A checkbox bound to `value`, with its label.
pub(crate) fn kit_check(ui: &mut egui::Ui, label: &str, value: &mut bool) {
    use craft::ui::contract::{Props as _, Show as _};
    craft::ui::choice::Checkbox::new(Bind::bound(value)).label(label.to_string()).show(ui);
}

/// Whether `key` names a rail panel.
pub(crate) fn panel_key_known(key: &str) -> bool {
    Panel::of_key(key).is_some()
}

/// Every rail panel's key, in the usual order.
pub(crate) fn panel_keys() -> Vec<&'static str> {
    Panel::ALL.iter().map(|p| p.key()).collect()
}

/// The rail's panels in the user's order: the ones they placed, then the rest in the usual order.
pub(crate) fn rail_panels(prefs: &crate::prefs::Prefs) -> Vec<Panel> {
    let mut out: Vec<Panel> = prefs.rail_order.iter().filter_map(|k| Panel::of_key(k)).collect();
    out.dedup();
    for p in Panel::ALL {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// [`rail_panels`] as keys.
pub(crate) fn rail_order(prefs: &crate::prefs::Prefs) -> Vec<&'static str> {
    rail_panels(prefs).iter().map(|p| p.key()).collect()
}

/// The Preferences row that arranges the rail: each panel with a box that shows or hides its button, and arrows that
/// move it up or down.
pub(crate) fn rail_settings(app: &mut WordApp, ui: &mut egui::Ui) {
    use craft::ui::contract::{Props as _, Show as _};
    let order = rail_panels(&app.ui);
    let mut moved: Option<(usize, isize)> = None;
    let mut toggled: Option<(Panel, bool)> = None;
    for (i, p) in order.iter().enumerate() {
        // The arrows first, then the panel's icon and its name with the box that shows or hides it, so every row
        // reads as the panel it moves.
        ui.horizontal(|ui| {
            let up = craft::ui::buttons::IconButton::new(crate::icons::id("chevronUp"))
                .label(crate::i18n::fmt(tl!("Move {panel} up"), &[("panel", p.title())]))
                .tooltip(tl!("Move up").to_string())
                .enabled(i > 0)
                .show(ui);
            if up.response.clicked() {
                moved = Some((i, -1));
            }
            let down = craft::ui::buttons::IconButton::new(crate::icons::id("chevronDown"))
                .label(crate::i18n::fmt(tl!("Move {panel} down"), &[("panel", p.title())]))
                .tooltip(tl!("Move down").to_string())
                .enabled(i + 1 < order.len())
                .show(ui);
            if down.response.clicked() {
                moved = Some((i, 1));
            }
            ui.add_space(6.0);
            craft::ui::display::Icon::new(crate::icons::id(p.icon()).into()).show(ui);
            ui.add_space(4.0);
            let shown = !app.ui.rail_hidden.iter().any(|k| k == p.key());
            let mut on = shown;
            craft::ui::choice::Checkbox::new(Bind::bound(&mut on)).label(p.title().to_string()).show(ui);
            ui.add_space(4.0);
            let _ = craft::ui::display::Text::new(p.title()).show(ui);
            if on != shown {
                toggled = Some((*p, on));
            }
        });
    }
    if craft::ui::buttons::Button::new(tl!("Back to the usual order").to_string()).show(ui).response.clicked() {
        let _ = app.run("ui.railLayout", serde_json::json!({"order": [], "hidden": []}));
    }
    if let Some((i, d)) = moved {
        let mut keys: Vec<&str> = order.iter().map(|p| p.key()).collect();
        let j = (i as isize + d) as usize;
        if j < keys.len() {
            keys.swap(i, j);
            let _ = app.run("ui.railLayout", serde_json::json!({ "order": keys }));
        }
    }
    if let Some((p, on)) = toggled {
        let mut hidden: Vec<String> = app.ui.rail_hidden.iter().filter(|k| *k != p.key()).cloned().collect();
        if !on {
            hidden.push(p.key().to_string());
        }
        let _ = app.run("ui.railLayout", serde_json::json!({ "hidden": hidden }));
    }
}
