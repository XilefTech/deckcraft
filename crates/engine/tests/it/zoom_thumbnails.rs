//! `insert.zoom` thumbnails are rendered at the resolution their tiles are shown at.
//!
//! A zoom tile is a picture of the whole target slide, and a show never draws a slide wider than
//! its texture limit (4096 px). A tile `box_w` pt wide therefore occupies `box_w * 4096 / slide_w`
//! px on the widest show; a thumbnail narrower than that is stretched — a blurry mess — as soon as
//! the tile is enlarged or the deck is presented on a high-resolution display.

use std::io::Cursor;

use deckcraft_engine::Session;
use deckcraft_model::{Presentation, Shape, ShapeId, ShapeKind};
use serde_json::json;

/// The pixel width a `box_w` pt tile occupies on a show 4096 px wide.
fn show_px(box_w: f64, slide_w: f64) -> f64 {
    box_w * 4096.0 / slide_w.max(1.0)
}

/// The PNG's pixel width, read from its header.
fn png_width(bytes: &[u8]) -> u32 {
    image::ImageReader::new(Cursor::new(bytes)).with_guessed_format().expect("a picture").into_dimensions().expect("dimensions").0
}

/// Every zoom tile's thumbnail is at least as wide as the tile on a 4096 px show, and never below
/// the 480 px floor the fixed-size thumbnails used.
fn assert_fitted(doc: &Presentation, tiles: &[&Shape]) {
    assert!(!tiles.is_empty(), "the zoom inserted tiles");
    for sh in tiles {
        let box_w = sh.xfrm.expect("xfrm").w;
        let w = match &sh.kind {
            ShapeKind::Picture { fill } => png_width(&doc.media(fill.media).expect("thumbnail media").data),
            other => panic!("{} is a picture: {other:?}", sh.name),
        } as f64;
        let want = show_px(box_w, doc.slide_size.width);
        // 5% slack for the renderer's rounding.
        assert!(w >= want * 0.95, "{}: thumbnail {w:.0}px is under the tile's {want:.0}px show resolution", sh.name);
        assert!(w >= 480.0 * 0.95, "{}: thumbnail {w:.0}px falls below the 480 px floor", sh.name);
    }
}

#[test]
fn slide_zoom_thumbnail_fits_the_tiles_show_resolution() {
    let mut s = Session::with_new();
    s.execute("slide.new", &json!({"title": "Target"})).unwrap();
    s.execute("slide.go", &json!({"index": 0})).unwrap();
    let r = s.execute("insert.zoom", &json!({"slides": [1]})).unwrap();
    let doc = s.doc().unwrap().doc.clone();
    let id = ShapeId(r["ids"][0].as_u64().expect("id") as u32);
    let tiles: Vec<_> = doc.slides[0].shapes.iter().filter(|sh| sh.id == id).collect();
    assert_fitted(&doc, &tiles);
}

#[test]
fn summary_zoom_tiles_fit_their_show_resolution() {
    let mut s = Session::with_new();
    for t in ["One", "Two", "Three", "Four"] {
        s.execute("slide.new", &json!({"title": t})).unwrap();
    }
    s.execute("slide.go", &json!({"index": 0})).unwrap();
    s.execute("insert.zoom", &json!({"kind": "summary", "slides": [1, 2, 3, 4]})).unwrap();
    let doc = s.doc().unwrap().doc.clone();
    // A new Summary slide goes in front of the first part; its tiles are the zoom pictures.
    let sum = doc.slides.iter().find(|sl| sl.title().contains("Summary")).expect("the summary slide");
    let tiles: Vec<_> = sum.shapes.iter().filter(|sh| sh.name.starts_with("Summary Zoom")).collect();
    assert_eq!(tiles.len(), 4, "one tile per part");
    assert_fitted(&doc, &tiles);
}
