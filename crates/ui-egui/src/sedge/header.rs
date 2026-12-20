//! The header bar: the document's name and state, then icon-only buttons (undo, redo, find, the inspector),
//! the one teal Export button and the main menu with the theme picker at its top.

use std::cell::RefCell;

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::theme::Variant;
use craft::ui::buttons::{Button, IconButton, ToggleButton};
use craft::ui::contract::{Bind, BodyCx, Props as _, Show as _, ShowContainer as _, Trigger};
use craft::ui::display::Divider;
use craft::ui::menu::{Menu, MenuItem};
use craft::ui::runtime::windows::{WindowAction, WindowHost};
use craft::ui::shell::{Title, TitleBar};
use egui::Ui;
use serde_json::json;

use crate::WordApp;

/// Fills the shell's title slot.
pub(crate) fn show(ui: &mut Ui, _cx: &mut BodyCx<'_>, app: &mut WordApp) {
    let title = if app.has_document() {
        let state = if app.session.dirty {
            tl!("Edited")
        } else if app.session.path.is_some() {
            tl!("Saved")
        } else {
            tl!("Not saved")
        };
        Title::new(format!("{} — {state}", craft::i18n::file_name(&app.title_stem(), crate::chrome::interface_direction())))
            .action(tl!("Rename Document").to_string())
    } else {
        Title::new("Quill")
    };
    let app = RefCell::new(app);
    let out = TitleBar::new().title_when_native().show_titled(
        ui,
        title,
        |ui, _| {
            if let Ok(mut a) = app.try_borrow_mut() {
                leading(&mut a, ui);
            }
        },
        |ui, _| {
            if let Ok(mut a) = app.try_borrow_mut() {
                trailing(&mut a, ui);
            }
        },
    );
    if out.title_activated
        && let Ok(mut a) = app.try_borrow_mut()
    {
        let _ = a.run("file.rename", json!({}));
    }
    if out.close_requested {
        let ctx = ui.ctx().clone();
        let _ = WindowHost::of(&ctx).act(ctx.viewport_id(), WindowAction::Close);
    }
}

/// Undo and redo at the start, as in the other Sedge apps.
fn leading(app: &mut WordApp, ui: &mut Ui) {
    if !app.has_document() {
        return;
    }
    for (icon, tip, id) in [("undo", "Undo", "edit.undo"), ("redo", "Redo", "edit.redo")] {
        IconButton::command(crate::icons::id(icon), CommandRef::new(id)).label(tl!(tip).to_string()).tooltip(tl!(tip).to_string()).show(ui);
    }
}

fn trailing(app: &mut WordApp, ui: &mut Ui) {
    if app.has_document() {
        IconButton::command(crate::icons::id("search"), CommandRef::new("edit.find"))
            .label(tl!("Find").to_string())
            .tooltip(tl!("Find").to_string())
            .show(ui);
        // Comments, beside Find: the comments column on the right.
        let was = app.session.view.comments_pane;
        let mut on = was;
        ToggleButton::new(tl!("Comments").to_string(), Bind::bound(&mut on))
            .icon(IconId::new("comment"))
            .icon_only()
            .tooltip(tl!("Show or hide comments").to_string())
            .show(ui);
        if on != was {
            let _ = app.run("view.commentsPane", json!({"value": on}));
        }
        let face = Button::new(tl!("Export").to_string()).icon(IconId::new("export")).variant(Variant::PRIMARY);
        let opener = face.show(ui);
        Menu::new(tl!("Export").to_string()).opened_by(&opener.response, Trigger::Click).show(ui, |ui, _| {
            for (label, id) in
                [("PDF…", "file.exportPdf"), ("Picture (PNG)…", "file.exportPng"), ("Save a copy as…", "file.saveAs"), ("Print…", "file.print")]
            {
                MenuItem::command(CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
            }
        });
    }
    let opener = IconButton::new(IconId::new("more")).label(tl!("Main menu").to_string()).tooltip(tl!("Main menu").to_string()).show(ui);
    let palette = app.ui.palette.clone();
    let appearance = app.ui.theme.code();
    let follow = app.follow_state();
    Menu::new(tl!("Main menu").to_string()).opened_by(&opener.response, Trigger::Click).show(ui, |ui, _| {
        Menu::submenu_row(ui, tl!("Theme").to_string(), |ui, _| {
            let dark = ui.visuals().dark_mode;
            for (id, label, _) in crate::app::SEDGE_THEMES {
                let out = MenuItem::command(CommandRef::with_params("ui.palette", json!({"value": id})))
                    .label((*label).to_string())
                    .radio_mark(palette == *id)
                    .show(ui);
                // The highlighted theme shows beside the menu as a small picture of the app.
                if out.active {
                    super::theme_preview::show(ui.ctx(), id, label, dark, out.response.rect);
                }
            }
            if let Some((on, following, grove)) = follow {
                Divider::horizontal().show(ui);
                let count = match following {
                    0 | 1 => tl!("Only Quill so far").to_string(),
                    n => crate::i18n::fmt(tl!("{count} apps follow it"), &[("count", &n.to_string())]),
                };
                MenuItem::command(CommandRef::with_params("ui.followShared", json!({"value": !on})))
                    .label(tl!("Apply to all apps").to_string())
                    .check(on)
                    .detail(if on { count } else { tl!("Quill keeps its own look").to_string() })
                    .show(ui);
                if grove {
                    MenuItem::command(CommandRef::new("ui.openGrove")).label(tl!("Manage in Grove…").to_string()).show(ui);
                }
            }
        });
        // Light, dark or the system's: the mode every theme is shown in.
        Menu::submenu_row(ui, tl!("Light / Dark").to_string(), |ui, _| {
            for (label, value) in [("Follow the system", "system"), ("Light", "light"), ("Dark", "dark")] {
                MenuItem::command(CommandRef::with_params("ui.theme", json!({"value": value})))
                    .label(tl!(label).to_string())
                    .radio_mark(appearance == value)
                    .show(ui);
            }
        });
        MenuItem::command(CommandRef::with_params("ui.setup", json!({"value": true}))).label(tl!("Change defaults…").to_string()).show(ui);
        Divider::horizontal().show(ui);
        for (label, id) in [("New", "file.new"), ("Open…", "file.open"), ("Save", "file.save"), ("Save As…", "file.saveAs"), ("Print…", "file.print")]
        {
            MenuItem::command(CommandRef::new(id)).label(tl!(label).to_string()).show(ui);
        }
        Divider::horizontal().show(ui);
        MenuItem::command(CommandRef::with_params("ui.backstage", json!({"value": true}))).label(tl!("File details…").to_string()).show(ui);
        MenuItem::command(CommandRef::new("file.options")).label(tl!("Preferences…").to_string()).show(ui);
    });
}
