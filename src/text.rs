use crate::raster::Mask;
use ab_glyph::{point, Font, FontRef, ScaleFont, VariableFont};

pub fn line(
    size: (usize, usize),
    text: &str,
    px: f32,
    weight: f32,
    x: f32,
    baseline: f32,
) -> (Mask, f32) {
    let mut font = FontRef::try_from_slice(include_bytes!("../assets/fonts/Figtree.ttf"))
        .expect("embedded font is valid");
    font.set_variation(b"wght", weight);
    let scale = px * font.height_unscaled() / font.units_per_em().expect("font has an em size");
    let scaled = font.as_scaled(scale);
    let space = font.glyph_id(' ');

    let mut mask = Mask::new(size.0, size.1);
    let mut pen = 0.0;
    for ch in text.chars() {
        if ch == '\u{200A}' {
            pen += 1.0;
            continue;
        }
        let id = font.glyph_id(ch);
        let glyph = id.with_scale_and_position(scale, point(x + pen, baseline));
        if let Some(outline) = font.outline_glyph(glyph) {
            let min = outline.px_bounds().min;
            outline.draw(|gx, gy, c| {
                let (x, y) = (min.x as i32 + gx as i32, min.y as i32 + gy as i32);
                if (0..size.0 as i32).contains(&x) && (0..size.1 as i32).contains(&y) {
                    let p = &mut mask.data[y as usize * size.0 + x as usize];
                    *p = (*p + c).min(1.0);
                }
            });
        }
        let advance = scaled.h_advance(id);
        pen += if id == space {
            advance.ceil()
        } else {
            (advance + 0.01).round()
        };
    }
    (mask, pen)
}
