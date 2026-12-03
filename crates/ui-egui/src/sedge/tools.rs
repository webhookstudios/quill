//! The rest of the old ribbon, as side panels: Draw, Review, Mailings and View on the rail; the panels the selection
//! calls up (a shape, a chart, a diagram, an equation, a header or footer); and the extra sections of the Format,
//! Design and Insert panels. Every row runs a registered command (a dialog's through `ui.dialog`), so the automation
//! interface can do the same.

use craft::keymap::CommandRef;
use craft::ui::contract::{Props as _, Show as _, ShowContainer as _, Trigger};
use craft::ui::menu::{Menu, MenuItem};
use egui::Ui;
use serde_json::{Value, json};

use crate::WordApp;

fn run(app: &mut WordApp, id: &str, params: Value) {
    if let Err(e) = app.run(id, params) {
        app.status(format!("{id}: {e}"));
    }
}

/// A row that runs `id` with `params`.
fn row(ui: &mut Ui, icon: &'static str, label: &str, id: &str, params: Value) {
    super::kit::row(ui, icon, label, CommandRef::with_params(id, params));
}

/// A row that opens the dialog `name`.
fn dialog(ui: &mut Ui, icon: &'static str, label: &str, name: &str) {
    row(ui, icon, label, "ui.dialog", json!({ "name": name }));
}

/// A row that opens a menu of commands: (English label, command, params, ticked).
fn menu(ui: &mut Ui, icon: &'static str, label: &str, items: &[(&str, &str, Value, bool)]) {
    let opener = super::kit::row_plain(ui, icon, label);
    Menu::new(label.to_string()).opened_by(&opener, Trigger::Click).show(ui, |ui, _| {
        for (text, id, params, on) in items {
            let item = MenuItem::command(CommandRef::with_params(*id, params.clone())).label(tl!(text).to_string());
            if *on {
                item.radio_mark(true).show(ui)
            } else {
                item.show(ui)
            };
        }
    });
}

fn caption(ui: &mut Ui, text: &str) {
    super::kit::caption(ui, text);
}

/// A row of icon buttons at the rail's size, each running its command.
fn icon_strip(app: &mut WordApp, ui: &mut Ui, items: &[(&'static str, &str, &str, Value)]) {
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        ui.add_space(4.0);
        for (at, (icon, tip, _, _)) in items.iter().enumerate() {
            if super::kit::rail_button(ui, icon, tl!(tip), false).clicked() {
                clicked = Some(at);
            }
        }
    });
    if let Some((_, _, id, params)) = clicked.and_then(|i| items.get(i)) {
        run(app, id, params.clone());
    }
}

// ---- Format, Design and Insert: their extra sections ----

/// The Format panel's last sections: more text formatting, more paragraph tools, and page breaks, line numbers and
/// hyphenation.
pub(crate) fn format_more(app: &mut WordApp, ui: &mut Ui) {
    let _ = app;
    ui.add_space(8.0);
    super::heading(ui, tl!("More text formatting"));
    icon_strip(
        app,
        ui,
        &[
            ("superscript", "Superscript", "format.superscript", json!({})),
            ("subscript", "Subscript", "format.subscript", json!({})),
            ("charborder", "Character border", "format.border", json!({})),
            ("painter", "Copy formatting (click, then select where it goes)", "edit.formatPainter", json!({})),
        ],
    );
    menu(
        ui,
        "case",
        tl!("Change case"),
        &[
            ("Sentence case.", "format.changeCase", json!({"mode": "sentence"}), false),
            ("lowercase", "format.changeCase", json!({"mode": "lower"}), false),
            ("UPPERCASE", "format.changeCase", json!({"mode": "upper"}), false),
            ("Capitalize Each Word", "format.changeCase", json!({"mode": "title"}), false),
            ("tOGGLE cASE", "format.changeCase", json!({"mode": "toggle"}), false),
        ],
    );
    menu(
        ui,
        "effects",
        tl!("Text effects"),
        &[
            ("Small caps", "format.smallCaps", json!({}), false),
            ("All caps", "format.allCaps", json!({}), false),
            ("Double strikethrough", "format.doubleStrikethrough", json!({}), false),
            ("Double underline", "format.doubleUnderline", json!({}), false),
            ("Underline words only", "format.wordUnderline", json!({}), false),
            ("Outline", "format.outline", json!({}), false),
            ("Shadow", "format.shadow", json!({}), false),
            ("Emboss", "format.emboss", json!({}), false),
            ("Engrave", "format.engrave", json!({}), false),
            ("Hidden", "format.hidden", json!({}), false),
        ],
    );
    row(ui, "fontdialog", tl!("Font settings…"), "format.fontDialog", json!({}));
    dialog(ui, "enclose", tl!("Enclose characters…"), "enclose");
    dialog(ui, "phonetic", tl!("Phonetic guide…"), "phonetic");

    ui.add_space(8.0);
    super::heading(ui, tl!("More paragraph tools"));
    menu(
        ui,
        "lineSpacing",
        tl!("Line spacing presets"),
        &[
            ("Single", "para.single", json!({}), false),
            ("1.5 lines", "para.oneAndHalf", json!({}), false),
            ("Double", "para.double", json!({}), false),
        ],
    );
    menu(
        ui,
        "multilevel",
        tl!("Multilevel list"),
        &[
            ("1 / 1.1 / 1.1.1 headings", "list.multilevelPreset", json!({"preset": "headings"}), false),
            ("Article / Section / (a)", "list.multilevelPreset", json!({"preset": "article"}), false),
            ("I. / A. / 1. headings", "list.multilevelPreset", json!({"preset": "outlineHeadings"}), false),
            ("Chapter 1, 2, 3", "list.multilevelPreset", json!({"preset": "chapter"}), false),
            ("Define a new multilevel list…", "list.define", json!({}), false),
            ("Define a new bullet…", "ui.dialog", json!({"name": "defineBullet"}), false),
            ("Restart numbering at 1", "para.restartNumbering", json!({}), false),
        ],
    );
    row(ui, "borders", tl!("Borders and shading…"), "para.borders", json!({}));
    row(ui, "sort", tl!("Sort paragraphs A to Z"), "para.sort", json!({}));
    dialog(ui, "indent", tl!("Tabs…"), "tabs");
    menu(
        ui,
        "pageBreak",
        tl!("Breaks and flow"),
        &[
            ("Page break before", "para.pageBreakBefore", json!({}), false),
            ("Widow and orphan control", "para.widowControl", json!({}), false),
            ("Hanging indent", "para.hangingIndent", json!({}), false),
            ("Move paragraph up", "para.moveUp", json!({}), false),
            ("Move paragraph down", "para.moveDown", json!({}), false),
        ],
    );
    menu(
        ui,
        "textLtr",
        tl!("Text direction"),
        &[("Left to right", "para.ltr", json!({"value": true}), false), ("Right to left", "para.rtl", json!({"value": true}), false)],
    );
    menu(
        ui,
        "clear",
        tl!("Clean up text"),
        &[
            ("Remove extra spaces", "para.removeExtraSpaces", json!({}), false),
            ("Remove leading spaces", "para.trimLeadingSpaces", json!({}), false),
            ("Delete blank paragraphs", "para.removeBlank", json!({}), false),
            ("Line breaks to paragraphs", "para.convertBreaks", json!({}), false),
            ("Remove line breaks", "para.removeLineBreaks", json!({}), false),
            ("Blank paragraph between each", "para.blankBetween", json!({}), false),
            ("Spaces to indentation", "para.spacesToIndent", json!({}), false),
        ],
    );
    dialog(ui, "language", tl!("East Asian line breaking…"), "asianTypography");

    ui.add_space(8.0);
    super::heading(ui, tl!("More page settings"));
    menu(
        ui,
        "breaks",
        tl!("Breaks"),
        &[
            ("Column break", "layout.break", json!({"kind": "column"}), false),
            ("Text wrapping break", "layout.break", json!({"kind": "textWrapping"}), false),
            ("Section break: next page", "layout.break", json!({"kind": "nextPage"}), false),
            ("Section break: continuous", "layout.break", json!({"kind": "continuous"}), false),
            ("Section break: even page", "layout.break", json!({"kind": "evenPage"}), false),
            ("Section break: odd page", "layout.break", json!({"kind": "oddPage"}), false),
        ],
    );
    menu(
        ui,
        "lineNumbers",
        tl!("Line numbers"),
        &[
            ("None", "layout.lineNumbers", json!({"value": "none"}), false),
            ("Continuous", "layout.lineNumbers", json!({"value": "continuous"}), false),
            ("Restart each page", "layout.lineNumbers", json!({"value": "restartPage"}), false),
            ("Restart each section", "layout.lineNumbers", json!({"value": "restartSection"}), false),
            ("Line numbering options…", "ui.dialog", json!({"name": "lineNumbers"}), false),
        ],
    );
    menu(
        ui,
        "hyphenation",
        tl!("Hyphenation"),
        &[
            ("Automatic", "layout.hyphenation", json!({"value": true}), false),
            ("None", "layout.hyphenation", json!({"value": false}), false),
            ("Manual…", "ui.dialog", json!({"name": "manualHyphenation"}), false),
            ("Hyphenation options…", "ui.dialog", json!({"name": "hyphenation"}), false),
        ],
    );
    menu(
        ui,
        "alignText",
        tl!("Vertical alignment"),
        &[
            ("Top", "layout.verticalAlign", json!({"value": "top"}), false),
            ("Center", "layout.verticalAlign", json!({"value": "center"}), false),
            ("Justified", "layout.verticalAlign", json!({"value": "justify"}), false),
            ("Bottom", "layout.verticalAlign", json!({"value": "bottom"}), false),
        ],
    );
    menu(
        ui,
        "textDirection",
        tl!("Page text direction"),
        &[
            ("Horizontal", "layout.textDirection", json!({"value": "horizontal"}), false),
            ("Rotate all text 90°", "layout.textDirection", json!({"value": "down"}), false),
            ("Rotate all text 270°", "layout.textDirection", json!({"value": "up"}), false),
        ],
    );
    row(ui, "fitOnePage", tl!("Shrink one page"), "layout.fitOnePage", json!({}));
    dialog(ui, "pageNumber", tl!("Page number format…"), "pageNumbers");
    dialog(ui, "margins", tl!("Page setup…"), "pageSetup");
}

/// The Design panel's last section: style sets, paragraph spacing and the page's background.
pub(crate) fn design_more(app: &mut WordApp, ui: &mut Ui) {
    ui.add_space(8.0);
    caption(ui, tl!("Document formatting"));
    let sets: Vec<(&str, &str, Value, bool)> = [
        ("Default", "default"),
        ("Basic", "basic"),
        ("Lines", "lines"),
        ("Shaded", "shaded"),
        ("Casual", "casual"),
        ("Centered", "centered"),
        ("Minimalist", "minimalist"),
        ("Title", "title"),
    ]
    .iter()
    .map(|(l, v)| (*l, "design.styleSet", json!({"name": v}), false))
    .collect();
    menu(ui, "themes", tl!("Style set"), &sets);
    let spacing: Vec<(&str, &str, Value, bool)> = [
        ("Default", "default"),
        ("No paragraph space", "none"),
        ("Compact", "compact"),
        ("Tight", "tight"),
        ("Open", "open"),
        ("Relaxed", "relaxed"),
        ("Double", "double"),
    ]
    .iter()
    .map(|(l, v)| (*l, "design.paragraphSpacing", json!({"value": v}), false))
    .collect();
    menu(ui, "paraSpacing", tl!("Paragraph spacing"), &spacing);

    caption(ui, tl!("Page background"));
    menu(
        ui,
        "watermark",
        tl!("Watermark"),
        &[
            ("Draft", "design.watermark", json!({"text": "DRAFT", "diagonal": true}), false),
            ("Confidential", "design.watermark", json!({"text": "CONFIDENTIAL", "diagonal": true}), false),
            ("Sample", "design.watermark", json!({"text": "SAMPLE", "diagonal": true}), false),
            ("Do not copy", "design.watermark", json!({"text": "DO NOT COPY", "diagonal": true}), false),
            ("Custom watermark…", "ui.dialog", json!({"name": "watermark"}), false),
            ("Remove watermark", "design.watermark", json!({"remove": true}), false),
        ],
    );
    ui.label(egui::RichText::new(tl!("Page color")).size(12.0).color(super::kit::ink(ui).muted));
    if let Some(hex) = super::decor::swatch_row(ui, true) {
        run(app, "design.pageColor", json!({ "color": hex }));
    }
    if let Some(hex) = super::decor::own_color(ui, tl!("Your own page color")) {
        run(app, "design.pageColor", json!({ "color": hex }));
    }
    row(ui, "highlightNoColor", tl!("No page color"), "design.pageColor", json!({"color": null}));
    row(ui, "pageBorders", tl!("Page borders…"), "design.pageBorders", json!({}));
}

// ---- Rail panels ----

/// Draw: the pens, the selection and eraser tools, and turning ink into shapes.
pub(crate) fn draw(app: &mut WordApp, ui: &mut Ui) {
    let _ = app;
    super::hint(ui, tl!("Pick a pen, then draw on the page with the mouse, a pen or a finger."));
    caption(ui, tl!("Tools"));
    icon_strip(
        app,
        ui,
        &[
            ("select", "Select", "draw.select", json!({})),
            ("lasso", "Lasso select", "draw.lasso", json!({})),
            ("eraser", "Eraser", "draw.eraser", json!({})),
        ],
    );
    caption(ui, tl!("Pens"));
    let colors = [("Black", "000000"), ("Blue", "1F5FBF"), ("Red", "C62828"), ("Green", "2E7D32"), ("Purple", "6A1B9A")];
    for (icon, label, id) in [("pen", "Pen", "draw.pen"), ("pencil", "Pencil", "draw.pencil")] {
        let mut items: Vec<(&str, &str, Value, bool)> = colors.iter().map(|(n, c)| (*n, id, json!({"color": c, "width": 1.0}), false)).collect();
        items.push(("Fine", id, json!({"width": 0.5}), false));
        items.push(("Medium", id, json!({"width": 1.5}), false));
        items.push(("Thick", id, json!({"width": 3.0}), false));
        menu(ui, icon, tl!(label), &items);
    }
    menu(
        ui,
        "highlight",
        tl!("Highlighter"),
        &[
            ("Yellow", "draw.highlighter", json!({"color": "FFEB3B"}), false),
            ("Green", "draw.highlighter", json!({"color": "8BE38B"}), false),
            ("Pink", "draw.highlighter", json!({"color": "F7A8D0"}), false),
            ("Blue", "draw.highlighter", json!({"color": "8EC9F5"}), false),
        ],
    );
    row(ui, "addPen", tl!("Add a pen"), "draw.addPen", json!({"kind": "pen"}));
    caption(ui, tl!("Convert"));
    row(ui, "inkToShape", tl!("Ink to shape"), "draw.inkToShape", json!({}));
    row(ui, "shapes", tl!("Turn ink into shapes"), "draw.convertInk", json!({}));
    caption(ui, tl!("More"));
    row(ui, "replay", tl!("Replay the drawing"), "draw.replay", json!({}));
    row(ui, "hideInk", tl!("Hide or show ink"), "review.hideInk", json!({}));
}

/// Review: proofing, speech, tracked changes, comparing and protecting.
pub(crate) fn review(app: &mut WordApp, ui: &mut Ui) {
    caption(ui, tl!("Proofing"));
    row(ui, "spelling", tl!("Check spelling and grammar"), "review.spelling", json!({}));
    row(ui, "editor", tl!("Editor suggestions"), "review.editor", json!({}));
    row(ui, "thesaurus", tl!("Thesaurus"), "review.thesaurus", json!({}));

    caption(ui, tl!("Speech"));
    row(ui, "readAloud", tl!("Read aloud"), "review.readAloud", json!({}));
    icon_strip(
        app,
        ui,
        &[
            ("previous", "Previous sentence", "readAloud.previous", json!({})),
            ("replayPlay", "Play or pause", "readAloud.playPause", json!({})),
            ("next", "Next sentence", "readAloud.next", json!({})),
            ("close", "Stop reading", "readAloud.stop", json!({})),
        ],
    );
    menu(
        ui,
        "zoom",
        tl!("Reading speed"),
        &[
            ("Slow", "readAloud.speed", json!({"value": 0.75}), false),
            ("Normal", "readAloud.speed", json!({"value": 1.0}), false),
            ("Fast", "readAloud.speed", json!({"value": 1.5}), false),
            ("Very fast", "readAloud.speed", json!({"value": 2.0}), false),
        ],
    );

    caption(ui, tl!("Tracking"));
    let tracking = app.session.doc.settings.track_changes;
    super::inspector::check(app, ui, tl!("Track changes"), tracking, "review.trackChanges");
    super::inspector::review_changes(app, ui);
    let all = app.session.view.show_markup;
    menu(
        ui,
        "markup",
        tl!("Show changes"),
        &[("All markup", "review.markup", json!({"value": "all"}), all), ("No markup", "review.markup", json!({"value": "noMarkup"}), !all)],
    );
    dialog(ui, "options", tl!("Tracking options…"), "trackChangesOptions");

    caption(ui, tl!("Comments"));
    icon_strip(
        app,
        ui,
        &[("prevComment", "Previous comment", "review.previousComment", json!({})), ("nextComment", "Next comment", "review.nextComment", json!({}))],
    );

    caption(ui, tl!("Compare"));
    dialog(ui, "compare", tl!("Compare two versions…"), "compare");
    dialog(ui, "combine", tl!("Combine changes from others…"), "combine");

    caption(ui, tl!("Protect"));
    dialog(ui, "restrict", tl!("Restrict editing…"), "restrictEditing");
    dialog(ui, "protect", tl!("Protect with a password…"), "encryptPassword");
}

/// Mailings: a mail merge from start to finish, envelopes and labels.
pub(crate) fn mailings(app: &mut WordApp, ui: &mut Ui) {
    let _ = app;
    super::hint(ui, tl!("Make letters, envelopes or labels for a list of people, one for each."));
    caption(ui, tl!("Start"));
    menu(
        ui,
        "mailMerge",
        tl!("Start a mail merge"),
        &[
            ("Letters", "mailings.start", json!({"kind": "letters"}), false),
            ("Envelopes", "mailings.start", json!({"kind": "envelopes"}), false),
            ("Labels", "mailings.start", json!({"kind": "labels"}), false),
            ("Directory", "mailings.start", json!({"kind": "directory"}), false),
            ("Normal document", "mailings.start", json!({"kind": "normal"}), false),
        ],
    );
    row(ui, "recipients", tl!("Choose recipients…"), "mailings.recipients", json!({}));
    row(ui, "editRecipients", tl!("Edit the recipient list…"), "mailings.editRecipients", json!({}));

    caption(ui, tl!("Write and insert fields"));
    row(ui, "addressBlock", tl!("Address block"), "mailings.addressBlock", json!({}));
    row(ui, "greetingLine", tl!("Greeting line"), "mailings.greetingLine", json!({}));
    row(ui, "mergeField", tl!("Insert a merge field…"), "mailings.insertField", json!({}));
    menu(
        ui,
        "rules",
        tl!("Rules"),
        &[
            ("If… then… else…", "mailings.rules", json!({"rule": "IF"}), false),
            ("Skip record if…", "mailings.rules", json!({"rule": "SKIPIF"}), false),
            ("Next record", "mailings.rules", json!({"rule": "NEXT"}), false),
            ("Merge record number", "mailings.rules", json!({"rule": "MERGEREC"}), false),
        ],
    );
    dialog(ui, "matchFields", tl!("Match fields…"), "matchFields");
    row(ui, "highlightFields", tl!("Highlight merge fields"), "mailings.highlightFields", json!({}));

    caption(ui, tl!("Preview"));
    row(ui, "preview", tl!("Preview results"), "mailings.preview", json!({}));
    icon_strip(
        app,
        ui,
        &[
            ("first", "First record", "mailings.first", json!({})),
            ("previous", "Previous record", "mailings.previous", json!({})),
            ("next", "Next record", "mailings.next", json!({})),
            ("last", "Last record", "mailings.last", json!({})),
        ],
    );
    row(ui, "find", tl!("Find a recipient…"), "mailings.findRecipient", json!({}));
    dialog(ui, "checkErrors", tl!("Check for errors…"), "checkErrors");

    caption(ui, tl!("Finish"));
    row(ui, "finish", tl!("Finish and merge…"), "mailings.finish", json!({}));
    row(ui, "print", tl!("Print the documents…"), "mailings.printDocuments", json!({}));

    caption(ui, tl!("Envelopes and labels"));
    row(ui, "envelope", tl!("Envelopes…"), "mailings.envelopes", json!({}));
    row(ui, "labels", tl!("Labels…"), "mailings.labels", json!({}));
}

/// View: how the document shows, what shows with it, zoom and windows.
pub(crate) fn view(app: &mut WordApp, ui: &mut Ui) {
    caption(ui, tl!("Views"));
    super::hint(ui, tl!("The page, reading and web views are at the bottom right."));
    let mode = app.session.view.mode;
    use quill_layout::ViewMode;
    let views: [(&'static str, &str, &str, bool); 2] =
        [("outline", "Outline", "view.outline", mode == ViewMode::Outline), ("draft", "Draft", "view.draft", mode == ViewMode::Draft)];
    let tiles: Vec<(&'static str, &str, &str)> = views.iter().map(|(i, l, _, _)| (*i, tl!(l), "")).collect();
    if let Some(i) = super::kit::tiles(ui, 3, &tiles, |i| views.get(i).is_some_and(|v| v.3)) {
        run(app, views[i].2, json!({}));
    }
    row(ui, "markdownSource", tl!("Markdown source"), "view.markdownSource", json!({}));

    caption(ui, tl!("Show"));
    let v = &app.session.view;
    let (ruler, gridlines, marks) = (v.ruler, v.gridlines, v.marks);
    super::inspector::check(app, ui, tl!("Ruler"), ruler, "view.ruler");
    super::inspector::check(app, ui, tl!("Gridlines"), gridlines, "view.gridlines");
    super::inspector::check(app, ui, tl!("Formatting marks"), marks, "view.marks");
    row(ui, "vertical", tl!("Hide or show white space"), "view.hideWhiteSpace", json!({}));
    row(ui, "quickParts", tl!("Field codes"), "view.fieldCodes", json!({}));

    caption(ui, tl!("Reading"));
    row(ui, "immersive", tl!("Immersive reader"), "view.immersive", json!({}));
    row(ui, "fullScreen", tl!("Full screen"), "view.fullScreen", json!({}));
    menu(
        ui,
        "pageColor",
        tl!("Screen paper color"),
        &[
            ("As the document", "view.paperColor", json!({"value": "document"}), false),
            ("Cream", "view.paperColor", json!({"value": "cream"}), false),
            ("Green", "view.paperColor", json!({"value": "green"}), false),
            ("Gray", "view.paperColor", json!({"value": "gray"}), false),
        ],
    );

    caption(ui, tl!("Pages on screen"));
    icon_strip(
        app,
        ui,
        &[
            ("vertical", "Pages one under another", "view.vertical", json!({})),
            ("sideToSide", "Pages side by side", "view.sideToSide", json!({})),
            ("onePage", "One page", "view.onePage", json!({})),
            ("multiplePages", "Multiple pages", "view.multiplePages", json!({})),
            ("pageWidth", "Page width", "view.pageWidth", json!({})),
        ],
    );

    caption(ui, tl!("Windows"));
    row(ui, "newWindow", tl!("New window"), "view.newWindow", json!({}));
    row(ui, "arrangeAll", tl!("Arrange all"), "view.arrangeAll", json!({}));
    row(ui, "split", tl!("Split"), "view.split", json!({}));
    row(ui, "sideBySide", tl!("Side by side"), "view.sideBySide", json!({}));
    row(ui, "syncScroll", tl!("Scroll together"), "view.syncScroll", json!({}));
}

// ---- Panels the selection calls up ----

/// The twelve shapes `insert.shape` and `shape.change` take: label, kind, icon.
pub(crate) const SHAPES: [(&str, &str, &str); 12] = [
    ("Rectangle", "rectangle", "shape.rectangle"),
    ("Rounded rectangle", "roundedRectangle", "shape.roundedRectangle"),
    ("Oval", "ellipse", "shape.ellipse"),
    ("Triangle", "triangle", "shape.triangle"),
    ("Diamond", "diamond", "shape.diamond"),
    ("Star", "star", "shape.star"),
    ("Heart", "heart", "shape.heart"),
    ("Arrow", "arrow", "shape.arrow"),
    ("Line", "line", "shape.line"),
    ("Straight connector", "straightConnector", "shape.straightConnector"),
    ("Elbow connector", "elbowConnector", "shape.elbowConnector"),
    ("Curved connector", "curvedConnector", "shape.curvedConnector"),
];

/// The arrange tools every floating object shares: wrapping, position, order, alignment, turning and grouping.
fn arrange(app: &mut WordApp, ui: &mut Ui) {
    caption(ui, tl!("Place on the page"));
    let wraps: Vec<(&str, &str, Value, bool)> =
        crate::ribbon::WRAP_STYLES.iter().map(|(l, _, v)| (*l, "arrange.wrap", json!({"wrap": v}), false)).collect();
    menu(ui, "wrapText", tl!("Text wrapping…"), &wraps);
    row(ui, "position", tl!("Position…"), "arrange.position", json!({}));
    icon_strip(
        app,
        ui,
        &[
            ("bringForward", "Bring forward", "arrange.bringForward", json!({})),
            ("sendBackward", "Send backward", "arrange.sendBackward", json!({})),
            ("group", "Group", "arrange.group", json!({})),
            ("selectionPane", "Selection pane", "arrange.selectionPane", json!({})),
        ],
    );
    menu(
        ui,
        "align",
        tl!("Align"),
        &[
            ("Align left", "arrange.align", json!({"value": "left"}), false),
            ("Align center", "arrange.align", json!({"value": "center"}), false),
            ("Align right", "arrange.align", json!({"value": "right"}), false),
        ],
    );
    menu(
        ui,
        "rotate",
        tl!("Rotate or flip"),
        &[
            ("Rotate right 90°", "arrange.rotate", json!({"direction": "right"}), false),
            ("Rotate left 90°", "arrange.rotate", json!({"direction": "left"}), false),
            ("Flip vertical", "arrange.rotate", json!({"direction": "flipVertical"}), false),
            ("Flip horizontal", "arrange.rotate", json!({"direction": "flipHorizontal"}), false),
        ],
    );
    row(ui, "group", tl!("Ungroup"), "arrange.ungroup", json!({}));
}

/// Shape, text box or drawing canvas: its shape, fill, outline, effects, text and place.
pub(crate) fn shape(app: &mut WordApp, ui: &mut Ui) {
    caption(ui, tl!("Change shape"));
    let tiles: Vec<(&'static str, &str, &str)> = SHAPES.iter().map(|(l, _, i)| (*i, "", tl!(l))).collect();
    if let Some(i) = small_tiles(ui, 6, &tiles) {
        run(app, "shape.change", json!({ "kind": SHAPES[i].1 }));
    }
    caption(ui, tl!("Fill"));
    if let Some(hex) = super::decor::swatch_row(ui, true) {
        run(app, "shape.fill", json!({ "color": hex }));
    }
    if let Some(hex) = super::decor::own_color(ui, tl!("Your own fill color")) {
        run(app, "shape.fill", json!({ "color": hex }));
    }
    row(ui, "highlightNoColor", tl!("No fill"), "shape.fill", json!({"color": null}));
    caption(ui, tl!("Outline"));
    if let Some(hex) = super::decor::swatch_row(ui, true) {
        run(app, "shape.outline", json!({ "color": hex }));
    }
    menu(
        ui,
        "thickness",
        tl!("Outline width"),
        &[
            ("Hairline", "shape.outline", json!({"width": 0.5}), false),
            ("Thin", "shape.outline", json!({"width": 1.0}), false),
            ("Medium", "shape.outline", json!({"width": 2.25}), false),
            ("Thick", "shape.outline", json!({"width": 4.5}), false),
            ("No outline", "shape.outline", json!({"color": null}), false),
        ],
    );
    menu(
        ui,
        "shapeEffects",
        tl!("Effects"),
        &[
            ("Shadow", "shape.effects", json!({"shadow": "offsetBottomRight"}), false),
            ("Soft glow", "shape.effects", json!({"glow": 8.0}), false),
            ("Soft edges", "shape.effects", json!({"softEdge": 6.0}), false),
            ("No effects", "shape.effects", json!({"shadow": null, "glow": null, "softEdge": null}), false),
        ],
    );
    row(ui, "options", tl!("More shape settings…"), "view.formatShapePane", json!({"value": true}));
    caption(ui, tl!("Text in the shape"));
    menu(
        ui,
        "alignText",
        tl!("Align text"),
        &[
            ("Top", "shape.alignText", json!({"anchor": "t"}), false),
            ("Middle", "shape.alignText", json!({"anchor": "ctr"}), false),
            ("Bottom", "shape.alignText", json!({"anchor": "b"}), false),
        ],
    );
    menu(
        ui,
        "textDirection",
        tl!("Text direction"),
        &[
            ("Horizontal", "shape.textDirection", json!({"dir": "horz"}), false),
            ("Rotate 90°", "shape.textDirection", json!({"dir": "vert"}), false),
            ("Rotate 270°", "shape.textDirection", json!({"dir": "vert270"}), false),
            ("Stacked", "shape.textDirection", json!({"dir": "wordArtVert"}), false),
        ],
    );
    row(ui, "textBoxUnlink", tl!("Break the text box link"), "shape.breakLink", json!({}));
    arrange(app, ui);
    caption(ui, tl!("Drawing canvas"));
    row(ui, "fitOnePage", tl!("Fit the canvas to its drawing"), "canvas.fit", json!({}));
    row(ui, "plus", tl!("Make the canvas bigger"), "canvas.expand", json!({}));
    caption(ui, tl!("Description"));
    row(ui, "altText", tl!("Alt text…"), "view.altTextPane", json!({"value": true}));
}

/// Small square tiles of icons only (their names as tooltips); the one clicked.
pub(crate) fn small_tiles(ui: &mut Ui, cols: usize, items: &[(&'static str, &str, &str)]) -> Option<usize> {
    let k = super::kit::ink(ui);
    let gap = 4.0;
    let side = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor().min(40.0);
    let mut picked = None;
    for (r, chunk) in items.chunks(cols).enumerate() {
        let (line, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), side), egui::Sense::hover());
        for (c, (icon, _, tip)) in chunk.iter().enumerate() {
            let rect = egui::Rect::from_min_size(egui::pos2(line.left() + c as f32 * (side + gap), line.top()), egui::vec2(side, side));
            let response = ui.allocate_rect(rect, egui::Sense::click()).on_hover_text(*tip);
            ui.painter().rect_filled(rect, k.radius, if response.hovered() { k.hover } else { k.fill });
            ui.painter().rect_stroke(rect, k.radius, egui::Stroke::new(1.0, k.border), egui::StrokeKind::Inside);
            let icon_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(20.0, 20.0));
            craft::ui::display::Icon::new(crate::icons::id(icon).into()).show_at(ui, icon_rect);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, *tip));
            if response.clicked() {
                picked = Some(r * cols + c);
            }
        }
        ui.add_space(gap);
    }
    picked
}

/// Chart: its type, data, title, legend and labels, and its place.
pub(crate) fn chart(app: &mut WordApp, ui: &mut Ui) {
    let _ = app;
    caption(ui, tl!("Chart"));
    row(ui, "changeChartType", tl!("Change chart type…"), "chart.type", json!({}));
    row(ui, "chartData", tl!("Edit the data…"), "chart.editData", json!({}));
    row(ui, "table", tl!("Data from a spreadsheet…"), "ui.chartFromSheet", json!({}));
    caption(ui, tl!("Chart parts"));
    row(ui, "chartTitle", tl!("Title on or off"), "chart.title", json!({}));
    menu(
        ui,
        "legend",
        tl!("Legend"),
        &[
            ("Right", "chart.legend", json!({"pos": "right"}), false),
            ("Top", "chart.legend", json!({"pos": "top"}), false),
            ("Bottom", "chart.legend", json!({"pos": "bottom"}), false),
            ("Left", "chart.legend", json!({"pos": "left"}), false),
            ("None", "chart.legend", json!({"pos": "none"}), false),
        ],
    );
    row(ui, "dataLabels", tl!("Data labels on or off"), "chart.dataLabels", json!({}));
    arrange(app, ui);
    caption(ui, tl!("Description"));
    row(ui, "altText", tl!("Alt text…"), "view.altTextPane", json!({"value": true}));
}

/// Diagram: its items, layout and colors.
pub(crate) fn diagram(app: &mut WordApp, ui: &mut Ui) {
    let _ = app;
    caption(ui, tl!("Items"));
    row(ui, "textPane", tl!("Edit the text"), "smartArt.textPane", json!({}));
    row(ui, "plus", tl!("Add an item"), "smartArt.addShape", json!({}));
    icon_strip(app, ui, &[("promote", "Promote", "smartArt.promote", json!({})), ("demote", "Demote", "smartArt.demote", json!({}))]);
    caption(ui, tl!("Layout"));
    let layouts: Vec<(&str, &str, Value, bool)> = [
        ("List", "basicList"),
        ("Process", "process"),
        ("Cycle", "cycle"),
        ("Hierarchy", "hierarchy"),
        ("Pyramid", "pyramid"),
        ("Radial", "radial"),
        ("Matrix", "matrix"),
        ("Venn", "venn"),
    ]
    .iter()
    .map(|(l, v)| (*l, "smartArt.layout", json!({"layout": v}), false))
    .collect();
    menu(ui, "smartArt", tl!("Change layout"), &layouts);
    let colors: Vec<(&str, &str, Value, bool)> = [
        ("Colorful", "colorful"),
        ("Accent 1", "accent1"),
        ("Accent 2", "accent2"),
        ("Accent 3", "accent3"),
        ("Accent 4", "accent4"),
        ("Accent 5", "accent5"),
        ("Accent 6", "accent6"),
    ]
    .iter()
    .map(|(l, v)| (*l, "smartArt.colors", json!({"variant": v}), false))
    .collect();
    menu(ui, "smartArtColors", tl!("Colors"), &colors);
    row(ui, "resetGraphic", tl!("Reset the colors"), "smartArt.reset", json!({}));
    arrange(app, ui);
    caption(ui, tl!("Description"));
    row(ui, "altText", tl!("Alt text…"), "view.altTextPane", json!({"value": true}));
}

/// Equation: structures, symbols, how it is typed and shown.
pub(crate) fn equation(app: &mut WordApp, ui: &mut Ui) {
    use quill_engine::math_gallery::{STRUCTURES, SYMBOL_SETS};
    let info = quill_engine::cmd::equation::at_caret(&app.session);
    let display = info.is_some_and(|(display, _)| display);
    let latex = app.session.math_latex;
    caption(ui, tl!("Structures"));
    // Each group opens in the panel, under its row; a second click folds it away.
    let open_key = egui::Id::unique("sedge.equation.openStructure");
    let mut open = ui.data(|d| d.get_temp::<&'static str>(open_key));
    for g in STRUCTURES {
        let is_open = open == Some(g.id);
        if super::kit::row_plain(ui, if is_open { "chevronDown" } else { "chevronRight" }, tl!(g.label)).clicked() {
            open = if is_open { None } else { Some(g.id) };
        }
        if open == Some(g.id) {
            crate::equation_tab::structure_panel(ui, app, g.id);
        }
    }
    ui.data_mut(|d| match open {
        Some(id) => {
            d.insert_temp(open_key, id);
        }
        None => d.remove::<&'static str>(open_key),
    });
    caption(ui, tl!("Symbols"));
    let key = egui::Id::unique("sedge.equation.set");
    let set = ui.data(|d| d.get_temp::<usize>(key)).unwrap_or(0).min(SYMBOL_SETS.len().saturating_sub(1));
    // The list shows each set's name, and the name maps back to the set.
    let names: Vec<craft::ui::contract::Entry<String>> =
        SYMBOL_SETS.iter().map(|(name, _)| craft::ui::contract::Entry::new(tl!(name).to_string(), tl!(name).to_string())).collect();
    let mut shown = SYMBOL_SETS.get(set).map(|(n, _)| tl!(n).to_string()).unwrap_or_default();
    super::capped(ui, 200.0, |ui| {
        craft::ui::pickers::ComboBox::new(tl!("Symbol set").to_string(), craft::ui::contract::Bind::bound(&mut shown), &names).show(ui)
    });
    let set = SYMBOL_SETS.iter().position(|(n, _)| tl!(n) == shown).unwrap_or(set);
    ui.data_mut(|d| d.insert_temp(key, set));
    if let Some((_, chars)) = SYMBOL_SETS.get(set) {
        let chars: Vec<char> = chars.chars().collect();
        let names: Vec<String> =
            chars.iter().map(|c| crate::equation_tab::symbol_tooltip(*c, &crate::equation_tab::math_placeholder(ui, &c.to_string()))).collect();
        if let Some(c) = crate::equation_tab::small_symbol_grid(ui, "Symbols", 7, &chars, &names).and_then(|i| chars.get(i)) {
            run(app, "equation.insertSymbol", json!({ "char": c.to_string() }));
            app.canvas.focus_page(ui.ctx());
        }
    }
    caption(ui, tl!("Typing"));
    menu(
        ui,
        "formula",
        tl!("Type as"),
        &[
            ("Linear math", "equation.inputFormat", json!({"format": "unicode"}), !latex),
            ("LaTeX", "equation.inputFormat", json!({"format": "latex"}), latex),
        ],
    );
    row(ui, "case", tl!("Normal text on or off"), "equation.normalText", json!({}));
    menu(
        ui,
        "replace",
        tl!("Convert"),
        &[
            ("This equation to built-up", "equation.convert", json!({"to": "professional"}), false),
            ("This equation to linear", "equation.convert", json!({"to": "linear"}), false),
            ("All equations to built-up", "equation.convert", json!({"to": "professional", "all": true}), false),
            ("All equations to linear", "equation.convert", json!({"to": "linear", "all": true}), false),
        ],
    );
    caption(ui, tl!("Layout"));
    menu(
        ui,
        "alignCenter",
        tl!("Show"),
        &[
            ("On its own line", "equation.display", json!({"value": true}), display),
            ("In the line of text", "equation.display", json!({"value": false}), !display),
        ],
    );
    menu(
        ui,
        "justify",
        tl!("Justification"),
        &[
            ("Left", "equation.justify", json!({"jc": "left"}), false),
            ("Centered", "equation.justify", json!({"jc": "center"}), false),
            ("Right", "equation.justify", json!({"jc": "right"}), false),
            ("Centered as a group", "equation.justify", json!({"jc": "centerGroup"}), false),
        ],
    );
    row(ui, "numbering", tl!("Number the equation"), "equation.number", json!({}));
    row(ui, "close", tl!("Leave the equation"), "equation.exit", json!({}));
}

/// Header and footer, while one is being edited: its options, moving between sections, and closing it.
pub(crate) fn header_footer(app: &mut WordApp, ui: &mut Ui) {
    let _ = app;
    caption(ui, tl!("Options"));
    row(ui, "header", tl!("Different first page"), "layout.differentFirstPage", json!({}));
    row(ui, "multiplePages", tl!("Different odd and even pages"), "layout.differentOddEven", json!({}));
    row(ui, "link", tl!("Link to the previous section"), "layout.linkToPrevious", json!({}));
    caption(ui, tl!("Insert"));
    row(ui, "pageNumber", tl!("Page number"), "insert.pageNumber", json!({}));
    dialog(ui, "pageNumber", tl!("Page number format…"), "pageNumbers");
    row(ui, "dateTime", tl!("Date and time"), "insert.dateTime", json!({}));
    caption(ui, tl!("Move"));
    icon_strip(app, ui, &[("previous", "Previous section", "hf.previous", json!({})), ("next", "Next section", "hf.next", json!({}))]);
    caption(ui, tl!("Position"));
    menu(
        ui,
        "margins",
        tl!("Distance from the page edge"),
        &[
            ("Close (0.3 in)", "hf.position", json!({"header": 21.6, "footer": 21.6}), false),
            ("Standard (0.5 in)", "hf.position", json!({"header": 36.0, "footer": 36.0}), false),
            ("Wide (0.75 in)", "hf.position", json!({"header": 54.0, "footer": 54.0}), false),
        ],
    );
    caption(ui, tl!("Remove"));
    row(ui, "header", tl!("Remove the header"), "insert.removeHeader", json!({}));
    row(ui, "footer", tl!("Remove the footer"), "insert.removeFooter", json!({}));
    ui.add_space(6.0);
    row(ui, "close", tl!("Close header and footer"), "insert.closeHeader", json!({}));
}
