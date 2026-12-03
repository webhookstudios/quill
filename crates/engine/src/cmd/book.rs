//! `layout.book`: sets the document up as a printed book is usually sent to a printer or a self-publishing service:
//! a trim size, mirrored margins with room at the binding, a serif body in justified, indented paragraphs with no
//! space between them, chapters (Heading 1 paragraphs) that open on a right-hand page a third of the way down with
//! no running head or page number on that page, the book's title and author as running heads on facing pages, and
//! page numbers. Every part has a parameter, so a different house style is a matter of passing other values. One
//! undo step.

use quill_doc::para::InlineObject;
use quill_doc::props::{Align, CharProps, LineSpacing, ParaProps, TextColor};
use quill_doc::section::{Columns, HeaderSet, NumFormat, SectionStart};
use quill_doc::{Block, Paragraph, PartKind, Rgb, StoryRef};
use serde_json::{Value, json};

use crate::{CmdError, CmdResult, CommandSpec, Session, p};

/// The usual trim sizes, inches: id, width, height.
pub const TRIMS: [(&str, f32, f32); 7] = [
    ("5x8", 5.0, 8.0),
    ("5.25x8", 5.25, 8.0),
    ("5.5x8.5", 5.5, 8.5),
    ("6x9", 6.0, 9.0),
    ("6.14x9.21", 6.14, 9.21),
    ("7x10", 7.0, 10.0),
    ("8.5x11", 8.5, 11.0),
];

/// What the command does when a value is not given: the common choices for a self-published novel or nonfiction book.
pub mod defaults {
    pub const TRIM: &str = "6x9";
    /// Margins, points: inside (at the binding), outside, top, bottom.
    pub const INSIDE: f32 = 54.0;
    pub const OUTSIDE: f32 = 36.0;
    pub const TOP: f32 = 54.0;
    pub const BOTTOM: f32 = 54.0;
    pub const FONT: &str = "Garamond";
    pub const SIZE: f32 = 11.5;
    pub const LINE_SPACING: f32 = 1.2;
    /// First-line indent, points (a quarter inch).
    pub const INDENT: f32 = 18.0;
    /// Space above a chapter title on its opening page, points (about a third of a 6 × 9 page's text).
    pub const CHAPTER_DROP: f32 = 144.0;
    pub const CHAPTER_SIZE: f32 = 20.0;
}

const PARAMS: &str = r#"{"trim"?: "5x8|5.25x8|5.5x8.5|6x9|6.14x9.21|7x10|8.5x11" (default 6x9), "width"?: pt, "height"?: pt (instead of trim), "inside"?: pt (default 54: the margin at the binding), "outside"?: pt (36), "top"?: pt (54), "bottom"?: pt (54), "font"?: string (Garamond), "size"?: pt (11.5), "lineSpacing"?: multiple (1.2), "indent"?: pt (18: first-line indent; 0 for none), "justify"?: bool (true), "hyphenate"?: bool (true), "chapters"?: "right|next|none" (right: each Heading 1 opens a section on a right-hand page; next: on the next page; none: no breaks), "chapterDrop"?: pt (144), "chapterSize"?: pt (20), "runningHeads"?: bool (true: the title on right-hand pages, the author on left-hand ones), "title"?: string, "author"?: string (default: the document's own), "pageNumbers"?: "center|outside|none" (center), "frontNumbers"?: "roman|continue" (roman: the pages before the first chapter are numbered i, ii, iii with no running heads, and chapter 1 starts at page 1), "plainBlanks"?: bool (true: a page left blank so a chapter opens on the right shows no header or page number)} → what was set"#;

const FRONT_PARAMS: &str = r#"{"parts": ["title"|"copyright"|"dedication"|"contents", …] (in that order at the start of the book; default all four), "title"?: string, "subtitle"?: string, "author"?: string (default: the document's own), "year"?: number (default this year), "dedication"?: string} — each part on a page of its own, at the start of the document, before the first chapter"#;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("layout.book", "Book Layout", "Layout › Page Setup", book).params(PARAMS),
        CommandSpec::new("layout.bookFrontMatter", "Book Front Matter", "Layout › Page Setup", front_matter).params(FRONT_PARAMS),
    ]
}

/// A field showing the page number.
fn page_field() -> InlineObject {
    InlineObject::Field { instr: "PAGE".into(), result: "1".into(), locked: false, dirty: false, code: false, form: String::new() }
}

/// A header or footer part: one paragraph in `style`, aligned `align`, with `text` or the page number.
fn hf_part(s: &mut Session, kind: PartKind, style: &str, align: Align, text: Option<&str>) -> Result<u32, CmdError> {
    let mut para = Paragraph::new().styled(style);
    para.props.align = Some(align);
    match text {
        Some(t) => {
            // Running heads are set small, in capitals and letter-spaced, as books do.
            let look = CharProps { small_caps: Some(true), size: Some(9.0), spacing: Some(1.0), ..CharProps::default() };
            para.insert_text(0, t, &look)?;
        }
        None => para.insert_object(0, page_field(), &CharProps { size: Some(9.5), ..CharProps::default() })?,
    }
    Ok(s.doc.add_part(kind, vec![std::sync::Arc::new(Block::Para(para))]))
}

fn book(s: &mut Session, v: &Value) -> CmdResult {
    let pt = |k: &str, d: f32, lo: f32, hi: f32| p::f32(v, k).filter(|x| x.is_finite()).map_or(d, |x| x.clamp(lo, hi));
    let trim = p::str(v, "trim").unwrap_or(defaults::TRIM);
    let (tw, th) = match (p::f32(v, "width"), p::f32(v, "height")) {
        (Some(w), Some(h)) if w.is_finite() && h.is_finite() => (w.clamp(144.0, 1584.0), h.clamp(144.0, 1584.0)),
        _ => {
            let (_, w, h) = TRIMS.iter().find(|(id, _, _)| *id == trim).ok_or_else(|| CmdError::Params(format!("unknown trim size `{trim}`")))?;
            (w * 72.0, h * 72.0)
        }
    };
    let inside = pt("inside", defaults::INSIDE, 0.0, tw / 3.0);
    let outside = pt("outside", defaults::OUTSIDE, 0.0, tw / 3.0);
    let top = pt("top", defaults::TOP, 0.0, th / 3.0);
    let bottom = pt("bottom", defaults::BOTTOM, 0.0, th / 3.0);
    let font = p::str(v, "font").filter(|f| !f.trim().is_empty()).unwrap_or(defaults::FONT).trim().to_string();
    let size = pt("size", defaults::SIZE, 6.0, 30.0);
    let spacing = pt("lineSpacing", defaults::LINE_SPACING, 0.8, 3.0);
    let indent = pt("indent", defaults::INDENT, 0.0, 72.0);
    let justify = p::bool(v, "justify").unwrap_or(true);
    let hyphenate = p::bool(v, "hyphenate").unwrap_or(true);
    let chapters = p::str(v, "chapters").unwrap_or("right");
    if !matches!(chapters, "right" | "next" | "none") {
        return Err(CmdError::Params(format!("unknown chapters `{chapters}`: right, next or none")));
    }
    let drop = pt("chapterDrop", defaults::CHAPTER_DROP, 0.0, th / 2.0);
    let chapter_size = pt("chapterSize", defaults::CHAPTER_SIZE, 8.0, 72.0);
    let heads = p::bool(v, "runningHeads").unwrap_or(true);
    let numbers = p::str(v, "pageNumbers").unwrap_or("center");
    let front = p::str(v, "frontNumbers").unwrap_or("roman");
    if !matches!(front, "roman" | "continue") {
        return Err(CmdError::Params(format!("unknown frontNumbers `{front}`: roman or continue")));
    }
    let plain_blanks = p::bool(v, "plainBlanks").unwrap_or(true);
    if !matches!(numbers, "center" | "outside" | "none") {
        return Err(CmdError::Params(format!("unknown pageNumbers `{numbers}`: center, outside or none")));
    }
    let title = p::str(v, "title")
        .map(str::to_string)
        .filter(|t| !t.trim().is_empty())
        .or_else(|| (!s.doc.core.title.trim().is_empty()).then(|| s.doc.core.title.clone()))
        .unwrap_or_else(|| "[Book title]".into());
    let author = p::str(v, "author")
        .map(str::to_string)
        .filter(|t| !t.trim().is_empty())
        .or_else(|| (!s.doc.core.creator.trim().is_empty()).then(|| s.doc.core.creator.clone()))
        .unwrap_or_else(|| "[Author name]".into());

    // Styles: the body and the chapter titles.
    let builtin = quill_doc::StyleSheet::builtin();
    let sheet = std::sync::Arc::make_mut(&mut s.doc.styles);
    for id in ["Normal", "Heading1"] {
        if sheet.get_mut(id).is_none()
            && let Some(st) = builtin.styles.iter().find(|st| st.id == id)
        {
            sheet.styles.push(st.clone());
        }
    }
    if let Some(st) = sheet.get_mut("Normal") {
        st.chr.font = Some(font.clone());
        st.chr.size = Some(size);
        st.para.align = Some(if justify { Align::Justify } else { Align::Left });
        st.para.indent_first = Some(indent);
        st.para.indent_first_chars = None;
        st.para.space_before = Some(0.0);
        st.para.space_after = Some(0.0);
        st.para.space_before_auto = None;
        st.para.space_after_auto = None;
        st.para.line_spacing = Some(LineSpacing::Multiple(spacing));
        st.para.widow_control = Some(true);
    }
    if let Some(st) = sheet.get_mut("Heading1") {
        st.chr.font = Some(font.clone());
        st.chr.size = Some(chapter_size);
        st.chr.bold = Some(false);
        st.chr.color = Some(TextColor::Rgb(Rgb(0x1A, 0x1A, 0x1A)));
        st.para = ParaProps {
            align: Some(Align::Center),
            indent_first: Some(0.0),
            space_before: Some(drop),
            space_after: Some(36.0),
            keep_next: Some(true),
            // A chapter that cannot get its own section still starts on a new page.
            page_break_before: Some(chapters != "none"),
            ..st.para.clone()
        };
    }
    s.doc.settings.mirror_margins = true;
    s.doc.settings.auto_hyphenation = hyphenate;
    s.doc.settings.even_odd_headers = heads || numbers == "outside";

    // Chapters: each Heading 1 after the first block ends the section before it, so it opens its own section (with
    // no header or footer on its first page), on a right-hand page when asked. The paragraph after a chapter title
    // starts flush, as books set it.
    let mut chapter_breaks = 0;
    let heading_at = |b: &Block| matches!(b, Block::Para(p) if p.props.style.as_deref() == Some("Heading1"));
    let starts: Vec<usize> = s.doc.body.iter().enumerate().filter(|(_, b)| heading_at(b)).map(|(i, _)| i).collect();
    for &i in &starts {
        if let Some(Block::Para(next)) = s.doc.body.get_mut(i + 1).map(std::sync::Arc::make_mut) {
            next.props.indent_first = Some(0.0);
            next.props.indent_first_chars = None;
        }
    }
    if chapters != "none" {
        for &i in &starts {
            if i == 0 {
                continue;
            }
            if let Some(Block::Para(prev)) = s.doc.body.get_mut(i - 1).map(std::sync::Arc::make_mut)
                && prev.section.is_none()
            {
                // Filled in with the book's section settings below.
                prev.section = Some(Box::default());
                chapter_breaks += 1;
            }
            // The section break turns the page: the heading's own page break would add a blank one.
            if let Some(Block::Para(h)) = s.doc.body.get_mut(i).map(std::sync::Arc::make_mut) {
                h.props.page_break_before = Some(false);
            }
        }
    }

    // Running heads and page numbers: the title on right-hand (odd) pages, the author on left-hand (even) ones.
    let num = |side: Align| (numbers != "none").then_some(side);
    let (odd_num, even_num) = match numbers {
        "outside" => (num(Align::Right), num(Align::Left)),
        _ => (num(Align::Center), num(Align::Center)),
    };
    let header_odd = if heads { Some(hf_part(s, PartKind::Header, "Header", Align::Center, Some(&title))?) } else { None };
    let header_even = if heads { Some(hf_part(s, PartKind::Header, "Header", Align::Center, Some(&author))?) } else { None };
    let footer_odd = match odd_num {
        Some(a) => Some(hf_part(s, PartKind::Footer, "Footer", a, None)?),
        None => None,
    };
    let footer_even = match even_num {
        Some(a) => Some(hf_part(s, PartKind::Footer, "Footer", a, None)?),
        None => None,
    };

    let start = match chapters {
        "right" => SectionStart::OddPage,
        _ => SectionStart::NextPage,
    };
    let apply = |sp: &mut quill_doc::section::SectionProps| {
        sp.page_w = tw;
        sp.page_h = th;
        sp.landscape = false;
        sp.margin_left = inside;
        sp.margin_right = outside;
        sp.margin_top = top;
        sp.margin_bottom = bottom;
        sp.gutter = 0.0;
        sp.header = (top * 0.5).max(18.0);
        sp.footer = (bottom * 0.5).max(18.0);
        sp.columns = Columns { count: 1, ..sp.columns.clone() };
        sp.start = start;
        sp.title_page = true;
        sp.headers = HeaderSet { default: header_odd, first: None, even: header_even };
        sp.footers = HeaderSet { default: footer_odd, first: None, even: footer_even };
    };
    let ends: Vec<usize> = s.doc.sections().iter().map(|(e, _)| *e).collect();
    let count = ends.len();
    for e in ends {
        apply(s.doc.section_mut(e));
    }
    apply(&mut s.doc.last_section);
    // The front matter (everything before the first chapter, when it is a section of its own): numbered i, ii, iii,
    // without running heads; chapter 1 starts again at page 1.
    let front_pages = front == "roman" && chapters != "none" && starts.first().is_some_and(|&i| i > 0) && count > 1;
    if front_pages {
        let ends: Vec<usize> = s.doc.sections().iter().map(|(e, _)| *e).collect();
        if let (Some(&f), Some(&c)) = (ends.first(), ends.get(1)) {
            let fm = s.doc.section_mut(f);
            fm.page_num_format = NumFormat::LowerRoman;
            fm.page_num_start = Some(1);
            fm.headers = HeaderSet::default();
            let ch = s.doc.section_mut(c);
            ch.page_num_format = NumFormat::Decimal;
            ch.page_num_start = Some(1);
        }
    }
    // Blank filler pages without a header or page number: a document property, so it is saved with the book.
    s.doc.custom_props.retain(|c| c.name != quill_layout::PLAIN_BLANKS);
    if plain_blanks {
        s.doc.custom_props.push(quill_doc::CustomProp {
            name: quill_layout::PLAIN_BLANKS.into(),
            kind: "lpwstr".into(),
            value: "plain".into(),
            link_target: None,
            odf_user_field: false,
        });
    }
    s.touch();
    Ok(json!({
        "width": tw, "height": th, "inside": inside, "outside": outside, "top": top, "bottom": bottom,
        "font": font, "size": size, "lineSpacing": spacing, "indent": indent,
        "chapters": starts.len(), "chapterBreaks": chapter_breaks, "sections": count, "romanFrontMatter": front_pages,
    }))
}

/// A paragraph in `style` with `text`, aligned `align`, with space above it.
fn line(style: &str, text: &str, align: Align, above: f32, look: CharProps) -> Result<std::sync::Arc<Block>, CmdError> {
    let mut para = Paragraph::new().styled(style);
    para.insert_text(0, text, &look)?;
    para.props.align = Some(align);
    para.props.indent_first = Some(0.0);
    if above > 0.0 {
        para.props.space_before = Some(above);
    }
    Ok(std::sync::Arc::new(Block::Para(para)))
}

/// `layout.bookFrontMatter`: the pages before the first chapter, each on a page of its own at the start of the book: a
/// title page (title, subtitle, author), a copyright page, a dedication and a table of contents. One undo step.
fn front_matter(s: &mut Session, v: &Value) -> CmdResult {
    use chrono::Datelike as _;
    let parts: Vec<String> = match v.get("parts").and_then(Value::as_array) {
        Some(list) => list.iter().filter_map(|p| p.as_str().map(str::to_string)).collect(),
        None => ["title", "copyright", "dedication", "contents"].iter().map(|s| s.to_string()).collect(),
    };
    if let Some(bad) = parts.iter().find(|p| !matches!(p.as_str(), "title" | "copyright" | "dedication" | "contents")) {
        return Err(CmdError::Params(format!("unknown front matter part `{bad}`: title, copyright, dedication or contents")));
    }
    if parts.is_empty() {
        return Err(CmdError::Params("name at least one part".into()));
    }
    let text =
        |k: &str, fallback: &str| p::str(v, k).map(str::trim).filter(|t| !t.is_empty()).map(str::to_string).unwrap_or_else(|| fallback.to_string());
    let doc_title = if s.doc.core.title.trim().is_empty() { "[Book title]".to_string() } else { s.doc.core.title.clone() };
    let doc_author = if s.doc.core.creator.trim().is_empty() { "[Author name]".to_string() } else { s.doc.core.creator.clone() };
    let title = text("title", &doc_title);
    let author = text("author", &doc_author);
    let subtitle = text("subtitle", "");
    let year = p::u64(v, "year").map_or_else(|| chrono::Local::now().year().to_string(), |y| y.to_string());
    let plain = CharProps::default();
    let small = CharProps { size: Some(9.5), ..CharProps::default() };
    let mut blocks: Vec<std::sync::Arc<Block>> = Vec::new();
    let mut toc_at = None;
    for part in &parts {
        let start = blocks.len();
        match part.as_str() {
            "title" => {
                blocks.push(line("Title", &title, Align::Center, 144.0, plain.clone())?);
                if !subtitle.is_empty() {
                    blocks.push(line("Subtitle", &subtitle, Align::Center, 12.0, plain.clone())?);
                }
                blocks.push(line("Normal", &author, Align::Center, 72.0, CharProps { size: Some(14.0), ..CharProps::default() })?);
            }
            "copyright" => {
                let rows = [
                    format!("Copyright © {year} {author}"),
                    "All rights reserved. No part of this book may be reproduced in any form without written permission from the author, except for brief quotations in reviews.".to_string(),
                    "ISBN: [000-0-00-000000-0]".to_string(),
                    "First edition".to_string(),
                ];
                for (i, row) in rows.iter().enumerate() {
                    // The copyright notice sits low on the page, as books set it.
                    blocks.push(line("Normal", row, Align::Left, if i == 0 { 360.0 } else { 8.0 }, small.clone())?);
                }
            }
            "dedication" => {
                let words = text("dedication", "For [name]");
                blocks.push(line("Normal", &words, Align::Center, 180.0, CharProps { italic: Some(true), ..CharProps::default() })?);
            }
            _ => {
                // The table (with its own title) goes in once the pages are in place.
                toc_at = Some(blocks.len());
                blocks.push(line("Normal", "", Align::Left, 0.0, plain.clone())?);
            }
        }
        // Every part after the first starts a page of its own. Space above the first line of a page is dropped, as
        // Word drops it, so a part set low on its page starts with an empty line that takes the page break.
        if start > 0 && part != "contents" {
            let lowered = matches!(blocks.get(start).map(|b| &**b), Some(Block::Para(p)) if p.props.space_before.unwrap_or(0.0) > 0.0);
            if lowered {
                let mut opener = Paragraph::new().styled("Normal");
                opener.props.page_break_before = Some(true);
                opener.props.space_after = Some(0.0);
                blocks.insert(start, std::sync::Arc::new(Block::Para(opener)));
                if let Some(at) = toc_at.filter(|&t| t >= start) {
                    toc_at = Some(at + 1);
                }
            } else if let Some(Block::Para(p)) = blocks.get_mut(start).map(std::sync::Arc::make_mut) {
                p.props.page_break_before = Some(true);
            }
        }
    }
    // The first chapter starts on a page after the front matter.
    let n = blocks.len();
    if let Some(Block::Para(p)) = s.doc.body.first_mut().map(std::sync::Arc::make_mut) {
        p.props.page_break_before = Some(true);
    }
    for (i, b) in blocks.into_iter().enumerate() {
        s.doc.body.insert(i, b);
    }
    if let Some(at) = toc_at {
        let original = s.doc.body.len() - n;
        s.sel = crate::Selection::caret(quill_doc::Pos { story: StoryRef::Body, path: quill_doc::Path(vec![at as u32]), off: 0 });
        s.run("references.toc", &json!({"levels": 2}))?;
        // The table's title starts its page (unless it is the first page), and the empty line it went in goes.
        let first_original = s.doc.body.len() - original;
        if let Some(Block::Para(p)) = first_original.checked_sub(1).and_then(|i| s.doc.body.get(i)).map(|b| &**b)
            && p.is_empty()
            && p.section.is_none()
        {
            s.doc.body.remove(first_original - 1);
        }
        if at > 0
            && let Some(i) = s.doc.body.iter().position(|b| matches!(&**b, Block::Para(p) if p.props.style.as_deref() == Some("TOCHeading")))
            && let Some(Block::Para(p)) = s.doc.body.get_mut(i).map(std::sync::Arc::make_mut)
        {
            p.props.page_break_before = Some(true);
        }
    }
    s.sel = crate::Selection::caret(s.doc.start_of(StoryRef::Body));
    s.touch();
    Ok(json!({ "parts": parts, "paragraphs": n }))
}

#[cfg(test)]
mod tests {
    use quill_doc::{Block, Document};
    use serde_json::json;

    use crate::Session;

    fn book_doc() -> Session {
        let mut s = Session::new(Document::from_text("Title page\nChapter One\nIt was a dark night.\nMore text.\nChapter Two\nMorning came."));
        for i in [1usize, 4] {
            s.run("caret.set", &json!({"pos": {"story": "body", "path": [i], "off": 0}})).unwrap();
            s.run("para.style", &json!({"style": "Heading1"})).unwrap();
        }
        s
    }

    /// Each chapter opens its own section on a right-hand page, the paragraph after its title is not indented, and
    /// the pages take the trim size and mirrored margins.
    #[test]
    fn chapters_open_their_own_right_hand_sections() {
        let mut s = book_doc();
        let before = s.doc.sections().len();
        s.run("layout.book", &json!({})).unwrap();
        let sections = s.doc.sections();
        assert!(sections.len() > before, "the chapters became sections");
        assert!(sections.iter().all(|(_, sp)| sp.title_page && sp.page_w < sp.page_h), "no running head on chapter openers, portrait pages");
        assert!(s.doc.settings.mirror_margins);
        let body_after = |i: usize| match &*s.doc.body[i] {
            Block::Para(p) => p.props.indent_first,
            _ => None,
        };
        assert_eq!(body_after(2), Some(0.0), "the first paragraph of a chapter starts flush");
    }

    /// Nothing but the trim changes when a different size is asked for, and the whole layout is one undo step.
    #[test]
    fn a_different_trim_and_one_undo_step() {
        let mut s = book_doc();
        let w0 = s.doc.last_section.page_w;
        s.run("layout.book", &json!({"trim": "5x8"})).unwrap();
        let small = s.doc.last_section.page_w;
        assert!(small < w0, "a 5 × 8 page is narrower than the starting page");
        s.run("edit.undo", &json!({})).unwrap();
        assert!((s.doc.last_section.page_w - w0).abs() < 0.01, "one undo puts the page back");
        assert!(s.run("layout.book", &json!({"trim": "huge"})).is_err(), "an unknown trim is refused");
    }

    /// Front matter goes before the first chapter, each part on a page of its own; laid out as a book, those pages are
    /// numbered i, ii, iii and chapter 1 starts again at page 1, and blank filler pages are marked to stay plain.
    #[test]
    fn front_matter_is_numbered_in_roman_and_chapter_one_starts_at_one() {
        use quill_doc::section::NumFormat;
        let mut s = book_doc();
        let before = s.doc.body.len();
        s.run("layout.bookFrontMatter", &json!({"parts": ["title", "copyright", "dedication"], "title": "Night", "author": "A. Writer"})).unwrap();
        assert!(s.doc.body.len() > before, "the front matter was added");
        assert!(s.doc.plain_text(quill_doc::StoryRef::Body).starts_with("Night"), "the title page comes first");
        let r = s.run("layout.book", &json!({})).unwrap();
        assert_eq!(r["romanFrontMatter"], true, "{r}");
        let sections = s.doc.sections();
        assert_eq!(sections[0].1.page_num_format, NumFormat::LowerRoman);
        assert_eq!(sections[1].1.page_num_start, Some(1), "chapter 1 starts at page 1");
        assert!(s.doc.custom_props.iter().any(|c| c.name == quill_layout::PLAIN_BLANKS));
        assert!(s.run("layout.bookFrontMatter", &json!({"parts": ["preface"]})).is_err(), "an unknown part is refused");
    }

    /// A page left blank so a chapter opens on the right shows no running head or page number; with `plainBlanks`
    /// off it shows them, as Word does.
    #[test]
    fn blank_filler_pages_stay_plain() {
        for plain in [true, false] {
            let mut s = book_doc();
            s.run("layout.book", &json!({ "plainBlanks": plain, "frontNumbers": "continue" })).unwrap();
            let layout = s.layout();
            let pages = &layout.pages;
            let blank = pages
                .iter()
                .enumerate()
                .find(|(i, p)| *i + 1 < pages.len() && !p.items.iter().any(|it| matches!(it, quill_layout::Placed::Lines { .. })));
            let (_, page) = blank.expect("a chapter opening on the right leaves a blank page");
            assert_eq!(page.header_story.is_none() && page.footer_story.is_none(), plain, "plainBlanks {plain}");
        }
    }
}
