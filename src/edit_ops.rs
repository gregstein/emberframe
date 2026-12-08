//! Editing commands added on top of the core editor: masks, attribute pasting,
//! flattening, distributing, text conversion and free transforms.

use std::sync::Arc;

use crate::bitmap::Bitmap;
use crate::fonts::glyph_outlines;
use crate::model::{bridge, Editor, Homography, Layer, Object, Rect, Shape, State, Vec2, WebKind};
use crate::render::flatten_objects;

fn group_object(id: u64, name: &str, objects: Vec<Object>, masked: bool) -> Option<Object> {
    let bounds = objects.iter().map(|o| o.bounds).reduce(Rect::union)?;
    let mut group = Object {
        id,
        name: name.into(),
        shape: Shape::Group { objects: Arc::new(objects) },
        bounds,
        points: Vec::new(),
        fill: None,
        stroke: None,
        opacity: 1.0,
        visible: true,
        locked: false,
        look: Default::default(),
    };
    group.look.masked = masked;
    Some(group)
}

impl Editor {
    fn selected_in_order(&self) -> Vec<Object> {
        self.doc.page().objects().filter(|o| self.is_selected(o.id)).cloned().collect()
    }

    /// Groups the selection so its top object clips the rest.
    pub fn group_as_mask(&mut self) -> bool {
        let objects = self.selected_in_order();
        if objects.len() < 2 {
            return false;
        }
        let id = self.alloc_id();
        let Some(group) = group_object(id, "Mask Group", objects, true) else { return false };
        self.replace_selected(vec![group]);
        true
    }

    /// Uses the clipboard's first object as a mask over the selection.
    pub fn paste_as_mask(&mut self) -> bool {
        let Some(mut mask) = self.clipboard.first().cloned() else { return false };
        let mut objects = self.selected_in_order();
        if objects.is_empty() {
            return false;
        }
        mask.id = self.alloc_id();
        objects.push(mask);
        let id = self.alloc_id();
        let Some(group) = group_object(id, "Mask Group", objects, true) else { return false };
        self.replace_selected(vec![group]);
        true
    }

    /// Puts the clipboard inside the selected shape, which becomes the mask.
    pub fn paste_inside(&mut self) -> bool {
        let selected = self.selected_in_order();
        let Some(shape) = selected.last().cloned() else { return false };
        if self.clipboard.is_empty() {
            return false;
        }
        let mut objects: Vec<Object> = self.clipboard.clone();
        for object in &mut objects {
            object.id = self.alloc_id();
        }
        objects.push(shape.clone());
        let id = self.alloc_id();
        let Some(group) = group_object(id, "Mask Group", objects, true) else { return false };
        self.selection = vec![shape.id];
        self.replace_selected(vec![group]);
        true
    }

    /// Turns masking off on the selected mask groups, leaving ordinary groups.
    pub fn remove_masks(&mut self) -> usize {
        let mut count = 0;
        self.for_selected(|o| {
            if o.look.masked {
                o.look.masked = false;
                count += 1;
            }
        });
        count
    }

    /// Copies fill, stroke, opacity and effects from the clipboard to the selection.
    pub fn paste_attributes(&mut self) -> bool {
        let Some(source) = self.clipboard.first().cloned() else { return false };
        let mut changed = false;
        self.for_selected(|o| {
            if o.takes_color() && source.takes_color() {
                o.fill = source.fill;
                o.stroke = source.stroke;
            }
            o.opacity = source.opacity;
            let handles = std::mem::take(&mut o.look.handles);
            let text = o.look.text.clone();
            let masked = o.look.masked;
            o.look = source.look.clone();
            o.look.handles = handles;
            o.look.masked = masked;
            if !matches!(source.shape, Shape::Text { .. }) {
                o.look.text = text;
            }
            changed = true;
        });
        changed
    }

    /// Selects every editable object sharing a fill or stroke color with the selection.
    pub fn select_similar(&mut self) {
        let colors: Vec<_> = self.selected().iter().flat_map(|o| [o.fill, o.stroke.map(|s| s.color)]).flatten().collect();
        if colors.is_empty() {
            return;
        }
        self.selection = self
            .doc
            .page()
            .layers
            .iter()
            .filter(|l| l.visible && !l.locked)
            .flat_map(|l| l.objects.iter())
            .filter(|o| o.visible && !o.locked)
            .filter(|o| o.fill.is_some_and(|c| colors.contains(&c)) || o.stroke.is_some_and(|s| colors.contains(&s.color)))
            .map(|o| o.id)
            .collect();
    }

    /// Selects every editable object that is not selected.
    pub fn select_inverse(&mut self) {
        let current = std::mem::take(&mut self.selection);
        self.select_all();
        self.selection.retain(|id| !current.contains(id));
    }

    /// Cuts the canvas down to the artwork, never growing it.
    pub fn trim_canvas(&mut self) -> bool {
        let page = self.doc.page();
        let Some(area) = page.objects().filter(|o| o.visible && !o.is_web()).map(crate::render::extent).reduce(Rect::union) else {
            return false;
        };
        let Some(area) = page.rect().intersect(area) else { return false };
        let area = Rect { x: area.x.floor(), y: area.y.floor(), w: area.w.ceil(), h: area.h.ceil() };
        self.crop_canvas(area)
    }

    pub fn lock_selected(&mut self) -> usize {
        let count = self.selection.len();
        self.for_selected(|o| o.locked = true);
        self.selection.clear();
        count
    }

    pub fn unlock_all(&mut self) -> usize {
        let mut count = 0;
        for object in self.doc.page_mut().objects_mut().filter(|o| o.locked) {
            object.locked = false;
            count += 1;
        }
        count
    }

    /// Draws the selection into one bitmap that takes its place.
    pub fn flatten_selection(&mut self) -> bool {
        let objects: Vec<Object> = self.selected_in_order().into_iter().filter(|o| !o.is_web()).collect();
        let Some(area) = objects.iter().map(crate::render::extent).reduce(Rect::union) else { return false };
        let area = Rect { x: area.x.floor(), y: area.y.floor(), w: area.w.ceil() + 1.0, h: area.h.ceil() + 1.0 };
        let Some(bitmap) = flatten_objects(&objects, area) else { return false };
        let Some(bitmap) = trim_transparent(bitmap, area) else { return false };
        let (bitmap, at) = bitmap;
        let object = Object::new_bitmap(self.alloc_id(), "Bitmap", bitmap, at.x, at.y);
        self.replace_selected(vec![object]);
        true
    }

    /// Flattens the selected object together with the object right below it.
    pub fn merge_down(&mut self) -> bool {
        let Some(&id) = self.selection.first() else { return false };
        let page = self.doc.page();
        let below = page.layers.iter().find_map(|layer| {
            let index = layer.objects.iter().position(|o| o.id == id)?;
            index.checked_sub(1).map(|i| layer.objects[i].id)
        });
        let Some(below) = below else { return false };
        self.selection = vec![below, id];
        self.flatten_selection()
    }

    /// Moves the objects of every layer into the bottom layer, in drawing order.
    pub fn flatten_layers(&mut self) -> bool {
        let page = self.doc.page_mut();
        if page.layers.len() < 2 {
            return false;
        }
        let objects: Vec<Object> = page.layers.iter_mut().flat_map(|l| std::mem::take(&mut l.objects)).collect();
        for state in &mut page.states {
            let merged: Vec<Object> = state.objects.iter_mut().flat_map(std::mem::take).collect();
            state.objects = vec![merged];
        }
        let mut layer = Layer::new(page.layers[0].name.clone());
        layer.objects = objects;
        page.layers = vec![layer];
        page.active_layer = 0;
        true
    }

    /// Rounds positions and sizes to whole pixels.
    pub fn snap_to_pixel(&mut self) {
        self.for_selected(|o| {
            let b = o.bounds;
            let x = b.x.round();
            let y = b.y.round();
            let target = Rect { x, y, w: (b.right().round() - x).max(1.0), h: (b.bottom().round() - y).max(1.0) };
            o.set_bounds(target);
            for p in &mut o.points {
                p.x = p.x.round();
                p.y = p.y.round();
            }
        });
    }

    /// Runs a projective transform on the selection. Returns how many objects could not be transformed.
    pub fn transform_selected(&mut self, h: &Homography) -> usize {
        let mut skipped = 0;
        self.for_selected(|o| {
            if !o.apply_homography(h) {
                skipped += 1;
            }
        });
        skipped
    }

    /// Spreads the selected objects over states, one each, starting at the first state.
    pub fn distribute_to_states(&mut self) -> usize {
        let page = self.doc.page_mut();
        let ids = self.selection.clone();
        let mut picked = Vec::new();
        for (layer_index, layer) in page.layers.iter_mut().enumerate() {
            let (taken, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut layer.objects).into_iter().partition(|o| ids.contains(&o.id));
            layer.objects = kept;
            picked.extend(taken.into_iter().map(|o| (layer_index, o)));
        }
        let layers = page.layers.len();
        let count = picked.len();
        for (state, (layer_index, object)) in picked.into_iter().enumerate() {
            while page.states.len() <= state {
                let mut new = State::new(format!("State {}", page.states.len() + 1));
                new.objects = vec![Vec::new(); layers];
                page.states.push(new);
            }
            if state == page.active_state || page.layers[layer_index].shared {
                page.layers[layer_index].objects.push(object);
            } else {
                let slots = &mut page.states[state].objects;
                slots.resize(layers, Vec::new());
                slots[layer_index].push(object);
            }
        }
        self.selection.clear();
        count
    }

    /// Moves each selected object onto a new layer of its own, above the active layer.
    pub fn distribute_to_layers(&mut self) -> usize {
        let objects = self.selected_in_order();
        if objects.is_empty() {
            return 0;
        }
        let ids = self.selection.clone();
        let page = self.doc.page_mut();
        for layer in &mut page.layers {
            layer.objects.retain(|o| !ids.contains(&o.id));
        }
        let mut at = page.active_layer + 1;
        let count = objects.len();
        for object in objects {
            let mut layer = Layer::new(if object.name.is_empty() { format!("Layer {}", page.layers.len() + 1) } else { object.name.clone() });
            layer.objects.push(object);
            page.layers.insert(at, layer);
            for state in &mut page.states {
                if !state.objects.is_empty() {
                    let index = at.min(state.objects.len());
                    state.objects.insert(index, Vec::new());
                }
            }
            at += 1;
        }
        page.active_layer = at - 1;
        count
    }

    /// Replaces selected text with vector paths, one group of glyphs per text object.
    pub fn text_to_paths(&mut self) -> usize {
        let selected = self.selected_in_order();
        let mut converted = 0;
        let mut result = Vec::new();
        for object in selected {
            let Shape::Text { content, size } = &object.shape else {
                result.push(object);
                continue;
            };
            let origin = Vec2 { x: object.bounds.x, y: object.bounds.y };
            let glyphs = glyph_outlines(content, *size, &object.look.text, origin, object.bounds.w);
            let mut parts = Vec::new();
            for rings in glyphs {
                let mut rings = rings.into_iter();
                let Some(first) = rings.next() else { continue };
                let points = bridge(first, rings.collect());
                let mut glyph = object.clone();
                glyph.id = self.alloc_id();
                glyph.name = "Glyph".into();
                glyph.shape = Shape::Path { closed: true };
                glyph.bounds = Rect::of_points(&points);
                glyph.points = points;
                glyph.look.text = Default::default();
                parts.push(glyph);
            }
            converted += 1;
            match parts.len() {
                0 => {}
                1 => result.extend(parts),
                _ => {
                    let id = self.alloc_id();
                    if let Some(mut group) = group_object(id, &object.name, parts, false) {
                        group.look.effects = object.look.effects.clone();
                        group.look.blend = object.look.blend;
                        group.opacity = object.opacity;
                        for part in Arc::make_mut(match &mut group.shape {
                            Shape::Group { objects } => objects,
                            _ => unreachable!(),
                        }) {
                            part.look.effects.clear();
                            part.look.blend = Default::default();
                            part.opacity = 1.0;
                        }
                        result.push(group);
                    }
                }
            }
        }
        if converted > 0 {
            self.replace_selected(result);
        }
        converted
    }

    /// Adds a transparent bitmap the size of the canvas, ready to paint on.
    pub fn insert_empty_bitmap(&mut self) -> bool {
        let page = self.doc.page();
        let Some(bitmap) = Bitmap::from_rgba(page.width.max(1), page.height.max(1), vec![0; page.width.max(1) as usize * page.height.max(1) as usize * 4]) else {
            return false;
        };
        let object = Object::new_bitmap(self.alloc_id(), "Bitmap", bitmap, 0.0, 0.0);
        self.add_object(object)
    }

    /// Adds a hotspot or slice covering the selection, or the whole canvas.
    pub fn insert_web(&mut self, kind: WebKind) -> bool {
        let area = self.selection_bounds().unwrap_or_else(|| self.doc.page().rect());
        let object = Object::new_web(self.alloc_id(), kind, area);
        self.add_object(object)
    }
}

/// Crops fully transparent margins off a flattened bitmap.
fn trim_transparent(bitmap: Bitmap, area: Rect) -> Option<(Bitmap, Vec2)> {
    let (w, h) = (bitmap.width(), bitmap.height());
    let opaque = |x: u32, y: u32| bitmap.pixel(x, y).is_some_and(|p| p[3] > 0);
    let rows: Vec<u32> = (0..h).filter(|y| (0..w).any(|x| opaque(x, *y))).collect();
    let cols: Vec<u32> = (0..w).filter(|x| (0..h).any(|y| opaque(*x, y))).collect();
    let (&top, &bottom, &left, &right) = (rows.first()?, rows.last()?, cols.first()?, cols.last()?);
    let (cw, ch) = (right - left + 1, bottom - top + 1);
    let mut rgba = Vec::with_capacity((cw * ch * 4) as usize);
    for y in top..=bottom {
        for x in left..=right {
            rgba.extend_from_slice(&bitmap.pixel(x, y).unwrap_or_default());
        }
    }
    Some((Bitmap::from_rgba(cw, ch, rgba)?, Vec2 { x: area.x + left as f32, y: area.y + top as f32 }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Color, Document};

    fn rect(id: u64, x: f32, color: Color) -> Object {
        Object {
            id,
            name: "Rect".into(),
            shape: Shape::Rect { radius: 0.0 },
            bounds: Rect { x, y: 0.0, w: 10.0, h: 10.0 },
            points: Vec::new(),
            fill: Some(color),
            stroke: None,
            opacity: 1.0,
            visible: true,
            locked: false,
            look: Default::default(),
        }
    }

    fn editor(objects: Vec<Object>) -> Editor {
        let mut doc = Document::new(100, 100);
        doc.next_id = 100;
        doc.pages[0].layers[0].objects = objects;
        Editor::new(doc)
    }

    #[test]
    fn group_as_mask_uses_the_top_object() {
        let mut ed = editor(vec![rect(1, 0.0, Color::BLACK), rect(2, 5.0, Color::WHITE)]);
        ed.selection = vec![1, 2];
        assert!(ed.group_as_mask());
        let group = &ed.doc.page().layers[0].objects[0];
        assert!(group.look.masked);
        assert_eq!(ed.remove_masks(), 1);
    }

    #[test]
    fn select_similar_and_inverse() {
        let red = Color::rgb(255, 0, 0);
        let mut ed = editor(vec![rect(1, 0.0, red), rect(2, 20.0, Color::BLACK), rect(3, 40.0, red)]);
        ed.selection = vec![1];
        ed.select_similar();
        assert_eq!(ed.selection, vec![1, 3]);
        ed.select_inverse();
        assert_eq!(ed.selection, vec![2]);
    }

    #[test]
    fn flatten_makes_one_bitmap() {
        let mut ed = editor(vec![rect(1, 0.0, Color::BLACK), rect(2, 20.0, Color::WHITE)]);
        ed.selection = vec![1, 2];
        assert!(ed.flatten_selection());
        let objects = &ed.doc.page().layers[0].objects;
        assert_eq!(objects.len(), 1);
        assert!(objects[0].is_image());
        assert_eq!(objects[0].bounds.w, 30.0);
    }

    #[test]
    fn distribute_to_states_adds_states() {
        let mut ed = editor(vec![rect(1, 0.0, Color::BLACK), rect(2, 20.0, Color::BLACK), rect(3, 40.0, Color::BLACK)]);
        ed.selection = vec![1, 2, 3];
        assert_eq!(ed.distribute_to_states(), 3);
        let page = ed.doc.page();
        assert_eq!(page.states.len(), 3);
        assert_eq!(page.layers[0].objects.len(), 1);
        assert_eq!(page.states[2].objects[0].len(), 1);
    }

    #[test]
    fn text_becomes_paths() {
        let mut text = rect(1, 0.0, Color::BLACK);
        text.shape = Shape::Text { content: "Hi".into(), size: 30.0 };
        let (w, h) = crate::fonts::measure_text("Hi", 30.0);
        text.bounds = Rect { x: 0.0, y: 0.0, w, h };
        let mut ed = editor(vec![text]);
        ed.selection = vec![1];
        if crate::fonts::face(&Default::default()).is_none() {
            return;
        }
        assert_eq!(ed.text_to_paths(), 1);
        assert!(!matches!(ed.doc.page().layers[0].objects[0].shape, Shape::Text { .. }));
    }
}
