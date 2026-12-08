//! The full renderer: gradients, dashes, feathered edges, masks, styled text, live
//! filters and blend modes. Export always uses it; the canvas uses it for objects that
//! plain GPU paths cannot draw.

use tiny_skia::{
    BlendMode, ColorU8, FillRule, FilterQuality, GradientStop, LineCap, LineJoin, LinearGradient, Mask as SkMask, MaskType,
    Paint, PathBuilder, Pixmap, PixmapPaint, Point, RadialGradient, Rect as SkRect, Shader, SpreadMode, Stroke as SkStroke,
    StrokeDash, Transform,
};

use crate::bitmap::{blur_plane, Bitmap, Filter};
use crate::fonts::{glyph_outlines, underline_runs};
use crate::model::{Blend, Color, Effect, EffectKind, GradientKind, Object, Page, Rect, Shape, Vec2};

fn sk_color(c: Color, opacity: f32) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba8(c.r, c.g, c.b, (c.a as f32 * opacity.clamp(0.0, 1.0)).round() as u8)
}

pub fn sk_path(points: &[Vec2], closed: bool) -> Option<tiny_skia::Path> {
    let (first, rest) = points.split_first()?;
    let mut builder = PathBuilder::new();
    builder.move_to(first.x, first.y);
    for p in rest {
        builder.line_to(p.x, p.y);
    }
    if closed {
        builder.close();
    }
    builder.finish()
}

fn rings_path(rings: &[Vec<Vec2>]) -> Option<tiny_skia::Path> {
    let mut builder = PathBuilder::new();
    for ring in rings {
        let Some((first, rest)) = ring.split_first() else { continue };
        builder.move_to(first.x, first.y);
        for p in rest {
            builder.line_to(p.x, p.y);
        }
        builder.close();
    }
    builder.finish()
}

fn blend_mode(blend: Blend) -> BlendMode {
    match blend {
        Blend::Normal => BlendMode::SourceOver,
        Blend::Multiply => BlendMode::Multiply,
        Blend::Screen => BlendMode::Screen,
        Blend::Overlay => BlendMode::Overlay,
        Blend::Darken => BlendMode::Darken,
        Blend::Lighten => BlendMode::Lighten,
        Blend::ColorDodge => BlendMode::ColorDodge,
        Blend::ColorBurn => BlendMode::ColorBurn,
        Blend::HardLight => BlendMode::HardLight,
        Blend::SoftLight => BlendMode::SoftLight,
        Blend::Difference => BlendMode::Difference,
        Blend::Exclusion => BlendMode::Exclusion,
        Blend::Hue => BlendMode::Hue,
        Blend::Saturation => BlendMode::Saturation,
        Blend::Color => BlendMode::Color,
        Blend::Luminosity => BlendMode::Luminosity,
    }
}

/// The paint for an object's fill: its gradient if it has one, else the flat color.
fn fill_paint(object: &Object, color: Color, area: Rect) -> Paint<'static> {
    let mut paint = Paint { anti_alias: true, ..Paint::default() };
    paint.set_color(sk_color(color, 1.0));
    let Some(gradient) = object.look.gradient else { return paint };
    let stops = vec![GradientStop::new(0.0, sk_color(color, 1.0)), GradientStop::new(1.0, sk_color(gradient.end, 1.0))];
    let c = area.center();
    let shader = match gradient.kind {
        GradientKind::Linear => {
            let (dy, dx) = gradient.angle.to_radians().sin_cos();
            let corners = [(area.x, area.y), (area.right(), area.y), (area.right(), area.bottom()), (area.x, area.bottom())];
            let reach = corners.iter().map(|(x, y)| ((x - c.x) * dx + (y - c.y) * dy).abs()).fold(0.5, f32::max);
            LinearGradient::new(
                Point::from_xy(c.x - dx * reach, c.y - dy * reach),
                Point::from_xy(c.x + dx * reach, c.y + dy * reach),
                stops,
                SpreadMode::Pad,
                Transform::identity(),
            )
        }
        GradientKind::Radial => RadialGradient::new(
            Point::from_xy(0.0, 0.0),
            Point::from_xy(0.0, 0.0),
            1.0,
            stops,
            SpreadMode::Pad,
            Transform::from_row((area.w / 2.0).max(0.5), 0.0, 0.0, (area.h / 2.0).max(0.5), c.x, c.y),
        ),
    };
    if let Some(shader) = shader {
        paint.shader = shader;
    } else if let Shader::SolidColor(_) = paint.shader {
        // A degenerate gradient keeps the flat start color.
    }
    paint
}

fn draw_bitmap(target: &mut Pixmap, bounds: Rect, bitmap: &Bitmap, ts: Transform, opacity: f32) {
    let Some(mut source) = Pixmap::new(bitmap.width(), bitmap.height()) else { return };
    for (dst, px) in source.pixels_mut().iter_mut().zip(bitmap.rgba().chunks_exact(4)) {
        *dst = ColorU8::from_rgba(px[0], px[1], px[2], px[3]).premultiply();
    }
    let (sx, sy) = (bounds.w / bitmap.width() as f32, bounds.h / bitmap.height() as f32);
    let full = Transform::from_row(sx, 0.0, 0.0, sy, bounds.x, bounds.y).post_concat(ts);
    let pixel_exact = (full.sx - 1.0).abs() < 1e-4 && (full.sy - 1.0).abs() < 1e-4 && full.tx.fract() == 0.0 && full.ty.fract() == 0.0;
    let quality = if pixel_exact || full.sx > 2.0 { FilterQuality::Nearest } else { FilterQuality::Bilinear };
    let paint = PixmapPaint { opacity, blend_mode: BlendMode::SourceOver, quality };
    target.draw_pixmap(0, 0, source.as_ref(), &paint, full, None);
}

/// How far an object's pixels can reach past its bounds, in document units.
pub fn extent(object: &Object) -> Rect {
    let stroke = object.stroke.map_or(0.0, |s| s.width / 2.0 + 1.0);
    let effects = object.look.effects.iter().filter(|e| e.enabled).map(Effect::reach).fold(0.0, f32::max);
    let parts = if object.is_instance() {
        object.instance_parts().iter().map(extent).reduce(Rect::union)
    } else {
        None
    };
    let pad = stroke + effects + object.look.feather + 2.0;
    let mut b = parts.map_or(object.bounds, |p| p.union(object.bounds));
    if !object.points.is_empty() {
        b = b.union(Rect::of_points(&object.outline()));
    }
    Rect { x: b.x - pad, y: b.y - pad, w: b.w + 2.0 * pad, h: b.h + 2.0 * pad }
}

/// Draws an object at full strength onto `layer`, before opacity, effects and blending.
fn paint_content(layer: &mut Pixmap, object: &Object, ts: Transform, scale: f32) {
    match &object.shape {
        Shape::Web { .. } => {}
        Shape::Image { bitmap } => draw_bitmap(layer, object.bounds, bitmap, ts, 1.0),
        Shape::Instance { .. } | Shape::Group { .. } => {
            let parts = object.instance_parts();
            let mut parts: Vec<Object> = parts.into_iter().map(|mut p| {
                // The group's opacity is applied once, when the layer is composited.
                if object.opacity > 0.0 {
                    p.opacity /= object.opacity;
                }
                p
            }).collect();
            if object.look.masked && parts.len() >= 2 {
                let mask_object = parts.pop().expect("checked length");
                for part in &parts {
                    draw_object(layer, part, ts, scale);
                }
                apply_mask(layer, &mask_object, ts, scale);
            } else {
                for part in &parts {
                    draw_object(layer, part, ts, scale);
                }
            }
        }
        Shape::Text { content, size } => {
            let Some(color) = object.fill else { return };
            let style = &object.look.text;
            let glyphs = glyph_outlines(content, *size, style, Vec2 { x: object.bounds.x, y: object.bounds.y }, object.bounds.w);
            let rings: Vec<Vec<Vec2>> = glyphs.into_iter().flatten().collect();
            let paint = fill_paint(object, color, object.bounds);
            if let Some(path) = rings_path(&rings) {
                layer.fill_path(&path, &paint, FillRule::Winding, ts, None);
            }
            if style.underline {
                let thickness = (*size / 14.0).max(1.0);
                for (a, b) in underline_runs(content, *size, style, Vec2 { x: object.bounds.x, y: object.bounds.y }, object.bounds.w) {
                    if let Some(rect) = SkRect::from_xywh(a.x, a.y, (b.x - a.x).max(0.1), thickness) {
                        layer.fill_rect(rect, &paint, ts, None);
                    }
                }
            }
        }
        _ => {
            let outline = object.outline();
            if let Some(color) = object.fill {
                if let Some(path) = sk_path(&outline, true) {
                    let paint = fill_paint(object, color, object.bounds);
                    let feather = object.look.feather * scale;
                    if feather > 0.0 {
                        if let Some(mut soft) = Pixmap::new(layer.width(), layer.height()) {
                            soft.fill_path(&path, &paint, FillRule::EvenOdd, ts, None);
                            blur_pixmap(&mut soft, feather / 2.0);
                            layer.draw_pixmap(0, 0, soft.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
                        }
                    } else {
                        layer.fill_path(&path, &paint, FillRule::EvenOdd, ts, None);
                    }
                }
            }
            if let Some(stroke) = object.stroke.filter(|s| s.width > 0.0) {
                let mut style = SkStroke { width: stroke.width.max(0.1), line_cap: LineCap::Round, line_join: LineJoin::Round, ..SkStroke::default() };
                if let Some([dash, gap]) = object.look.dash.pattern(stroke.width) {
                    style.dash = StrokeDash::new(vec![dash.max(0.01), gap], 0.0);
                }
                let mut paint = Paint { anti_alias: true, ..Paint::default() };
                paint.set_color(sk_color(stroke.color, 1.0));
                for (run, closed) in object.stroke_runs() {
                    if let Some(path) = sk_path(&run, closed) {
                        layer.stroke_path(&path, &paint, &style, ts, None);
                    }
                }
            }
        }
    }
}

/// Keeps only the parts of `layer` inside a mask object: a vector's outline, or a
/// bitmap's brightness.
fn apply_mask(layer: &mut Pixmap, mask_object: &Object, ts: Transform, scale: f32) {
    let Some(mut shape) = Pixmap::new(layer.width(), layer.height()) else { return };
    let kind = if mask_object.is_image() || mask_object.is_instance() {
        let mut opaque = mask_object.clone();
        opaque.opacity = 1.0;
        draw_object(&mut shape, &opaque, ts, scale);
        MaskType::Luminance
    } else {
        let mut paint = Paint { anti_alias: true, ..Paint::default() };
        paint.set_color_rgba8(255, 255, 255, 255);
        if let Some(path) = sk_path(&mask_object.outline(), true) {
            shape.fill_path(&path, &paint, FillRule::EvenOdd, ts, None);
        }
        MaskType::Alpha
    };
    let mask = SkMask::from_pixmap(shape.as_ref(), kind);
    layer.apply_mask(&mask);
}

/// Draws one object onto `target`. `ts` maps document units to target pixels and
/// `scale` is its zoom, which sizes blur and shadow distances.
pub fn draw_object(target: &mut Pixmap, object: &Object, ts: Transform, scale: f32) {
    if !object.visible || object.is_web() {
        return;
    }
    let look = &object.look;
    let effects: Vec<Effect> = look.effects.iter().copied().filter(|e| e.enabled).collect();
    let plain_group = object.is_instance() && !look.masked && effects.is_empty() && look.blend == Blend::Normal;
    if plain_group {
        for part in object.instance_parts() {
            draw_object(target, &part, ts, scale);
        }
        return;
    }
    if let (Shape::Image { bitmap }, true) = (&object.shape, effects.is_empty() && look.blend == Blend::Normal) {
        draw_bitmap(target, object.bounds, bitmap, ts, object.opacity);
        return;
    }
    if effects.is_empty() && look.blend == Blend::Normal && object.opacity >= 1.0 && !look.masked {
        paint_content(target, object, ts, scale);
        return;
    }
    // Everything else is drawn on its own layer, cut to the area it can reach.
    let reach = extent(object);
    let corners = [
        map_pt(&ts, reach.x, reach.y),
        map_pt(&ts, reach.right(), reach.bottom()),
    ];
    let x0 = corners[0].0.min(corners[1].0).floor().max(0.0) as i32;
    let y0 = corners[0].1.min(corners[1].1).floor().max(0.0) as i32;
    let x1 = (corners[0].0.max(corners[1].0).ceil() as i32).min(target.width() as i32);
    let y1 = (corners[0].1.max(corners[1].1).ceil() as i32).min(target.height() as i32);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let Some(mut layer) = Pixmap::new((x1 - x0) as u32, (y1 - y0) as u32) else { return };
    let local = ts.post_translate(-x0 as f32, -y0 as f32);
    paint_content(&mut layer, object, local, scale);
    for effect in &effects {
        apply_effect(&mut layer, effect, scale);
    }
    let paint = PixmapPaint { opacity: object.opacity.clamp(0.0, 1.0), blend_mode: blend_mode(look.blend), quality: FilterQuality::Nearest };
    target.draw_pixmap(x0, y0, layer.as_ref(), &paint, Transform::identity(), None);
}

fn map_pt(t: &Transform, x: f32, y: f32) -> (f32, f32) {
    (t.sx * x + t.kx * y + t.tx, t.ky * x + t.sy * y + t.ty)
}

fn alpha_plane(pixmap: &Pixmap) -> Vec<f32> {
    pixmap.pixels().iter().map(|p| p.alpha() as f32 / 255.0).collect()
}

fn shifted(plane: &[f32], w: usize, h: usize, dx: i32, dy: i32) -> Vec<f32> {
    let mut out = vec![0.0; plane.len()];
    for y in 0..h as i32 {
        let sy = y - dy;
        if sy < 0 || sy >= h as i32 {
            continue;
        }
        for x in 0..w as i32 {
            let sx = x - dx;
            if sx >= 0 && sx < w as i32 {
                out[(y * w as i32 + x) as usize] = plane[(sy * w as i32 + sx) as usize];
            }
        }
    }
    out
}

/// A layer of one color whose coverage is `plane`.
fn colored(plane: &[f32], w: u32, h: u32, color: Color, opacity: f32) -> Option<Pixmap> {
    let mut pixmap = Pixmap::new(w, h)?;
    let base = color.a as f32 / 255.0 * opacity;
    for (px, a) in pixmap.pixels_mut().iter_mut().zip(plane) {
        let alpha = (a.clamp(0.0, 1.0) * base * 255.0).round() as u8;
        *px = ColorU8::from_rgba(color.r, color.g, color.b, alpha).premultiply();
    }
    Some(pixmap)
}

fn blur_pixmap(pixmap: &mut Pixmap, radius: f32) {
    if radius < 0.5 {
        return;
    }
    let (w, h) = (pixmap.width() as usize, pixmap.height() as usize);
    let mut channels: Vec<Vec<f32>> = (0..4).map(|_| Vec::with_capacity(w * h)).collect();
    for px in pixmap.pixels() {
        channels[0].push(px.red() as f32);
        channels[1].push(px.green() as f32);
        channels[2].push(px.blue() as f32);
        channels[3].push(px.alpha() as f32);
    }
    for channel in &mut channels {
        blur_plane(channel, w, h, radius);
    }
    for (i, px) in pixmap.pixels_mut().iter_mut().enumerate() {
        let a = channels[3][i].round().clamp(0.0, 255.0) as u8;
        let c = |v: f32| (v.round().clamp(0.0, 255.0) as u8).min(a);
        if let Some(p) = tiny_skia::PremultipliedColorU8::from_rgba(c(channels[0][i]), c(channels[1][i]), c(channels[2][i]), a) {
            *px = p;
        }
    }
}

fn to_bitmap(pixmap: &Pixmap) -> Option<Bitmap> {
    let mut rgba = Vec::with_capacity(pixmap.data().len());
    for px in pixmap.pixels() {
        let c = px.demultiply();
        rgba.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Bitmap::from_rgba(pixmap.width(), pixmap.height(), rgba)
}

fn from_bitmap(pixmap: &mut Pixmap, bitmap: &Bitmap) {
    for (dst, px) in pixmap.pixels_mut().iter_mut().zip(bitmap.rgba().chunks_exact(4)) {
        *dst = ColorU8::from_rgba(px[0], px[1], px[2], px[3]).premultiply();
    }
}

/// Scales the size settings of a filter to the zoom it is drawn at.
fn scaled_filter(filter: Filter, scale: f32) -> Filter {
    match filter {
        Filter::GaussianBlur { radius } => Filter::GaussianBlur { radius: radius * scale },
        Filter::MotionBlur { angle, distance } => Filter::MotionBlur { angle, distance: distance * scale },
        Filter::UnsharpMask { amount, radius, threshold } => Filter::UnsharpMask { amount, radius: radius * scale, threshold },
        other => other,
    }
}

fn apply_effect(layer: &mut Pixmap, effect: &Effect, scale: f32) {
    let (w, h) = (layer.width(), layer.height());
    let (wu, hu) = (w as usize, h as usize);
    let radius = effect.blur * scale / 2.0;
    let (sin, cos) = effect.angle.to_radians().sin_cos();
    let (dx, dy) = ((cos * effect.distance * scale).round() as i32, (-sin * effect.distance * scale).round() as i32);
    let alpha = alpha_plane(layer);
    let over_content = |layer: &mut Pixmap, effect_layer: Pixmap| {
        layer.draw_pixmap(0, 0, effect_layer.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    };
    let under_content = |layer: &mut Pixmap, effect_layer: Pixmap| {
        let mut combined = effect_layer;
        combined.draw_pixmap(0, 0, layer.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        *layer = combined;
    };
    match effect.kind {
        EffectKind::Adjust(filter) => {
            if let Some(mut bitmap) = to_bitmap(layer) {
                bitmap.apply_filter(scaled_filter(filter, scale));
                from_bitmap(layer, &bitmap);
            }
        }
        EffectKind::DropShadow => {
            let mut plane = shifted(&alpha, wu, hu, dx, dy);
            blur_plane(&mut plane, wu, hu, radius);
            if let Some(shadow) = colored(&plane, w, h, effect.color, effect.opacity) {
                under_content(layer, shadow);
            }
        }
        EffectKind::Glow => {
            let mut plane = alpha.clone();
            // Spread the edge outward before softening it.
            blur_plane(&mut plane, wu, hu, radius);
            for v in &mut plane {
                *v = (*v * 2.5).min(1.0);
            }
            blur_plane(&mut plane, wu, hu, radius / 2.0);
            if let Some(glow) = colored(&plane, w, h, effect.color, effect.opacity) {
                under_content(layer, glow);
            }
        }
        EffectKind::InnerShadow => {
            let inverse: Vec<f32> = alpha.iter().map(|a| 1.0 - a).collect();
            let mut plane = shifted(&inverse, wu, hu, dx, dy);
            // Area shifted in from outside the layer counts as outside the shape.
            for y in 0..hu as i32 {
                for x in 0..wu as i32 {
                    let (sx, sy) = (x - dx, y - dy);
                    if sx < 0 || sy < 0 || sx >= wu as i32 || sy >= hu as i32 {
                        plane[y as usize * wu + x as usize] = 1.0;
                    }
                }
            }
            blur_plane(&mut plane, wu, hu, radius);
            for (v, a) in plane.iter_mut().zip(&alpha) {
                *v *= a;
            }
            if let Some(shade) = colored(&plane, w, h, effect.color, effect.opacity) {
                over_content(layer, shade);
            }
        }
        EffectKind::InnerGlow => {
            let mut plane: Vec<f32> = alpha.iter().map(|a| 1.0 - a).collect();
            blur_plane(&mut plane, wu, hu, radius);
            for (v, a) in plane.iter_mut().zip(&alpha) {
                *v = (*v * 2.0).min(1.0) * a;
            }
            if let Some(glow) = colored(&plane, w, h, effect.color, effect.opacity) {
                over_content(layer, glow);
            }
        }
        EffectKind::Bevel => {
            let mut soft = alpha.clone();
            blur_plane(&mut soft, wu, hu, radius.max(1.0));
            let step = (effect.distance * scale / 2.0).max(1.0).round() as i32;
            let (lx, ly) = ((cos * step as f32).round() as i32, (-sin * step as f32).round() as i32);
            let ahead = shifted(&soft, wu, hu, lx, ly);
            let behind = shifted(&soft, wu, hu, -lx, -ly);
            let mut light = vec![0.0; soft.len()];
            let mut dark = vec![0.0; soft.len()];
            for i in 0..soft.len() {
                let slope = (ahead[i] - behind[i]) * 3.0;
                if slope > 0.0 {
                    dark[i] = slope.min(1.0) * alpha[i];
                } else {
                    light[i] = (-slope).min(1.0) * alpha[i];
                }
            }
            if let Some(highlight) = colored(&light, w, h, effect.color, effect.opacity) {
                over_content(layer, highlight);
            }
            if let Some(shadow) = colored(&dark, w, h, Color::BLACK, effect.opacity) {
                over_content(layer, shadow);
            }
        }
    }
}

/// Fills the canvas color and draws every visible layer.
pub fn draw_page(pixmap: &mut Pixmap, page: &Page, ts: Transform, scale: f32, background: bool) {
    if let (Some(c), true) = (page.canvas, background) {
        let area = SkRect::from_xywh(0.0, 0.0, page.width as f32, page.height as f32);
        let mut paint = Paint::default();
        paint.set_color(sk_color(c, 1.0));
        if let Some(area) = area {
            pixmap.fill_rect(area, &paint, ts, None);
        }
    }
    for layer in page.layers.iter().filter(|l| l.visible) {
        for object in &layer.objects {
            draw_object(pixmap, object, ts, scale);
        }
    }
}

/// Renders a page area for the canvas: `origin` is the top-left of the area in
/// screen pixels relative to the page's top-left, at `zoom`.
pub fn render_area(page: &Page, origin: (i32, i32), size: (u32, u32), zoom: f32) -> Option<Pixmap> {
    let mut pixmap = Pixmap::new(size.0.max(1), size.1.max(1))?;
    let ts = Transform::from_row(zoom, 0.0, 0.0, zoom, -origin.0 as f32, -origin.1 as f32);
    draw_page(&mut pixmap, page, ts, zoom, page.canvas.is_some());
    Some(pixmap)
}

/// Renders one object for the canvas, like [`render_area`].
pub fn render_object(object: &Object, origin: (i32, i32), size: (u32, u32), zoom: f32) -> Option<Pixmap> {
    let mut pixmap = Pixmap::new(size.0.max(1), size.1.max(1))?;
    let ts = Transform::from_row(zoom, 0.0, 0.0, zoom, -origin.0 as f32, -origin.1 as f32);
    draw_object(&mut pixmap, object, ts, zoom);
    Some(pixmap)
}

/// Renders objects into a new bitmap covering `area` at one pixel per unit.
pub fn flatten_objects(objects: &[Object], area: Rect) -> Option<Bitmap> {
    let (w, h) = (area.w.ceil().max(1.0) as u32, area.h.ceil().max(1.0) as u32);
    let mut pixmap = Pixmap::new(w, h)?;
    let ts = Transform::from_translate(-area.x, -area.y);
    for object in objects {
        draw_object(&mut pixmap, object, ts, 1.0);
    }
    to_bitmap(&pixmap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Gradient, Look, Stroke};

    fn square(fill: Color) -> Object {
        Object {
            id: 1,
            name: String::new(),
            shape: Shape::Rect { radius: 0.0 },
            bounds: Rect { x: 10.0, y: 10.0, w: 20.0, h: 20.0 },
            points: Vec::new(),
            fill: Some(fill),
            stroke: None,
            opacity: 1.0,
            visible: true,
            locked: false,
            look: Look::default(),
        }
    }

    fn pixel(p: &Pixmap, x: u32, y: u32) -> [u8; 4] {
        let c = p.pixel(x, y).unwrap().demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    }

    #[test]
    fn drop_shadow_paints_outside_the_shape() {
        let mut object = square(Color::rgb(255, 0, 0));
        object.look.effects.push(Effect { blur: 0.0, distance: 5.0, angle: 315.0, ..Effect::new(EffectKind::DropShadow) });
        let mut pixmap = Pixmap::new(50, 50).unwrap();
        draw_object(&mut pixmap, &object, Transform::identity(), 1.0);
        assert_eq!(pixel(&pixmap, 20, 20), [255, 0, 0, 255]);
        assert!(pixel(&pixmap, 33, 33)[3] > 0, "shadow should fall down and right");
        assert_eq!(pixel(&pixmap, 7, 7)[3], 0);
    }

    #[test]
    fn linear_gradient_runs_from_fill_to_end_color() {
        let mut object = square(Color::rgb(0, 0, 0));
        object.look.gradient = Some(Gradient { kind: GradientKind::Linear, end: Color::WHITE, angle: 0.0 });
        let mut pixmap = Pixmap::new(50, 50).unwrap();
        draw_object(&mut pixmap, &object, Transform::identity(), 1.0);
        assert!(pixel(&pixmap, 11, 20)[0] < 40);
        assert!(pixel(&pixmap, 29, 20)[0] > 215);
    }

    #[test]
    fn multiply_darkens_what_is_below() {
        let mut page = Page::new("p", 40, 40);
        page.canvas = Some(Color::rgb(200, 200, 200));
        let mut object = square(Color::rgb(128, 128, 128));
        object.look.blend = Blend::Multiply;
        page.layers[0].objects.push(object);
        let pixmap = render_area(&page, (0, 0), (40, 40), 1.0).unwrap();
        let p = pixel(&pixmap, 20, 20);
        assert!((p[0] as i32 - 100).abs() <= 2, "{p:?}");
    }

    #[test]
    fn masked_group_clips_to_the_top_object() {
        let big = Object { bounds: Rect { x: 0.0, y: 0.0, w: 40.0, h: 40.0 }, ..square(Color::rgb(0, 0, 255)) };
        let mask = Object { id: 2, bounds: Rect { x: 10.0, y: 10.0, w: 10.0, h: 10.0 }, ..square(Color::WHITE) };
        let mut group = Object { id: 3, shape: Shape::Group { objects: std::sync::Arc::new(vec![big, mask]) }, bounds: Rect { x: 0.0, y: 0.0, w: 40.0, h: 40.0 }, ..square(Color::WHITE) };
        group.fill = None;
        group.look.masked = true;
        let mut pixmap = Pixmap::new(40, 40).unwrap();
        draw_object(&mut pixmap, &group, Transform::identity(), 1.0);
        assert_eq!(pixel(&pixmap, 15, 15), [0, 0, 255, 255]);
        assert_eq!(pixel(&pixmap, 30, 30)[3], 0);
    }

    #[test]
    fn dashed_stroke_leaves_gaps() {
        let mut object = square(Color::WHITE);
        object.fill = None;
        object.stroke = Some(Stroke { color: Color::BLACK, width: 2.0 });
        object.look.dash = crate::model::Dash::Dashed;
        let mut pixmap = Pixmap::new(50, 50).unwrap();
        draw_object(&mut pixmap, &object, Transform::identity(), 1.0);
        let covered = (10..30).filter(|x| pixel(&pixmap, *x, 10)[3] > 128).count();
        assert!(covered > 4 && covered < 18, "{covered}");
    }
}
