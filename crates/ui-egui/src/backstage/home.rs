//! File › Home and File › Open: the greeting with templates and recent documents, and the Open
//! page's Browse buttons over the same recent list.

use craft::ui::buttons::Button;
use craft::ui::contract::{Bind, Props as _, Show as _, clicked};
use craft::ui::shell::{RecentFile, RecentList, RecentSort, RecentView, StartAction, StartLayout, StartScreen, Template};
use egui::Ui;
use serde_json::json;

use craft::ui::primitives::{Priority, TextureState, ThumbRequest};
use craft::ui::shell::ThumbKey;

use super::{HOME_TEMPLATES, TEMPLATES, TemplateThumbs, error_line, heading, label, open_recent, thumbs};
use crate::WordApp;
use crate::sedge::start;

/// The recent documents as the framework lists them: the app's paths, each named by its file name.
fn recent_files(app: &WordApp) -> Vec<RecentFile> {
    app.ui
        .recent
        .iter()
        .map(|path| {
            let name = std::path::Path::new(path).file_name().map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned());
            RecentFile::new(path.as_str(), name)
        })
        .collect()
}

/// A template card for each of `list` (display label, `file.new` id), named in the interface language.
pub(super) fn template_cards(list: &[(&str, &str)]) -> Vec<Template> {
    list.iter().map(|(name, id)| Template::new(*id, crate::i18n::tc("template", name).to_string(), "")).collect()
}

/// Runs what the user did on a start screen or recent list. A failed open stays on the page as its
/// error (`BackstageState::open_error`); a later success clears it.
pub(crate) fn run_actions(app: &mut WordApp, ctx: &egui::Context, actions: Vec<StartAction>) {
    for action in actions {
        match action {
            StartAction::New | StartAction::MoreTemplates => app.ui.backstage_page = "new".into(),
            StartAction::Open => {
                let _ = app.run("ui.openFileDialog", json!({}));
            }
            StartAction::OpenRecent(path) => {
                let failed = open_recent(app, &path.to_string_lossy()).err();
                if failed.is_none() {
                    app.canvas.focus_page(ctx);
                }
                app.backstage_state.open_error = failed;
            }
            StartAction::RemoveRecent(path) => {
                let _ = app.run("ui.recentRemove", json!({"path": path.to_string_lossy()}));
            }
            StartAction::ClearRecent => {
                let _ = app.run("ui.recentClear", json!({}));
            }
            StartAction::UseTemplate(id) => {
                let _ = app.run("file.new", json!({"template": id}));
                app.ui.backstage = false;
                app.canvas.focus_page(ctx);
            }
            // Pins, folders and reveal are not part of File.
            _ => {}
        }
    }
}

/// Home: a greeting, Blank plus a short row of templates with a link to New, then Recent.
pub(super) fn home(ui: &mut Ui, app: &mut WordApp) {
    let ctx = ui.ctx().clone();
    let hour = quill_engine::cmd::local_now().3.0;
    let greeting = if hour < 12 {
        "Good morning"
    } else if hour < 18 {
        "Good afternoon"
    } else {
        "Good evening"
    };
    if let Some(error) = app.backstage_state.open_error.clone() {
        error_line(ui, &error);
    }
    let recent = recent_files(app);
    let cards = template_cards(&TEMPLATES[..HOME_TEMPLATES.min(TEMPLATES.len())]);
    let store = thumbs::store(&ctx);
    let source = TemplateThumbs { region: app.session.region() };
    let (mut view, mut sort) = (RecentView::List, RecentSort::Opened);
    let out = StartScreen::new(Bind::bound(&mut view), Bind::bound(&mut sort), &recent)
        .layout(StartLayout::Greeting)
        .title(label(greeting))
        .templates(&cards)
        .more_templates(label("More templates →"))
        .max_recent(app.ui.recent_shown())
        .thumbnails(&store, &source)
        .show(ui);
    run_actions(app, &ctx, out.actions);
}

/// Open: Browse for a file, then the recent documents.
pub(super) fn open(ui: &mut Ui, app: &mut WordApp) {
    let ctx = ui.ctx().clone();
    heading(ui, "Open");
    if clicked(&Button::new(label("Browse…")).id_salt("open-browse").show(ui)) {
        let _ = app.run("ui.openFileDialog", json!({}));
    }
    // Linux and the BSDs (#576): the system dialog needs a file chooser portal or zenity; when it
    // doesn't show up, Quill's own browser is always one click away.
    #[cfg(all(unix, not(target_os = "macos"), not(target_arch = "wasm32")))]
    if clicked(
        &Button::new(label("Browse in Quill…"))
            .id_salt("open-browse-own")
            .tooltip(tl!("Open a file with Quill's own browser when the system file dialog doesn't appear.").to_owned())
            .show(ui),
    ) {
        let _ = app.run("ui.fileBrowser", json!({}));
    }
    if let Some(error) = app.backstage_state.open_error.clone() {
        error_line(ui, &error);
    }
    let recent = recent_files(app);
    let store = thumbs::store(&ctx);
    let source = TemplateThumbs { region: app.session.region() };
    let out = RecentList::new(&recent)
        .max_recent(app.ui.recent_shown())
        .empty(label("Documents you open will show up here."))
        .thumbnails(&store, &source)
        .show(ui);
    run_actions(app, &ctx, out.actions);
}

/// Quill's start screen body, in Plot's look: a row of template cards (each a rounded card with the top of the
/// template's first page) under `title` with a link to all of them on New, then the recent documents in a rounded
/// box. The Sedge start page draws its own greeting above it (`crate::sedge::start`).
pub(crate) fn start_body(ui: &mut Ui, app: &mut WordApp, title: &str) {
    let ctx = ui.ctx().clone();
    if let Some(error) = app.backstage_state.open_error.clone() {
        error_line(ui, &error);
    }
    if start::section(ui, title, Some(tl!("All templates"))) {
        app.ui.backstage_page = "new".into();
    }
    let store = thumbs::store(&ctx);
    let source = TemplateThumbs { region: app.session.region() };
    let (cols, _) = start::card_fit(ui.available_width(), 160.0, 220.0);
    // The cards share the row's width when there are fewer templates than room for them.
    let cols = cols.min(TEMPLATES.len()).max(1);
    let w = ((ui.available_width() - 4.0 - start::CARD_GAP * (cols as f32 - 1.0)) / cols as f32).clamp(1.0, 240.0);
    let mut chosen = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(start::CARD_GAP, 18.0);
        for (i, (name, id)) in TEMPLATES.iter().take(cols).enumerate() {
            let caption = if i == 0 { tl!("Start from nothing") } else { tl!("Template") };
            let key = ThumbKey::Template((*id).to_string());
            let shown = crate::i18n::tc("template", name).to_string();
            let response = start::card(ui, &shown, caption, w, |painter, rect| {
                let request = ThumbRequest::for_cell(rect.width().max(rect.height()), ctx.pixels_per_point());
                match store.state(&ctx, &source, &key, &request, Priority::VISIBLE) {
                    TextureState::Ready(tex) | TextureState::Loading { stand_in: Some(tex), .. } => {
                        painter.image(tex.id, rect, tex.uv(), egui::Color32::WHITE);
                    }
                    _ => {
                        painter.rect_filled(rect, 0.0, egui::Color32::WHITE);
                    }
                }
            });
            if response.clicked() {
                chosen = Some(*id);
            }
        }
    });
    if let Some(id) = chosen {
        run_actions(app, &ctx, vec![StartAction::UseTemplate(id.into())]);
    }
    ui.add_space(30.0);
    let _ = start::section(ui, tl!("Recent"), None);
    let actions = start::recent_box(ui, &app.ui.recent, app.ui.recent_shown());
    run_actions(app, &ctx, actions);
}
