//! Font families, text measuring and glyph outlines for export and Convert to Paths.
//!
//! The canvas draws text through GPUI by family name; everything that needs exact
//! glyph shapes reads the same Windows font files here.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use ab_glyph::{Font, FontVec, OutlineCurve, PxScale, ScaleFont};

use crate::model::{v2, TextStyle, Vec2};

pub const DEFAULT_FAMILY: &str = "Segoe UI";
pub const LINE_HEIGHT: f32 = 1.2;
/// Slant used when a family has no italic face of its own.
const SYNTHETIC_SLANT: f32 = 0.2;

/// Family name with its regular, bold, italic and bold italic files.
const FAMILIES: &[(&str, [&str; 4])] = &[
    ("Segoe UI", ["segoeui.ttf", "segoeuib.ttf", "segoeuii.ttf", "segoeuiz.ttf"]),
    ("Arial", ["arial.ttf", "arialbd.ttf", "ariali.ttf", "arialbi.ttf"]),
    ("Arial Black", ["ariblk.ttf", "ariblk.ttf", "ariblk.ttf", "ariblk.ttf"]),
    ("Bahnschrift", ["bahnschrift.ttf", "bahnschrift.ttf", "bahnschrift.ttf", "bahnschrift.ttf"]),
    ("Calibri", ["calibri.ttf", "calibrib.ttf", "calibrii.ttf", "calibriz.ttf"]),
    ("Cambria", ["cambria.ttc", "cambriab.ttf", "cambriai.ttf", "cambriaz.ttf"]),
    ("Candara", ["candara.ttf", "candarab.ttf", "candarai.ttf", "candaraz.ttf"]),
    ("Comic Sans MS", ["comic.ttf", "comicbd.ttf", "comici.ttf", "comicz.ttf"]),
    ("Consolas", ["consola.ttf", "consolab.ttf", "consolai.ttf", "consolaz.ttf"]),
    ("Constantia", ["constan.ttf", "constanb.ttf", "constani.ttf", "constanz.ttf"]),
    ("Corbel", ["corbel.ttf", "corbelb.ttf", "corbeli.ttf", "corbelz.ttf"]),
    ("Courier New", ["cour.ttf", "courbd.ttf", "couri.ttf", "courbi.ttf"]),
    ("Franklin Gothic Medium", ["framd.ttf", "framd.ttf", "framdit.ttf", "framdit.ttf"]),
    ("Gabriola", ["gabriola.ttf", "gabriola.ttf", "gabriola.ttf", "gabriola.ttf"]),
    ("Georgia", ["georgia.ttf", "georgiab.ttf", "georgiai.ttf", "georgiaz.ttf"]),
    ("Impact", ["impact.ttf", "impact.ttf", "impact.ttf", "impact.ttf"]),
    ("Lucida Console", ["lucon.ttf", "lucon.ttf", "lucon.ttf", "lucon.ttf"]),
    ("Palatino Linotype", ["pala.ttf", "palab.ttf", "palai.ttf", "palabi.ttf"]),
    ("Segoe Print", ["segoepr.ttf", "segoeprb.ttf", "segoepr.ttf", "segoeprb.ttf"]),
    ("Segoe Script", ["segoesc.ttf", "segoescb.ttf", "segoesc.ttf", "segoescb.ttf"]),
    ("Sitka Text", ["SitkaVF.ttf", "SitkaVF.ttf", "SitkaVF-Italic.ttf", "SitkaVF-Italic.ttf"]),
    ("Sylfaen", ["sylfaen.ttf", "sylfaen.ttf", "sylfaen.ttf", "sylfaen.ttf"]),
    ("Tahoma", ["tahoma.ttf", "tahomabd.ttf", "tahoma.ttf", "tahomabd.ttf"]),
    ("Times New Roman", ["times.ttf", "timesbd.ttf", "timesi.ttf", "timesbi.ttf"]),
    ("Trebuchet MS", ["trebuc.ttf", "trebucbd.ttf", "trebucit.ttf", "trebucbi.ttf"]),
    ("Verdana", ["verdana.ttf", "verdanab.ttf", "verdanai.ttf", "verdanaz.ttf"]),
];

fn font_path(file: &str) -> String {
    let root = std::env::var("WINDIR").unwrap_or_else(|_| "C:/Windows".into());
    format!("{root}/Fonts/{file}")
}

/// Families whose regular face is installed, in menu order.
pub fn families() -> &'static [&'static str] {
    static LIST: OnceLock<Vec<&'static str>> = OnceLock::new();
    LIST.get_or_init(|| {
        let mut list: Vec<&'static str> =
            FAMILIES.iter().filter(|(_, files)| std::path::Path::new(&font_path(files[0])).exists()).map(|(name, _)| *name).collect();
        if list.is_empty() {
            list.push(DEFAULT_FAMILY);
        }
        list
    })
}

/// A loaded face, and whether italic must be slanted by hand.
#[derive(Clone, Copy)]
pub struct Face {
    pub font: &'static FontVec,
    pub slant: f32,
}

fn load(file: &str) -> Option<&'static FontVec> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<&'static FontVec>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut cache = cache.lock().ok()?;
    if let Some(found) = cache.get(file) {
        return *found;
    }
    let loaded = std::fs::read(font_path(file))
        .ok()
        .and_then(|bytes| FontVec::try_from_vec_and_index(bytes, 0).ok())
        .map(|font| &*Box::leak(Box::new(font)));
    cache.insert(file.to_string(), loaded);
    loaded
}

/// The face for a style, falling back to the regular face and then to the default family.
pub fn face(style: &TextStyle) -> Option<Face> {
    let files = FAMILIES.iter().find(|(name, _)| name.eq_ignore_ascii_case(&style.family)).map(|(_, files)| files);
    let files = files.unwrap_or(&FAMILIES[0].1);
    let index = style.bold as usize + 2 * style.italic as usize;
    if let Some(font) = load(files[index]) {
        let slant = if style.italic && files[index] == files[style.bold as usize] { SYNTHETIC_SLANT } else { 0.0 };
        return Some(Face { font, slant });
    }
    let regular = load(files[0]).or_else(|| load(FAMILIES[0].1[0]))?;
    Some(Face { font: regular, slant: if style.italic { SYNTHETIC_SLANT } else { 0.0 } })
}

/// Converts an em size, as used by the canvas, to the font's pixel-height scale.
pub fn em_scale(font: &FontVec, size: f32) -> PxScale {
    match font.units_per_em() {
        Some(units) => PxScale::from(size * font.height_unscaled() / units),
        None => PxScale::from(size),
    }
}

fn line_width(face: Option<Face>, line: &str, size: f32) -> f32 {
    match face {
        Some(face) => {
            let scaled = face.font.as_scaled(em_scale(face.font, size));
            let mut width = 0.0;
            let mut previous = None;
            for c in line.chars() {
                let id = scaled.glyph_id(c);
                if let Some(prev) = previous {
                    width += scaled.kern(prev, id);
                }
                width += scaled.h_advance(id);
                previous = Some(id);
            }
            width
        }
        None => line.chars().count() as f32 * size * 0.55,
    }
}

/// Width of each line of `content`.
pub fn line_widths(content: &str, size: f32, style: &TextStyle) -> Vec<f32> {
    let face = face(style);
    content.split('\n').map(|line| line_width(face, line, size)).collect()
}

/// Returns the width and height of multi-line text at `size` pixels.
pub fn measure(content: &str, size: f32, style: &TextStyle) -> (f32, f32) {
    let widths = line_widths(content, size, style);
    let width = widths.iter().copied().fold(0.0, f32::max);
    (width.max(size * 0.5), widths.len() as f32 * size * LINE_HEIGHT)
}

/// Measures text in the default style.
pub fn measure_text(content: &str, size: f32) -> (f32, f32) {
    measure(content, size, &TextStyle::default())
}

/// One glyph's outline: closed rings of points in document coordinates.
pub type GlyphRings = Vec<Vec<Vec2>>;

/// The outlines of every glyph of a text object laid out in `origin`'s box.
/// Each entry is one glyph's rings, ready to fill with the non-zero rule.
pub fn glyph_outlines(content: &str, size: f32, style: &TextStyle, origin: Vec2, box_width: f32) -> Vec<GlyphRings> {
    let Some(face) = face(style) else { return Vec::new() };
    let font = face.font;
    let scale = em_scale(font, size);
    let scaled = font.as_scaled(scale);
    let units = font.units_per_em().unwrap_or(1000.0);
    let factor = size / units;
    let line_height = size * LINE_HEIGHT;
    let lead = (line_height - (scaled.ascent() - scaled.descent())) / 2.0;
    let mut glyphs = Vec::new();
    for (row, line) in content.split('\n').enumerate() {
        let width = line_width(Some(face), line, size);
        let mut caret = origin.x + (box_width - width).max(0.0) * style.align.factor();
        let baseline = origin.y + row as f32 * line_height + lead + scaled.ascent();
        let mut previous = None;
        for ch in line.chars() {
            let id = scaled.glyph_id(ch);
            if let Some(prev) = previous {
                caret += scaled.kern(prev, id);
            }
            previous = Some(id);
            if let Some(outline) = font.outline(id) {
                let place = |p: ab_glyph::Point| {
                    let y = baseline - p.y * factor;
                    v2(caret + p.x * factor + (baseline - y) * face.slant, y)
                };
                let mut rings: GlyphRings = Vec::new();
                let mut last_end: Option<ab_glyph::Point> = None;
                for curve in &outline.curves {
                    let (start, end) = match curve {
                        OutlineCurve::Line(a, b) => (*a, *b),
                        OutlineCurve::Quad(a, _, c) => (*a, *c),
                        OutlineCurve::Cubic(a, _, _, d) => (*a, *d),
                    };
                    if last_end.is_none_or(|e| (e.x - start.x).abs() > 0.01 || (e.y - start.y).abs() > 0.01) {
                        rings.push(vec![place(start)]);
                    }
                    let ring = rings.last_mut().expect("a ring was just started");
                    const STEPS: usize = 6;
                    match curve {
                        OutlineCurve::Line(_, b) => ring.push(place(*b)),
                        OutlineCurve::Quad(a, b, c) => {
                            for step in 1..=STEPS {
                                let t = step as f32 / STEPS as f32;
                                let u = 1.0 - t;
                                let p = ab_glyph::point(
                                    u * u * a.x + 2.0 * u * t * b.x + t * t * c.x,
                                    u * u * a.y + 2.0 * u * t * b.y + t * t * c.y,
                                );
                                ring.push(place(p));
                            }
                        }
                        OutlineCurve::Cubic(a, b, c, d) => {
                            for step in 1..=STEPS {
                                let t = step as f32 / STEPS as f32;
                                let p = crate::model::cubic_point(v2(a.x, a.y), v2(b.x, b.y), v2(c.x, c.y), v2(d.x, d.y), t);
                                ring.push(place(ab_glyph::point(p.x, p.y)));
                            }
                        }
                    }
                    last_end = Some(end);
                }
                for ring in &mut rings {
                    if ring.len() > 1 && ring.first() == ring.last() {
                        ring.pop();
                    }
                }
                rings.retain(|r| r.len() >= 3);
                if !rings.is_empty() {
                    glyphs.push(rings);
                }
            }
            caret += scaled.h_advance(id);
        }
    }
    glyphs
}

/// Where to draw an underline for each line: start, end and baseline offset.
pub fn underline_runs(content: &str, size: f32, style: &TextStyle, origin: Vec2, box_width: f32) -> Vec<(Vec2, Vec2)> {
    let line_height = size * LINE_HEIGHT;
    line_widths(content, size, style)
        .into_iter()
        .enumerate()
        .filter(|(_, w)| *w > 0.0)
        .map(|(row, width)| {
            let x = origin.x + (box_width - width).max(0.0) * style.align.factor();
            let y = origin.y + row as f32 * line_height + size * 1.05;
            (v2(x, y), v2(x + width, y))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bold_text_is_at_least_as_wide() {
        let regular = TextStyle::default();
        let bold = TextStyle { bold: true, ..TextStyle::default() };
        assert!(measure("Hello", 20.0, &bold).0 >= measure("Hello", 20.0, &regular).0);
    }

    #[test]
    fn glyphs_have_closed_rings_inside_the_text_box() {
        let style = TextStyle::default();
        let (w, h) = measure("Ab", 40.0, &style);
        let glyphs = glyph_outlines("Ab", 40.0, &style, v2(10.0, 10.0), w);
        if face(&style).is_none() {
            return;
        }
        assert_eq!(glyphs.len(), 2);
        for p in glyphs.iter().flatten().flatten() {
            assert!(p.x >= 5.0 && p.x <= 15.0 + w && p.y >= 0.0 && p.y <= 20.0 + h, "{p:?}");
        }
    }

    #[test]
    fn unknown_family_falls_back() {
        let style = TextStyle { family: "No Such Font".into(), ..TextStyle::default() };
        assert_eq!(face(&style).is_some(), face(&TextStyle::default()).is_some());
    }
}
