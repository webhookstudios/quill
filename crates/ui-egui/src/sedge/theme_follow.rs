//! Quill's side of the shared theme (`super::shared`): it follows `webhookstudios/theme.json` while
//! "Apply to all apps" is on, and a theme picked here becomes the shared one.
//!
//! The follower starts with the settings store, so tests (which have none) never touch the real
//! config folder. Quill has no accent of its own: the shared accent is carried along unchanged.

use super::shared::{self, Follower};
use crate::WordApp;

/// The id other apps and Grove know Quill by.
pub(crate) const SHARED_ID: &str = "io.github.webhookstudios.Quill";

/// The follower and what Quill last showed, so a pick made here can be told from one made elsewhere.
#[derive(Default)]
pub(crate) struct ThemeFollow {
    pub(crate) follower: Option<Follower>,
    accent: String,
    shown: (String, String),
}

impl WordApp {
    /// One frame: starts the follower once there is a settings store, takes in changes other apps
    /// made, and passes on a theme or mode picked here.
    pub(crate) fn shared_theme_step(&mut self, ctx: &egui::Context) {
        // The web build has no config folder to share, and no clock thread to watch it with.
        if cfg!(target_arch = "wasm32") {
            return;
        }
        if self.theme_follow.follower.is_none() {
            if self.settings.is_none() {
                return;
            }
            let (mut theme, mut scheme, mut accent) = (self.ui.palette.clone(), self.ui.theme.code().to_string(), String::new());
            // Preferences saved before the setup window existed count as set up: an update, not a new install.
            let mut f = Follower::new(SHARED_ID, "Quill", &mut theme, &mut scheme, &mut accent, self.ui.setup_done);
            // Quill's own first-run window, which offers the themes, is its "Pick a look".
            if f.modal.take().is_some() {
                shared::mark_welcome(SHARED_ID);
            }
            if std::mem::take(&mut f.greet) {
                let text = crate::i18n::fmt(
                    crate::tl!("Using your {theme} theme · change it in the main menu › Theme"),
                    &[("theme", shared::theme_label(&theme))],
                );
                self.status_long(text);
            }
            self.theme_follow.accent = accent;
            self.theme_follow.follower = Some(f);
            self.take_shared_look(theme, scheme);
        }
        let Some(f) = self.theme_follow.follower.as_mut() else { return };
        let (mut theme, mut scheme, mut accent) = (self.ui.palette.clone(), self.ui.theme.code().to_string(), self.theme_follow.accent.clone());
        if (theme.as_str(), scheme.as_str()) != (self.theme_follow.shown.0.as_str(), self.theme_follow.shown.1.as_str()) {
            // Picked here (menu, setup window, Preferences, a script).
            f.picked(&theme, &scheme, &accent);
            self.theme_follow.shown = (theme, scheme);
            return;
        }
        if f.poll(ctx, &mut theme, &mut scheme, &mut accent) {
            self.theme_follow.accent = accent;
            self.take_shared_look(theme, scheme);
        }
    }

    fn take_shared_look(&mut self, theme: String, scheme: String) {
        if crate::app::SEDGE_THEMES.iter().any(|(id, ..)| *id == theme) {
            self.ui.palette = theme;
        }
        if let Some(a) = crate::theme::Appearance::from_code(&scheme) {
            self.ui.theme = a;
        }
        self.theme_follow.shown = (self.ui.palette.clone(), self.ui.theme.code().to_string());
    }

    /// "Apply to all apps": on makes Quill's look the shared one; off keeps the look as Quill's own.
    pub(crate) fn set_follow_shared(&mut self, on: bool) {
        let (theme, scheme, accent) = (self.ui.palette.clone(), self.ui.theme.code().to_string(), self.theme_follow.accent.clone());
        if let Some(f) = self.theme_follow.follower.as_mut() {
            f.set_follow(on, &theme, &scheme, &accent);
        }
    }

    /// Whether Quill follows the shared look, how many apps do, and whether Grove can be opened.
    pub(crate) fn follow_state(&self) -> Option<(bool, usize, bool)> {
        self.theme_follow.follower.as_ref().map(|f| (f.follow, f.following, f.grove))
    }
}
