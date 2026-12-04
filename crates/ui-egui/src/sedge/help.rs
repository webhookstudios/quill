//! Help: a window of short articles on every part of Quill, the ones people need most first, and step-by-step guides
//! to common changes. The rail's Help button opens it; a search box narrows the list.

use craft::ui::contract::{Bind, Props as _, Show as _, ShowContainer as _};
use craft::ui::dialog::Dialog;
use craft::ui::sections::{DialogRole, FooterButton};
use egui::{Color32, Ui, vec2};

/// One piece of an article.
enum Part {
    /// A paragraph.
    Text(&'static str),
    /// Numbered steps.
    Steps(&'static [&'static str]),
    /// A short tip, set apart.
    Tip(&'static str),
    /// Buttons and what each does: (name, what it does).
    Items(&'static [(&'static str, &'static str)]),
}

/// An article: its group in the list, its title and what it says.
struct Topic {
    group: &'static str,
    title: &'static str,
    body: &'static [Part],
}

use Part::{Items, Steps, Text, Tip};

/// The articles, in the order the list shows them: what people need most comes first.
const TOPICS: &[Topic] = &[
    Topic {
        group: "Basics",
        title: "Start, open and save",
        body: &[
            Text("Quill opens on the start screen, with New document, Open…, Preferences, your templates and the documents you used last."),
            Steps(&[
                "To start fresh, click New document, open the Templates panel on the rail and pick Blank, or press Ctrl+N.",
                "To open a file, click Open…, use the main menu (the three dots at the top right) and choose Open…, or press Ctrl+O.",
                "To save, press Ctrl+S. The first time, Quill asks where to keep the file and what to call it.",
            ]),
            Tip("The title at the top of the window says Edited while there are unsaved changes and Saved once they are kept."),
        ],
    },
    Topic {
        group: "Basics",
        title: "Make text bold, bigger or a different font",
        body: &[
            Text("The bar under the title holds the tools for the words you select."),
            Steps(&[
                "Select the words.",
                "Use B, I and U for bold, italic and underline, or press Ctrl+B, Ctrl+I or Ctrl+U.",
                "Pick a font from the font box and a size from the size box; − and + step the size down and up.",
                "The A buttons color the letters or highlight them.",
            ]),
            Tip("When you select text, a small bar pops up beside it with the same tools."),
        ],
    },
    Topic {
        group: "Basics",
        title: "Headings and styles",
        body: &[
            Text("Styles keep a document consistent: every heading looks the same, and the outline and table of contents are built from them."),
            Steps(&[
                "Put the cursor in a paragraph.",
                "Open the Styles panel on the rail.",
                "Click a style, such as Heading 1. Each card shows how the style looks.",
            ]),
            Text("All styles… at the end of the panel lists every style and lets you change one."),
        ],
    },
    Topic {
        group: "Basics",
        title: "Export to PDF and print",
        body: &[
            Steps(&[
                "Click Export at the top right.",
                "Choose PDF to make a file anyone can open, Picture for an image of the page, or Print to send it to a printer.",
            ]),
            Tip("Save a copy as… in the same menu keeps the document under another name or format."),
        ],
    },
    Topic {
        group: "Basics",
        title: "Undo and redo",
        body: &[Text("The curved arrows at the top left take back your last change and put it back again. Ctrl+Z undoes and Ctrl+Y redoes.")],
    },
    Topic {
        group: "The buttons",
        title: "The top bar",
        body: &[
            Text("From left to right along the very top of the window:"),
            Items(&[
                ("Undo and Redo (curved arrows)", "Take back your last change, or put it back."),
                ("Document name", "Click it to rename the document. It also says whether your changes are saved."),
                ("Find (magnifier)", "Search the document; Find and replace… is under the search box."),
                ("Comments (speech bubble)", "Show or hide the comments column."),
                ("Export", "Save a PDF or a picture, save a copy, or print."),
                ("Main menu (three dots)", "Theme, Light / Dark, Change defaults, New, Open, Save, Print, file details and Preferences."),
            ]),
        ],
    },
    Topic {
        group: "The buttons",
        title: "The format bar",
        body: &[
            Text("The bar under the top bar changes the words you select, or the paragraph the cursor is in:"),
            Items(&[
                ("Style box", "The paragraph's style, such as Normal or Heading 1."),
                ("Font and size boxes", "The letters' font and size; − and + step the size down and up."),
                ("B, I, U, S", "Bold, italic, underline and strikethrough."),
                ("A with a color bar", "The letters' color; the arrow beside it opens more colors."),
                ("Highlighter", "A highlight behind the words, like a marker pen."),
                ("Eraser A", "Clear all formatting from the selection."),
                ("Four alignment buttons", "Line the paragraph up on the left, in the center, on the right, or both edges."),
                ("Bullets and numbering", "Turn the paragraph into a bulleted or numbered list."),
                ("Indent buttons", "Move the paragraph in or back out."),
                ("Link, table, picture, comment", "Add a link, a table, a picture or a comment at the cursor."),
            ]),
        ],
    },
    Topic {
        group: "The buttons",
        title: "The side bar",
        body: &[
            Text(
                "Quill opens with the side panel folded away so the page gets the full window. Click any button on the narrow strip at the side to open its panel, click it again to close it, or click the arrow at the top to fold the panel away or bring back the last one. Preferences › General › Side panel buttons puts them in your own order or hides the ones you don't use, and Show the side bar on the left moves the whole bar to either side.",
            ),
            Items(&[
                ("Assistant (sparkles)", "Ask an AI service to draft, review or change the document."),
                ("Templates", "Start a new document from a ready-made layout."),
                ("Format", "Paragraph spacing, page size and margins, and the document's facts."),
                ("Blocks", "Ready-made pieces to click or drag onto the page."),
                ("Styles", "Give a paragraph a style, such as a heading."),
                (
                    "Insert (plus)",
                    "Tables, pictures, shapes, charts, symbols, footnotes, headers, page numbers and more; drag a tile onto the page to put it there.",
                ),
                ("Decorative text", "Headline text with effects and shapes, and its colors."),
                ("Design", "The document's fonts and accent color, style sets, paragraph spacing, watermark, page color and borders."),
                ("References", "Tables of contents, notes, citations and bibliography, captions, the index; and Zotero's tools."),
                ("Book layout (open book)", "Set the document up for print as a book: trim size, margins, type, chapters and running heads."),
                ("Draw", "Pens, a highlighter, the eraser and turning ink into shapes."),
                ("Review", "Spelling, read aloud, tracked changes, comparing versions and protecting the document."),
                ("Mailings", "Mail merge, envelopes and labels."),
                ("View", "Outline and draft views, what shows on screen, how pages sit on screen, and windows."),
                ("Accessibility", "The accessibility checker's findings."),
                (
                    "Table, Picture, Shape, Chart, Diagram, Equation, Header and footer",
                    "Shows up by itself while you work on one, with everything you can change about it.",
                ),
                ("Outline", "The headings as a map of the document."),
                ("Help (question mark)", "This guide."),
            ]),
        ],
    },
    Topic {
        group: "The buttons",
        title: "The comments column",
        body: &[Text("Comments open in a column beside the page, on the side opposite the side bar. The cross at the top of the column closes it.")],
    },
    Topic {
        group: "The buttons",
        title: "The bottom bar",
        body: &[Items(&[
            ("Page", "Which page the cursor is on and how many there are."),
            ("Words", "The number of words; right-click it to count characters instead."),
            ("Language", "The proofing language of the text at the cursor; click it to change it."),
            ("Focus", "Hide everything but the page, to write without distractions."),
            ("Views", "Switch between the page view and the reading and web views."),
            ("Zoom", "Make the page look bigger or smaller; this doesn't change the document."),
        ])],
    },
    Topic {
        group: "Adding to the page",
        title: "Blocks: ready-made pieces",
        body: &[
            Text(
                "The Blocks panel holds pieces you would otherwise build by hand: a title and subtitle, a section, a quote, a tip box, numbered steps, a table, a signature line and more.",
            ),
            Steps(&[
                "Open the Blocks panel on the rail.",
                "Click a block to add it after the paragraph the cursor is in,",
                "or drag it onto the page: a line shows where it will land.",
            ]),
        ],
    },
    Topic {
        group: "Adding to the page",
        title: "Tables, pictures and more",
        body: &[
            Text(
                "The Insert panel adds tables, pictures, icons, shapes, charts, text boxes, equations, symbols, links, dates, comments, footnotes, page breaks, headers, footers, page numbers, a cover page and a table of contents.",
            ),
            Text(
                "Click in a table and the Table panel opens by itself, with table styles, rows and columns, borders and fill. Click a picture and the Picture panel opens, with frames, color, wrapping, size and alt text.",
            ),
        ],
    },
    Topic {
        group: "Adding to the page",
        title: "Headers and footers",
        body: &[
            Text("A header runs across the top of every page and a footer across the bottom: a title, a date, page numbers."),
            Steps(&[
                "Open the Insert panel.",
                "Point at Header or Footer: an Options button shows over the tile.",
                "Click Options and pick a look, such as Title over a line or Page 1 of 3.",
                "Type in the header or footer; double-click the page body to go back to the text.",
            ]),
        ],
    },
    Topic {
        group: "The page",
        title: "Margins, size and orientation",
        body: &[
            Text("The Page part of the Format panel sets the whole document's page."),
            Steps(&[
                "Pick Portrait or Landscape.",
                "Choose Margins (Normal, Narrow, Wide…) or Custom Margins… for exact sizes.",
                "Choose the paper Size and the number of Columns.",
            ]),
        ],
    },
    Topic {
        group: "The page",
        title: "Line spacing and paragraph spacing",
        body: &[
            Text("The Paragraph part of the Format panel changes the paragraph the cursor is in, or every paragraph you select."),
            Steps(&[
                "Line spacing sets the room between lines: 1 is single, 2 is double.",
                "Add space before and Remove space after change the gap between paragraphs.",
                "Keep with the next paragraph stops a heading from sitting alone at the bottom of a page.",
            ]),
        ],
    },
    Topic {
        group: "The page",
        title: "Formatting a book for print",
        body: &[
            Text(
                "Book layout on the rail sets the document up the way most self-published books are sent to a printer: a 6 × 9 inch page, a wider margin at the binding, justified serif text with indented paragraphs, and each chapter starting on a right-hand page.",
            ),
            Steps(&[
                "Give each chapter title the Heading 1 style.",
                "Open Book layout and change anything your printer asks for: trim size, margins, font, size, line spacing, indent, how chapters start, running heads and page numbers.",
                "For the pages before chapter 1, use Front matter: a title page, a copyright page, a dedication and a table of contents, each on its own page. They are numbered i, ii, iii and chapter 1 starts at page 1.",
                "Click Apply book layout. One Undo takes it all back.",
                "Export a PDF to send to the printer.",
            ]),
            Tip(
                "Running heads show the book's title on right-hand pages and the author on left-hand ones; chapter opening pages have none, and a page left blank before a chapter stays empty.",
            ),
        ],
    },
    Topic {
        group: "Working with others",
        title: "Comments",
        body: &[
            Steps(&[
                "Select the words the comment is about.",
                "Click the comment button at the end of the format bar, or Comment in the Insert panel.",
                "Type the comment. It shows in the Comments column beside the page.",
            ]),
            Text(
                "Click a comment to jump to its words; a faint line shows which ones. The buttons on each comment edit, reply, resolve or delete it.",
            ),
        ],
    },
    Topic {
        group: "Working with others",
        title: "Track changes",
        body: &[
            Text("With Track changes on, every edit is marked so someone else can see it and keep or undo it."),
            Steps(&[
                "Open the Review panel on the rail and tick Track changes under Tracking.",
                "Edit as usual: additions are underlined, deletions struck through.",
                "Open Review changes under the box to step through them and accept or reject each, or all at once.",
            ]),
        ],
    },
    Topic {
        group: "Working with others",
        title: "Find and replace",
        body: &[Steps(&[
            "Click the magnifier at the top right, or press Ctrl+F, and type what to look for.",
            "The results list every match; click one to go to it.",
            "Find and replace… under the search box changes one word or phrase for another, one at a time or everywhere.",
        ])],
    },
    Topic {
        group: "Working with others",
        title: "The Assistant",
        body: &[
            Text(
                "The Assistant drafts, reviews and changes the document for you. It works with Claude, ChatGPT, Gemini or Kimi, or any other service that offers the common chat-completions API, including a model running on your own computer.",
            ),
            Steps(&[
                "Click the sparkles at the top of the rail.",
                "Pick the AI service and the model. For Other, type the service's address, or click Use a model on this computer.",
                "Paste your API key and click Save key (a model on your computer usually needs none).",
                "Ask in the box at the bottom, such as \"Make the introduction shorter\".",
                "When it proposes changes, read what each one does, then click Apply or Reject. Undo takes back an applied proposal in one step.",
            ]),
            Tip(
                "Apply changes without asking lets it change the document straight away. AI service and key, at the end of the panel, changes the service or removes your key.",
            ),
        ],
    },
    Topic {
        group: "Making Quill yours",
        title: "Themes, light and dark",
        body: &[
            Text(
                "The main menu (the three dots at the top right) has Theme, with twelve looks for Quill itself, and Light / Dark. Point at a theme to see a preview before you pick it.",
            ),
            Text("The Design panel on the rail is different: it sets the document's own fonts and colors, not Quill's."),
        ],
    },
    Topic {
        group: "Making Quill yours",
        title: "Change defaults",
        body: &[Text(
            "Change defaults… in the main menu opens the setup window again: the language of the menus and buttons, theme, light or dark, which side the side bar is on, the font, size and paper new documents start with, the units rulers use, and the name your comments are signed with.",
        )],
    },
    Topic {
        group: "Guides",
        title: "Format a school paper",
        body: &[
            Text("Many papers ask for double spacing, one-inch margins, a 12-point font and indented paragraphs."),
            Steps(&[
                "Press Ctrl+A to select the whole document.",
                "In the format bar, pick a plain font and set the size to 12.",
                "In the Format panel, set Line spacing to 2 and click Remove space after.",
                "Under Page, set Margins to Normal (one inch all round).",
                "Open More paragraph settings…, set Special to First line and By to 0.5 in.",
                "From the Insert panel, point at Header, click Options and pick Three parts; type your name and press Tab twice to reach the page number corner, then insert the page number there.",
            ]),
        ],
    },
    Topic {
        group: "Guides",
        title: "Add page numbers like Page 1 of 3",
        body: &[Steps(&[
            "Open the Insert panel on the rail.",
            "Point at Footer and click the Options button that shows over it.",
            "Pick Page 1 of 3. The numbers count themselves as the document grows.",
            "Double-click the body of the page to go back to writing.",
        ])],
    },
    Topic {
        group: "Guides",
        title: "Make a table of contents",
        body: &[
            Steps(&[
                "Give each section a heading style: put the cursor in it and pick Heading 1 (or Heading 2 for a part of a section) in the Styles panel.",
                "Put the cursor where the contents should go, usually after the title.",
                "Click Contents in the Insert panel, or drag the Table of contents block to that spot.",
            ]),
            Tip("After you add or rename headings, right-click the contents and update it."),
        ],
    },
    Topic {
        group: "Guides",
        title: "Make a cover page",
        body: &[Steps(&[
            "Click Cover page in the Insert panel, or drag the Cover page block to the start.",
            "Click each placeholder and type the title, subtitle and author.",
            "To start the text on its own page after it, put the cursor after the cover and click Page break.",
        ])],
    },
    Topic {
        group: "Guides",
        title: "Put text in two columns",
        body: &[
            Steps(&["Click in the document.", "In the Format panel, under Page, set Columns to Two."]),
            Tip("Columns apply to the whole document. Line spacing and pictures work in columns as they do on a full page."),
        ],
    },
    Topic {
        group: "Guides",
        title: "Wrap text around a picture",
        body: &[Steps(&[
            "Click Picture in the Insert panel and choose the image.",
            "Click the picture: the Picture panel opens.",
            "Under Place on the page, open Text wrapping… and pick Square or Tight.",
            "Drag the picture where it should sit; the text flows around it.",
            "Add alt text under Description so screen readers can describe it.",
        ])],
    },
    Topic {
        group: "Guides",
        title: "Review someone's edits",
        body: &[Steps(&[
            "Open the document they sent back.",
            "Open the Review panel on the rail and open Review changes under Tracking (tick Track changes if it is off).",
            "Use the arrows to go from one change to the next.",
            "Accept the ones to keep and reject the others, or use Accept all changes when you agree with everything.",
            "Read the comments in the Comments column and resolve each one when it is dealt with.",
        ])],
    },
    Topic {
        group: "Guides",
        title: "Make a checklist",
        body: &[Steps(&[
            "Drag the Checklist block from the Blocks panel onto the page.",
            "Type each item; press Enter for the next one.",
            "Press Enter twice to end the list.",
        ])],
    },
    Topic {
        group: "Guides",
        title: "Add dot leaders (like a table of contents)",
        body: &[
            Steps(&[
                "Open the Format panel on the side rail and click Tabs… (or double-click an existing tab stop on the horizontal ruler).",
                "Click Set to add a tab stop row (or select an existing row).",
                "Enter the Position near the right margin (for example 6.5 in on a Letter page), set Alignment to Right, and set Leader to 1 …… (dots).",
                "Click OK.",
                "Type the left text (such as a heading), press Tab, and type the right text (such as a page number).",
            ]),
            Tip("You can also insert an automatic Table of Contents from the References panel or the Blocks panel."),
        ],
    },
];

/// The window's state: open or not, the topic shown and the search text.
#[derive(Clone, Default)]
struct HelpState {
    open: bool,
    topic: usize,
    query: String,
}

fn state_id() -> egui::Id {
    egui::Id::unique("sedge.help")
}

/// Opens the window (the rail's Help button).
pub(crate) fn open(ctx: &egui::Context) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<HelpState>(state_id()).open = true);
}

/// Shows the window while it is open.
pub(crate) fn show(ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let mut st = ctx.data(|d| d.get_temp::<HelpState>(state_id())).unwrap_or_default();
    if !st.open {
        return;
    }
    let height = (ctx.content_rect().height() * 0.75).clamp(360.0, 620.0);
    let close = [FooterButton::new(tl!("Close").to_string(), DialogRole::Cancel)];
    let mut open = st.open;
    let shown = Dialog::new(tl!("Help").to_string()).id_salt("sedge.help.modal").opened(Bind::bound(&mut open)).buttons(close).show(ui, |ui, _| {
        ui.set_width(780.0);
        ui.horizontal_top(|ui| {
            list(ui, &mut st, height);
            ui.add_space(16.0);
            article(ui, st.topic, height);
        });
    });
    if !open || shown.output.closed.is_some() {
        st.open = false;
    }
    ctx.data_mut(|d| d.insert_temp(state_id(), st));
}

/// Whether topic `t` matches the search words.
fn matches(t: &Topic, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let mut text = tl!(t.title).to_lowercase();
    for part in t.body {
        match part {
            Text(s) | Tip(s) => text.push_str(&tl!(s).to_lowercase()),
            Steps(steps) => steps.iter().for_each(|s| text.push_str(&tl!(s).to_lowercase())),
            Items(items) => items.iter().for_each(|(a, b)| {
                text.push_str(&tl!(a).to_lowercase());
                text.push_str(&tl!(b).to_lowercase());
            }),
        }
    }
    q.split_whitespace().all(|w| text.contains(w))
}

/// The search box and the list of topics by group.
fn list(ui: &mut Ui, st: &mut HelpState, height: f32) {
    let k = super::kit::ink(ui);
    ui.vertical(|ui| {
        ui.set_width(250.0);
        super::capped(ui, 250.0, |ui| {
            craft::ui::text::TextField::search(tl!("Search help").to_string(), craft::ui::contract::Bind::bound(&mut st.query)).show(ui)
        });
        ui.add_space(6.0);
        egui::ScrollArea::vertical()
            .id_salt("sedge.help.list")
            .max_height(height - 40.0)
            .min_scrolled_height(height - 40.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(234.0);
                let mut group = "";
                for (i, t) in TOPICS.iter().enumerate() {
                    if !matches(t, &st.query) {
                        continue;
                    }
                    if t.group != group {
                        group = t.group;
                        super::kit::caption(ui, tl!(group));
                    }
                    let on = st.topic == i;
                    let title = tl!(t.title);
                    let w = ui.available_width();
                    let galley =
                        ui.painter().layout(title.to_string(), egui::FontId::proportional(12.5), if on { k.accent } else { k.text }, w - 16.0);
                    // The row is as tall as its title, which may wrap.
                    let (rect, response) = ui.allocate_exact_size(vec2(w, (galley.size().y + 12.0).max(28.0)), egui::Sense::click());
                    if on {
                        ui.painter().rect_filled(rect, k.radius, k.soft);
                    } else if response.hovered() {
                        ui.painter().rect_filled(rect, k.radius, k.hover);
                    }
                    ui.painter().galley(egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0), galley, k.text);
                    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, title));
                    if response.clicked() {
                        st.topic = i;
                    }
                }
            });
    });
}

/// The article of topic `i`.
fn article(ui: &mut Ui, i: usize, height: f32) {
    let k = super::kit::ink(ui);
    let Some(t) = TOPICS.get(i) else { return };
    ui.vertical(|ui| {
        egui::ScrollArea::vertical()
            .id_salt(("sedge.help.article", i))
            .max_height(height)
            .min_scrolled_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(490.0);
                ui.label(egui::RichText::new(tl!(t.group)).size(11.5).color(k.muted));
                super::heading(ui, tl!(t.title));
                ui.add_space(6.0);
                for part in t.body {
                    match part {
                        Text(s) => {
                            ui.add(egui::Label::new(egui::RichText::new(tl!(s)).size(13.0).color(k.text)).wrap());
                        }
                        Steps(steps) => {
                            for (n, s) in steps.iter().enumerate() {
                                ui.horizontal_top(|ui| {
                                    let (badge, _) = ui.allocate_exact_size(vec2(22.0, 20.0), egui::Sense::hover());
                                    ui.painter().circle_filled(badge.center(), 9.0, k.accent);
                                    ui.painter().text(
                                        badge.center(),
                                        egui::Align2::CENTER_CENTER,
                                        (n + 1).to_string(),
                                        egui::FontId::proportional(11.0),
                                        Color32::WHITE,
                                    );
                                    ui.add_space(4.0);
                                    ui.add(egui::Label::new(egui::RichText::new(tl!(s)).size(13.0).color(k.text)).wrap());
                                });
                                ui.add_space(4.0);
                            }
                        }
                        Items(items) => {
                            for (name, what) in items.iter() {
                                ui.add(egui::Label::new(egui::RichText::new(tl!(name)).size(13.0).strong().color(k.text)).wrap());
                                ui.add(egui::Label::new(egui::RichText::new(tl!(what)).size(12.5).color(k.muted)).wrap());
                                ui.add_space(6.0);
                            }
                        }
                        Tip(s) => {
                            egui::Frame::new().fill(k.soft).corner_radius(k.radius).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.add(egui::Label::new(egui::RichText::new(tl!(s)).size(12.5).color(k.text)).wrap());
                            });
                        }
                    }
                    ui.add_space(8.0);
                }
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WordApp;

    #[test]
    fn help_modal_blocks_document_wheel_scrolling() {
        let text = vec!["Line of text for scrolling.".to_string(); 80].join("\n");
        let mut app = WordApp::new(quill_engine::Session::new(quill_doc::Document::from_text(&text)), Default::default());
        let ctx = crate::test_harness::context();
        app.ctx = Some(ctx.clone());
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1440.0, 900.0));
        let step = |app: &mut WordApp, events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
            craft::ui::shell::embed::before_input(&ctx, |out| app.frame_input(out));
            let out = ctx.run_ui(input, |ui| {
                app.logic(ui.ctx());
                app.ui(ui);
            });
            out.drop_without_applying_deltas();
        };

        for _ in 0..4 {
            step(&mut app, Vec::new());
        }
        open(&ctx);
        for _ in 0..2 {
            step(&mut app, Vec::new());
        }

        let before = app.canvas.view.offset.1;
        let center = screen.center();
        step(
            &mut app,
            vec![
                egui::Event::PointerMoved(center),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: vec2(0.0, -5.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Unknown,
                    modifiers: Default::default(),
                },
            ],
        );
        for _ in 0..3 {
            step(&mut app, Vec::new());
        }

        let after = app.canvas.view.offset.1;
        assert!((after - before).abs() < 1e-3, "document scrolled behind Help modal: before={before}, after={after}");
    }
}
