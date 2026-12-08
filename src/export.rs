//! Rasterizes a page to PNG, and measures text with the same font used for export.

use std::path::Path;

use anyhow::{anyhow, Context, Result};
use tiny_skia::{IntRect, Pixmap, Transform};

use crate::model::{Object, Page, Rect, Shape, WebKind};
use crate::render::draw_page;

pub use crate::fonts::{measure_text, LINE_HEIGHT};

pub fn render_page(page: &Page) -> Result<Pixmap> {
    let mut pixmap = Pixmap::new(page.width.max(1), page.height.max(1))
        .ok_or_else(|| anyhow!("canvas size {}x{} is too large", page.width, page.height))?;
    draw_page(&mut pixmap, page, Transform::identity(), 1.0, true);
    Ok(pixmap)
}

/// Writes the page to `path` in the format named by its extension.
pub fn export_image(page: &Page, path: &Path) -> Result<()> {
    save_pixmap(&render_page(page)?, path)
}

/// Writes slice images and a hotspot image map beside an exported image.
/// Returns how many extra files were written.
pub fn export_web(page: &Page, path: &Path) -> Result<usize> {
    let shapes: Vec<(&Object, WebKind, &str)> = page
        .layers
        .iter()
        .filter(|l| l.visible)
        .flat_map(|l| l.objects.iter())
        .filter(|o| o.visible)
        .filter_map(|o| match &o.shape {
            Shape::Web { kind, url } => Some((o, *kind, url.as_str())),
            _ => None,
        })
        .collect();
    if shapes.is_empty() {
        return Ok(0);
    }
    let stem = path.file_stem().map_or_else(|| "export".into(), |s| s.to_string_lossy().into_owned());
    let extension = path.extension().map_or_else(|| "png".into(), |e| e.to_string_lossy().into_owned());
    let pixmap = render_page(page)?;
    let mut written = 0;
    for (object, _, _) in shapes.iter().filter(|(_, kind, _)| *kind == WebKind::Slice) {
        let Some(area) = page.rect().intersect(object.bounds) else { continue };
        let crop = IntRect::from_xywh(area.x.round() as i32, area.y.round() as i32, area.w.round().max(1.0) as u32, area.h.round().max(1.0) as u32);
        let Some(piece) = crop.and_then(|c| pixmap.clone_rect(c)) else { continue };
        written += 1;
        save_pixmap(&piece, &path.with_file_name(format!("{stem}_slice{written}.{extension}")))?;
    }
    let hotspots: Vec<_> = shapes.iter().filter(|(_, kind, _)| *kind == WebKind::Hotspot).collect();
    if !hotspots.is_empty() {
        let image = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let html = image_map(&image, page, hotspots.iter().map(|(object, _, url)| (object.bounds, object.name.as_str(), *url)));
        let target = path.with_file_name(format!("{stem}_map.html"));
        std::fs::write(&target, html).with_context(|| format!("could not write {}", target.display()))?;
        written += 1;
    }
    Ok(written)
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

fn image_map<'a>(image: &str, page: &Page, areas: impl Iterator<Item = (Rect, &'a str, &'a str)>) -> String {
    let mut html = format!(
        "<!doctype html>\n<img src=\"{}\" width=\"{}\" height=\"{}\" usemap=\"#map\" alt=\"\">\n<map name=\"map\">\n",
        escape_html(image),
        page.width,
        page.height
    );
    for (b, name, url) in areas {
        let href = if url.is_empty() { "#" } else { url };
        html.push_str(&format!(
            "  <area shape=\"rect\" coords=\"{},{},{},{}\" href=\"{}\" alt=\"{}\">\n",
            b.x.round() as i32,
            b.y.round() as i32,
            b.right().round() as i32,
            b.bottom().round() as i32,
            escape_html(href),
            escape_html(name)
        ));
    }
    html.push_str("</map>\n");
    html
}

fn save_pixmap(pixmap: &Pixmap, path: &Path) -> Result<()> {
    let extension = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if extension == "png" {
        return pixmap.save_png(path).with_context(|| format!("could not write {}", path.display()));
    }
    let mut rgba = Vec::with_capacity(pixmap.data().len());
    for px in pixmap.pixels() {
        let c = px.demultiply();
        rgba.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    let image = image::RgbaImage::from_raw(pixmap.width(), pixmap.height(), rgba)
        .ok_or_else(|| anyhow!("rendered image has an invalid size"))?;
    let result = if matches!(extension.as_str(), "jpg" | "jpeg") {
        flatten_on_white(&image).save(path)
    } else {
        image.save(path)
    };
    result.with_context(|| format!("could not write {}", path.display()))
}

/// JPEG has no alpha channel, so transparency is composited over white.
fn flatten_on_white(image: &image::RgbaImage) -> image::RgbImage {
    let (w, h) = image.dimensions();
    image::RgbImage::from_fn(w, h, |x, y| {
        let [r, g, b, a] = image.get_pixel(x, y).0;
        let alpha = a as f32 / 255.0;
        let over = |c: u8| (c as f32 * alpha + 255.0 * (1.0 - alpha)).round() as u8;
        image::Rgb([over(r), over(g), over(b)])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bitmap::Bitmap;
    use crate::model::{Color, Rect, Stroke, TextStyle, Vec2};
    use ab_glyph::Font;

    fn page() -> Page {
        Page::new("t", 40, 40)
    }

    fn rgba(p: &Pixmap, x: u32, y: u32) -> (u8, u8, u8, u8) {
        let c = p.pixel(x, y).unwrap().demultiply();
        (c.red(), c.green(), c.blue(), c.alpha())
    }

    fn red_box(x: f32, w: f32) -> Object {
        Object {
            id: 1,
            name: "box".into(),
            shape: Shape::Rect { radius: 0.0 },
            bounds: Rect { x, y: 0.0, w, h: 40.0 },
            points: vec![],
            fill: Some(Color::rgb(255, 0, 0)),
            stroke: None,
            opacity: 1.0,
            visible: true,
            locked: false,
            look: Default::default(),
        }
    }

    #[test]
    fn fills_canvas_and_object() {
        let mut p = page();
        p.layers[0].objects.push(red_box(0.0, 20.0));
        let img = render_page(&p).unwrap();
        assert_eq!(rgba(&img, 5, 20), (255, 0, 0, 255));
        assert_eq!(rgba(&img, 30, 20), (255, 255, 255, 255));
    }

    #[test]
    fn transparent_canvas_stays_transparent() {
        let mut p = page();
        p.canvas = None;
        assert_eq!(rgba(&render_page(&p).unwrap(), 10, 10).3, 0);
    }

    #[test]
    fn hidden_layers_and_objects_are_not_exported() {
        let mut p = page();
        let mut o = red_box(0.0, 40.0);
        o.visible = false;
        p.layers[0].objects.push(o);
        assert_eq!(rgba(&render_page(&p).unwrap(), 5, 5), (255, 255, 255, 255));
        p.layers[0].objects[0].visible = true;
        p.layers[0].visible = false;
        assert_eq!(rgba(&render_page(&p).unwrap(), 5, 5), (255, 255, 255, 255));
    }

    #[test]
    fn opacity_blends_with_canvas() {
        let mut p = page();
        let mut o = red_box(0.0, 40.0);
        o.opacity = 0.5;
        p.layers[0].objects.push(o);
        let (r, g, _, a) = rgba(&render_page(&p).unwrap(), 20, 20);
        assert_eq!((r, a), (255, 255));
        assert!((120..=135).contains(&g), "g was {g}");
    }

    #[test]
    fn stroke_is_painted_on_open_path() {
        let mut p = page();
        let mut o = red_box(0.0, 40.0);
        o.shape = Shape::Line;
        o.fill = None;
        o.points = vec![crate::model::v2(0.0, 20.0), crate::model::v2(40.0, 20.0)];
        o.stroke = Some(Stroke { color: Color::BLACK, width: 4.0 });
        p.layers[0].objects.push(o);
        let img = render_page(&p).unwrap();
        assert_eq!(rgba(&img, 20, 20), (0, 0, 0, 255));
        assert_eq!(rgba(&img, 20, 5), (255, 255, 255, 255));
    }

    #[test]
    fn png_file_is_written_with_page_size() {
        let path = std::env::temp_dir().join("emberframe_export_test.png");
        export_image(&page(), &path).unwrap();
        let img = Pixmap::load_png(&path).unwrap();
        assert_eq!((img.width(), img.height()), (40, 40));
        std::fs::remove_file(path).ok();
    }

    fn green_bitmap() -> Object {
        let pixels = [0u8, 255, 0, 255].repeat(20 * 20);
        Object::new_bitmap(9, "g", Bitmap::from_rgba(20, 20, pixels).unwrap(), 10.0, 10.0)
    }

    #[test]
    fn bitmap_is_drawn_at_its_bounds() {
        let mut p = page();
        p.layers[0].objects.push(green_bitmap());
        let img = render_page(&p).unwrap();
        assert_eq!(rgba(&img, 20, 20), (0, 255, 0, 255));
        assert_eq!(rgba(&img, 5, 5), (255, 255, 255, 255));
    }

    #[test]
    fn scaled_bitmap_covers_scaled_bounds() {
        let mut p = page();
        let mut o = green_bitmap();
        o.set_bounds(Rect { x: 0.0, y: 0.0, w: 40.0, h: 40.0 });
        p.layers[0].objects.push(o);
        assert_eq!(rgba(&render_page(&p).unwrap(), 36, 36), (0, 255, 0, 255));
    }

    #[test]
    fn jpeg_export_flattens_transparency_on_white() {
        let path = std::env::temp_dir().join("emberframe_export_test.jpg");
        let mut p = page();
        p.canvas = None;
        export_image(&p, &path).unwrap();
        let decoded = image::open(&path).unwrap().to_rgb8();
        assert!(decoded.get_pixel(20, 20).0.iter().all(|c| *c > 250));
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn web_areas_stay_out_of_the_image_but_produce_files() {
        let dir = std::env::temp_dir().join("emberframe_web_export_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("site.png");
        let mut p = page();
        let before = rgba(&render_page(&p).unwrap(), 5, 5);
        p.layers[0].objects.push(Object::new_web(7, WebKind::Slice, Rect { x: 0.0, y: 0.0, w: 10.0, h: 20.0 }));
        let mut hotspot = Object::new_web(8, WebKind::Hotspot, Rect { x: 5.0, y: 6.0, w: 10.0, h: 10.0 });
        hotspot.shape = Shape::Web { kind: WebKind::Hotspot, url: "https://example.com/?a=1&b=2".into() };
        p.layers[0].objects.push(hotspot);
        assert_eq!(rgba(&render_page(&p).unwrap(), 5, 5), before);
        assert_eq!(export_web(&p, &path).unwrap(), 2);
        let slice = Pixmap::load_png(dir.join("site_slice1.png")).unwrap();
        assert_eq!((slice.width(), slice.height()), (10, 20));
        let html = std::fs::read_to_string(dir.join("site_map.html")).unwrap();
        assert!(html.contains("coords=\"5,6,15,16\""));
        assert!(html.contains("a=1&amp;b=2"));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn filled_open_path_keeps_its_fill() {
        let mut p = page();
        let mut piece = Object::new_web(9, WebKind::Slice, Rect::default());
        piece.shape = Shape::Path { closed: false };
        piece.points = vec![
            Vec2 { x: 0.0, y: 0.0 },
            Vec2 { x: 39.0, y: 0.0 },
            Vec2 { x: 39.0, y: 39.0 },
            Vec2 { x: 0.0, y: 39.0 },
        ];
        piece.fill = Some(Color::rgb(0, 255, 0));
        p.layers[0].objects.push(piece);
        assert_eq!(rgba(&render_page(&p).unwrap(), 20, 20), (0, 255, 0, 255));
    }

    #[test]
    fn no_web_areas_means_no_extra_files() {
        assert_eq!(export_web(&page(), Path::new("unused.png")).unwrap(), 0);
    }

    #[test]
    fn unknown_extension_reports_an_error() {
        let path = std::env::temp_dir().join("emberframe_export_test.nope");
        assert!(export_image(&page(), &path).is_err());
    }

    #[test]
    fn text_is_measured_at_em_size() {
        let Some(face) = crate::fonts::face(&TextStyle::default()) else { return };
        let f = face.font;
        let id = f.glyph_id('H');
        let upem = f.units_per_em().unwrap();
        let expected = 4.0 * f.h_advance_unscaled(id) / upem * 100.0;
        let (width, _) = measure_text("HHHH", 100.0);
        assert!((width - expected).abs() < 0.5, "width {width}, expected {expected}");
    }

    #[test]
    fn measure_grows_with_lines() {
        let (_, one) = measure_text("a", 10.0);
        let (_, two) = measure_text("a\nb", 10.0);
        assert!(two > one);
    }
}
