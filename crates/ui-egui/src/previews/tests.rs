use super::*;

/// #817: equation pictures were black on white; they are now an ink mask (white, transparent paper).
#[test]
fn math_pictures_are_ink_masks() {
    use quill_doc::math::parse_linear;
    let img = math_image(&parse_linear("x/y"), false, 12.0, 40.0, 34.0, 1.0).expect("renders");
    assert!(img.pixels.iter().any(|p| p.a() == 0), "paper is transparent");
    assert!(img.pixels.iter().any(|p| p.a() > 0), "ink is kept");
    assert!(img.pixels.iter().all(|p| *p == egui::Color32::from_white_alpha(p.a())), "ink is white, to be tinted");
}

#[test]
fn ink_mask_keeps_the_ink_and_drops_the_paper() {
    let mut img = egui::ColorImage::new([3, 1], vec![egui::Color32::WHITE, egui::Color32::BLACK, egui::Color32::from_gray(128)]);
    ink_mask(&mut img);
    assert_eq!(img.pixels[0].a(), 0, "paper becomes transparent");
    assert_eq!(img.pixels[1], egui::Color32::from_white_alpha(255), "full ink stays opaque");
    assert_eq!(img.pixels[2].a(), 127, "antialiased ink keeps its coverage");
}

/// #5957: a style drawn in a fallback face before its font was installed is drawn again once a font is
/// added: the style revision follows the font generation.
#[test]
fn the_style_revision_follows_the_font_generation() {
    let mut app = WordApp::new(quill_engine::Session::new(Document::new()), Default::default());
    let before = style_revision(&mut app, Mode::Light);
    assert_eq!(before, style_revision(&mut app, Mode::Light), "the same inputs keep the pictures");
    // Source Sans 3 renamed (same length), so the font is new to the database.
    let mut data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/SourceSans3-Regular.ttf")).unwrap();
    let utf16 = |s: &str| s.encode_utf16().flat_map(u16::to_be_bytes).collect::<Vec<u8>>();
    for (from, to) in [(utf16("Source Sans 3"), utf16("Revprobe Sans")), (b"Source Sans 3".to_vec(), b"Revprobe Sans".to_vec())] {
        let mut i = 0;
        while let Some(at) = data[i..].windows(from.len()).position(|w| w == from) {
            data[i + at..i + at + to.len()].copy_from_slice(&to);
            i += at + to.len();
        }
    }
    // `add_font` adds faces quietly; `add_document_fonts` is the path that bumps the generation, as a document's
    // embedded fonts do.
    assert!(quill_fonts::FontDb::global().add_document_fonts(vec![(data, "Revprobe Sans".to_string())]) > 0, "the font is added");
    assert_ne!(before, style_revision(&mut app, Mode::Light), "a new font draws the previews again");
}

#[test]
fn font_sample_shows_small_caps_and_the_script_mark() {
    let white = quill_doc::Rgb(255, 255, 255);
    let plain = CharProps { size: Some(20.0), ..Default::default() };
    let draw = |p: &CharProps, mark, dark| font_sample("AaBbYyZz", p, mark, (200.0, 40.0, 1.0), white, dark).map(|i| i.pixels);
    let small = CharProps { small_caps: Some(true), ..plain.clone() };
    assert_ne!(draw(&plain, None, false), draw(&small, None, false), "small caps change the sample");
    let sup = Some(quill_doc::props::VertAlign::Superscript);
    assert_ne!(draw(&plain, None, false), draw(&plain, sup, false), "the mark is drawn");
    assert_ne!(draw(&plain, None, false), draw(&plain, None, true), "Switch Modes transforms the preview");
}

fn ink_y_span(img: &egui::ColorImage, ink_max_channel: u8) -> usize {
    let w = img.width();
    let h = img.height();
    let (mut y_min, mut y_max) = (h, 0);
    for y in 0..h {
        for x in 0..w {
            let p = img.pixels[y * w + x];
            if p.r() <= ink_max_channel && p.g() <= ink_max_channel && p.b() <= ink_max_channel {
                y_min = y_min.min(y);
                y_max = y_max.max(y);
            }
        }
    }
    if y_max >= y_min { y_max - y_min + 1 } else { 0 }
}

#[test]
fn structure_tile_has_opaque_white_ground_larger_ink_and_fits_matrices() {
    use quill_doc::math::parse_linear;
    let sin_nodes = parse_linear("sin⁡⬚");
    let small_mask = math_image(&sin_nodes, true, 14.0, 128.0, 119.5, 1.0).expect("renders small");
    let small = paint_mask_on_paper(small_mask, Color32::BLACK, Color32::WHITE);

    let large_mask = math_image_fitted(&sin_nodes, true, 36.0, 128.0, 119.5, 1.0).expect("renders large");
    let large = paint_mask_on_paper(large_mask, Color32::BLACK, Color32::WHITE);

    assert!(large.pixels.iter().all(|p| p.a() == 255), "opaque paper prevents checkerboard bleed");
    assert_eq!(large.pixels[0], Color32::WHITE, "corners are pure white paper");
    assert!(large.pixels.iter().any(|p| p.r() < 64 && p.g() < 64 && p.b() < 64), "dark ink is present");
    assert!(
        ink_y_span(&large, 128) * 2 >= ink_y_span(&small, 128) * 3,
        "larger preview significantly increases ink height (small={}, large={})",
        ink_y_span(&small, 128),
        ink_y_span(&large, 128)
    );

    let matrix_nodes = parse_linear("■(⬚&⬚&⬚@⬚&⬚&⬚@⬚&⬚&⬚)");
    let matrix_mask = math_image_fitted(&matrix_nodes, true, 36.0, 128.0, 119.5, 1.0).expect("renders matrix");
    let matrix = paint_mask_on_paper(matrix_mask, Color32::BLACK, Color32::WHITE);
    let top_row_clear = (0..matrix.width()).all(|x| matrix.pixels[x] == Color32::WHITE);
    let bottom_start = (matrix.height() - 1) * matrix.width();
    let bottom_row_clear = (0..matrix.width()).all(|x| matrix.pixels[bottom_start + x] == Color32::WHITE);
    assert!(top_row_clear && bottom_row_clear, "fitted matrix keeps clean top/bottom margins inside tile");
}
