//! Quill's own window: the Sedge shell. A header bar (document name, undo, the inspector switch, Export and the
//! main menu), an icon rail with a library panel beside it, a format bar over the page, the page itself, an
//! inspector at the end and the status bar. It replaces the ribbon chrome; the page, the dialogs and every
//! command underneath are the engine's, so everything here runs through registered commands.

mod format_bar;
mod header;
mod inspector;
mod library;
mod rail;
pub(crate) mod start;

use craft::ui::contract::Bind;
use craft::ui::runtime::env::ShellRegions;
use craft::ui::shell::{AppShell, ScreenModeSet, Slot, SlotSize};

use crate::{WordApp, canvas, chrome, panes, read_aloud};

/// The library panels the rail opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Panel {
    Templates,
    Blocks,
    Styles,
    Insert,
    Brand,
}

/// A block card's drag out of the library: which card, and whether it has left the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BlockDrag {
    pub(crate) index: usize,
}

impl Panel {
    pub(crate) const ALL: [Panel; 5] = [Panel::Templates, Panel::Blocks, Panel::Styles, Panel::Insert, Panel::Brand];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Panel::Templates => tl!("Templates"),
            Panel::Blocks => tl!("Blocks"),
            Panel::Styles => tl!("Styles"),
            Panel::Insert => tl!("Insert"),
            Panel::Brand => tl!("Design"),
        }
    }

    pub(crate) fn icon(self) -> &'static str {
        match self {
            Panel::Templates => "documentTemplate",
            Panel::Blocks => "quickParts",
            Panel::Styles => "styles",
            Panel::Insert => "addShape",
            Panel::Brand => "colors",
        }
    }
}

/// What the shell shows, kept per window in egui's memory: the open library panel and whether the inspector is out.
#[derive(Clone, Debug)]
pub(crate) struct ShellState {
    pub(crate) panel: Option<Panel>,
    pub(crate) inspector: bool,
    /// A block card being dragged toward the page, if any.
    pub(crate) block_drag: Option<BlockDrag>,
}

impl Default for ShellState {
    fn default() -> Self {
        Self { panel: Some(Panel::Blocks), inspector: true, block_drag: None }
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
    // The shell's tooltips come up quickly.
    ui.ctx().all_styles_mut(|style| style.interaction.tooltip_delay = 0.15);
    let window = app.windows.shown();
    let stale = move |app: &WordApp| app.windows.shown() != window;
    let mode = app.screen_mode();
    let key = app.windows.window_key();
    let st = state(ui.ctx(), app);
    let has_doc = app.has_document();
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
        .start(Slot::new("sedgeRail").size(SlotSize::Content).visible(has_doc), move |ui, _cx, app: &mut WordApp| {
            if !stale(app) {
                rail::show(app, ui);
            }
        })
        .start(Slot::new("sedgeLibrary").size(SlotSize::Content).visible(has_doc && st.panel.is_some()), move |ui, _cx, app: &mut WordApp| {
            if !stale(app) {
                library::show(app, ui);
            }
        })
        .end(Slot::new("sedgeInspector").size(SlotSize::Content).visible(has_doc && st.inspector), move |ui, _cx, app: &mut WordApp| {
            if !stale(app) {
                inspector::show(app, ui);
            }
        })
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
    if stale(app) {
        return ShellRegions::new(egui::Rect::NOTHING);
    }
    if out.screen_mode != mode {
        app.follow_screen_mode(out.screen_mode);
    }
    out.regions
}

/// A fixed-width column for a side slot, so a `Content` slot gets a steady width instead of shrinking to its text.
pub(crate) fn column(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(egui::vec2(width, ui.available_height()), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_width(width);
        add(ui);
    });
}

/// A section heading in the Sedge display face.
pub(crate) fn heading(ui: &mut egui::Ui, text: &str) {
    use craft::ui::contract::Show as _;
    craft::ui::display::Text::new(text.to_string()).role(craft::theme::TypeRole::Heading).show(ui);
}

/// Muted small text under a heading, in the theme's colours.
pub(crate) fn hint(ui: &mut egui::Ui, text: &str) {
    use craft::ui::contract::Show as _;
    craft::ui::display::Text::new(text.to_string()).shade(craft::ui::display::Shade::Muted).role(craft::theme::TypeRole::Caption).show(ui);
}

/// A width cap for a control that would otherwise take the whole row.
pub(crate) fn capped<R>(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.allocate_ui(egui::vec2(width, ui.available_height()), add).inner
}

/// The display face (Young Serif) when it is registered, else the body face.
pub(crate) fn display_family() -> egui::FontFamily {
    egui::FontFamily::Name("sedge.display".into())
}

/// Registers the display family over the fonts the app already set, once per context.
pub(crate) fn install_fonts(ctx: &egui::Context) {
    let id = egui::Id::unique("sedge.fonts.installed");
    if ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(id, true));
    ctx.add_font(egui::epaint::text::FontInsert::new(
        "YoungSerif",
        egui::FontData::from_static(include_bytes!("../../../../assets/fonts/YoungSerif-Regular.ttf")),
        vec![egui::epaint::text::InsertFontFamily { family: display_family(), priority: egui::epaint::text::FontPriority::Highest }],
    ));
}
