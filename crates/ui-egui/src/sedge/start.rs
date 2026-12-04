//! Quill's start screen: the File › Home page body. The app's name in the display face, a short
//! line, New / Open / Preferences, then the templates with page previews and the recent documents.
//! The File page's side menu and other pages (New, Open, Info, Print, Export, Options…) are the
//! upstream ones.

use craft::behavior::IconId;
use craft::theme::{TypeRole, Variant};
use craft::ui::buttons::Button;
use craft::ui::contract::{Props as _, Show as _};
use craft::ui::display::{Shade, Text};
use egui::Ui;
use serde_json::json;

use crate::WordApp;

/// The File › Home body: the Sedge start screen.
pub(crate) fn home(ui: &mut Ui, app: &mut WordApp) {
    Text::new("Quill").role(TypeRole::Display).show(ui);
    Text::new(tl!("Write letters, reports, handbooks and anything with pages.").to_string()).shade(Shade::Muted).show(ui);
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        if Button::new(tl!("New document").to_string()).icon(IconId::new("blankPage")).variant(Variant::PRIMARY).show(ui).response.clicked() {
            let _ = app.run("file.new", json!({"template": "blank"}));
            app.ui.backstage = false;
            app.canvas.focus_page(ui.ctx());
        }
        if Button::new(tl!("Open…").to_string()).icon(crate::icons::id("open")).show(ui).response.clicked() {
            let _ = app.run("ui.openFileDialog", json!({}));
        }
        if app.user_templates_dir().is_some()
            && Button::new(tl!("Your templates…").to_string()).icon(crate::icons::id("folder")).show(ui).response.clicked()
        {
            super::templates_modal::open(ui.ctx());
        }
        if app.user_templates_dir().is_some()
            && Button::new(tl!("Add a template").to_string()).icon(IconId::new("documentTemplate")).show(ui).response.clicked()
        {
            let _ = app.run("ui.addTemplate", json!({}));
        }
        if Button::new(tl!("Preferences").to_string()).icon(IconId::new("options")).show(ui).response.clicked() {
            app.ui.backstage_page = "options".into();
        }
        if app.has_document() && Button::new(tl!("Back to the document").to_string()).show(ui).response.clicked() {
            let _ = app.run("ui.backstage", json!({"value": false}));
            app.canvas.focus_page(ui.ctx());
        }
    });
    ui.add_space(28.0);
    crate::backstage::start_body(ui, app, tl!("Start from a template"));
}
