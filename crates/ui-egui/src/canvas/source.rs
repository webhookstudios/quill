//! The document's pages as the page view's source: sizes from the layout, pictures rendered by the raster
//! renderer and versioned by what the pages show.

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use craft::behavior::kurbo::Size;
use craft::pages::ui::PageSource;
use craft::ui::primitives::textures::{LoadedPicture, Revision, ThumbRender, ThumbRequest, ThumbSource};
use quill_doc::{Document, Pos};
use quill_layout::DocLayout;

use super::WordApp;
use super::pages::{PageKeys, page_doc, page_render_options, page_shows, view_key};

/// A page dimension (points) safe to lay out: finite, at least 1 pt, at most `cap`.
fn dim(v: f32, cap: f32) -> f64 {
    f64::from(if v.is_finite() { v.clamp(1.0, cap) } else { 72.0 })
}

/// The pages of one pass's layout. It owns what it reads (the page view holds it while the body edits the app), so
/// the document is a copy taken for the pass: its blocks, styles and numbering are shared, not duplicated.
pub(super) struct WordPages {
    doc: Arc<Document>,
    layout: Arc<DocLayout>,
    keys: RefCell<PageKeys>,
    view: u64,
    zoom: f32,
    options: quill_render::RenderOptions,
    /// The page a drag took an object off, and the object: rendered without it.
    hidden: Option<(usize, Pos)>,
}

impl WordPages {
    /// The source of `layout` for this pass. The page fingerprints move out of the app for the pass; give them back
    /// with [`WordPages::into_keys`].
    pub(super) fn new(app: &mut WordApp, layout: &Arc<DocLayout>, dim_body: bool, hidden: Option<(usize, Pos)>) -> Self {
        let view = view_key(app, dim_body, hidden.as_ref().map(|(_, p)| p));
        let zoom = if app.session.view.read_mode { app.session.view.read_zoom } else { app.canvas.view.zoom as f32 };
        let options = page_render_options(app, dim_body);
        let doc = Arc::new(page_doc(app).clone());
        WordPages { doc, layout: layout.clone(), keys: RefCell::new(std::mem::take(&mut app.canvas.page_keys)), view, zoom, options, hidden }
    }

    /// The pass's document snapshot, shared with the accessibility describer so the pass holds one copy.
    pub(super) fn doc(&self) -> Arc<Document> {
        Arc::clone(&self.doc)
    }

    /// The page fingerprints, to put back into the canvas state.
    pub(super) fn into_keys(self) -> PageKeys {
        self.keys.into_inner()
    }
}

impl ThumbSource<usize> for WordPages {
    fn revision(&self, page: &usize, request: &ThumbRequest) -> Revision {
        let mut h = DefaultHasher::new();
        page_shows(&mut self.keys.borrow_mut(), &self.layout, *page, self.view).hash(&mut h);
        // Include settled screen density so Fit Width/Page updates 1:1 even inside the same 16 px bucket.
        ((f64::from(self.zoom) * 10_000.0).round() as u64, (request.pixels_per_point * 100.0).round() as u32).hash(&mut h);
        Revision::new(h.finish())
    }

    fn render(&self, page: &usize, request: &ThumbRequest) -> ThumbRender {
        let index = *page;
        let Some(p) = self.layout.pages.get(index) else { return ThumbRender::Blank };
        let (pw, ph) = (dim(p.w, 1e5) as f32, dim(p.h, 1e6) as f32);
        let whole = request.region.is_none();
        let (x0, y0, x1, y1) = match request.region {
            Some(r) => (r.min.x.clamp(0.0, 1.0), r.min.y.clamp(0.0, 1.0), r.max.x.clamp(0.0, 1.0), r.max.y.clamp(0.0, 1.0)),
            None => (0.0, 0.0, 1.0, 1.0),
        };
        let area = quill_geom::Rect::new(x0 * pw, y0 * ph, ((x1 - x0) * pw).max(0.01), ((y1 - y0) * ph).max(0.01));
        let longest = area.w.max(area.h);
        let cap = quill_render::MAX_SIDE as f32 / longest;
        let fit = request.side as f32 / longest;
        // Render at the exact physical device-pixel size when it falls inside the request's 16 px bucket, so
        // `Thumbnails` draws the page 1:1 on screen without GPU bilinear resampling.
        let screen = self.zoom * super::PX_PER_PT * request.pixels_per_point;
        let target_px = (longest * screen).round();
        let exact =
            target_px.is_finite() && target_px >= 1.0 && target_px <= request.side as f32 && request.side as f32 - target_px < 16.0 && screen <= fit;
        let scale = if exact { screen } else { fit };
        let scale = if scale.is_finite() { scale.clamp(0.01, cap.max(0.01)) } else { 1.0 };
        let (doc, layout) = (Arc::clone(&self.doc), Arc::clone(&self.layout));
        let mut options = self.options.clone();
        options.display.hide_object = self.hidden.as_ref().filter(|(hidden, _)| *hidden == index).map(|(_, pos)| pos.clone());
        let max_side = request.side;
        ThumbRender::Later(Box::new(move |_cancel| {
            let Some(page) = layout.pages.get(index) else { return Ok(LoadedPicture::Blank) };
            let img = if whole && exact {
                let tw = ((area.w * scale).round().max(1.0) as u32).min(max_side);
                let th = ((area.h * scale).round().max(1.0) as u32).min(max_side);
                quill_render::render_page_at(&doc, page, tw, th, scale, &options)
            } else if whole {
                quill_render::render_page(&doc, page, scale, &options)
            } else {
                quill_render::render_area(&doc, page, area, scale, &options)
            };
            // Both are premultiplied RGBA8, so the pixels go across as they are.
            Ok(LoadedPicture::Image(egui::ColorImage::from_rgba_premultiplied([img.width as usize, img.height as usize], &img.pixels)))
        }))
    }
}

impl PageSource for WordPages {
    fn page_count(&self) -> usize {
        self.layout.pages.len()
    }

    fn page_size(&self, page: usize) -> Size {
        match self.layout.pages.get(page) {
            Some(p) => Size::new(dim(p.w, 1e5), dim(p.h, 1e6)),
            None => Size::new(72.0, 72.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Services, WordApp};
    use quill_engine::Session;

    /// On-screen `WordPages` renders at the settled 1:1 physical pixel size even when
    /// `ThumbRequest::for_cell` rounds `request.side` up to a 16 px multiple.
    #[test]
    fn word_pages_renders_exact_screen_pixels_inside_bucket() {
        let mut a = WordApp::new(Session::new(quill_doc::Document::from_text("Hello")), Services::default());
        a.canvas.view.zoom = 1.0;
        let layout = a.session.layout();
        let pages = WordPages::new(&mut a, &layout, false, None);
        let size = pages.page_size(0);
        // Letter (612 x 792 pt) at 100% and 1.25x DPI: 1056 * 1.25 = 1320 px; for_cell rounds to 1328.
        let ppp = 1.25;
        let request = ThumbRequest::for_cell((size.height as f32) * super::super::PX_PER_PT, ppp);
        assert_eq!(request.side, 1328);
        let job = match pages.render(&0, &request) {
            ThumbRender::Later(job) => job,
            _ => panic!("expected background page render job"),
        };
        let cancel = craft::host::queue::Cancel::new();
        let img = match job(&cancel).unwrap() {
            LoadedPicture::Image(img) => img,
            _ => panic!("expected rendered image"),
        };
        assert_eq!(img.size, [1020, 1320], "renders 1:1 screen pixels instead of 16 px bucket size");
    }
}
