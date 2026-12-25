use crate::{
    canvas::{blend, grey, Canvas, Rgb, ACCENT},
    raster::Mask,
    text,
    timeline::Frame,
};

pub const WIDTH: usize = 280;
pub const HEIGHT: usize = 190;

const LOGO: [(f32, f32); 10] = [
    (120.6, 62.7),
    (166.4, 62.7),
    (166.4, 77.1),
    (134.7, 77.1),
    (134.7, 91.4),
    (157.9, 91.4),
    (157.9, 105.7),
    (134.7, 105.7),
    (134.7, 134.3),
    (120.6, 134.3),
];
const LOGO_PIVOT: (f32, f32) = (143.5, 98.6);
const LOGO_END: (f32, f32) = (139.8, 90.4);
const LOGO_END_ANGLE: f32 = 69.35;
const GRADIENT: [Rgb; 3] = [
    [-1.4437, 0.5807, 1.6017],
    [-0.5308, 0.2116, 0.5863],
    [464.87, -87.19, -165.44],
];
const SHADOW_SIGMA: f32 = 8.0;
const SHADOW_STRENGTH: f32 = 0.9;

const BAR_HEIGHT: usize = 3;
const BAR_TRACK: Rgb = grey(22.0);

const MESSAGE: &str = "No available products";
const TEXT_GREY: f32 = 105.0;
const TEXT_PX: f32 = 14.0;
const TEXT_WEIGHT: f32 = 500.0;
const TEXT_BASELINE: f32 = 148.0;

const CLOSE_GLYPH: [[u8; 7]; 7] = [
    [79, 252, 134, 0, 88, 252, 124],
    [0, 155, 252, 73, 240, 200, 3],
    [0, 12, 219, 255, 246, 30, 0],
    [0, 6, 118, 255, 167, 0, 3],
    [9, 30, 243, 234, 255, 73, 0],
    [0, 197, 240, 27, 203, 228, 12],
    [124, 255, 91, 3, 49, 249, 173],
];
const CLOSE_POS: (usize, usize) = (265, 10);
const CLOSE_HOVER_GREY: f32 = 240.0;
const CLOSE_HIT: (i32, i32, i32, i32) = (258, 4, 276, 22);

pub fn close_hit(x: i32, y: i32) -> bool {
    let (l, t, r, b) = CLOSE_HIT;
    x >= l && x < r && y >= t && y < b
}

fn draw_bar(canvas: &mut Canvas, progress: f32) {
    let r = BAR_HEIGHT as f32 / 2.0;
    let filled = progress * WIDTH as f32;
    for y in 0..BAR_HEIGHT {
        for x in 0..WIDTH {
            let at = x as f32 + 0.5;
            let dx = (r - at).max(at - (filled - r)).max(0.0);
            let dy = y as f32 + 0.5 - r;
            let cover = (r + 0.5 - dx.hypot(dy)).clamp(0.0, 1.0);
            let p = &mut canvas.px[y * WIDTH + x];
            *p = BAR_TRACK;
            blend(p, ACCENT, cover * filled.min(1.0));
        }
    }
}

pub struct Scene {
    text: Mask,
}

impl Default for Scene {
    fn default() -> Self {
        let line = |x| {
            text::line(
                (WIDTH, HEIGHT),
                MESSAGE,
                TEXT_PX,
                TEXT_WEIGHT,
                x,
                TEXT_BASELINE,
            )
        };
        let (_, width) = line(0.0);
        Self {
            text: line(((WIDTH as f32 - width) / 2.0).floor()).0,
        }
    }
}

impl Scene {
    pub fn render(&self, frame: &Frame, out: &mut [u8]) {
        let mut canvas = Canvas::new(WIDTH, HEIGHT);
        if let Some(progress) = frame.progress {
            draw_bar(&mut canvas, progress);
        }
        let px = &mut canvas.px;
        self.draw_logo(frame, px);

        if frame.text_alpha > 0.0 {
            for (p, c) in px.iter_mut().zip(&self.text.data) {
                blend(p, grey(TEXT_GREY), c * frame.text_alpha);
            }
            let level = TEXT_GREY + (CLOSE_HOVER_GREY - TEXT_GREY) * frame.hover;
            for (y, row) in CLOSE_GLYPH.iter().enumerate() {
                for (x, c) in row.iter().enumerate() {
                    let i = (CLOSE_POS.1 + y) * WIDTH + CLOSE_POS.0 + x;
                    blend(
                        &mut px[i],
                        grey(level),
                        *c as f32 / 255.0 * frame.text_alpha,
                    );
                }
            }
        }
        canvas.write_bgra(out);
    }

    fn draw_logo(&self, frame: &Frame, px: &mut [Rgb]) {
        let (sin, cos) = (LOGO_END_ANGLE * frame.tilt).to_radians().sin_cos();
        let cx = LOGO_PIVOT.0 + (LOGO_END.0 - LOGO_PIVOT.0) * frame.tilt;
        let cy = LOGO_PIVOT.1 + (LOGO_END.1 - LOGO_PIVOT.1) * frame.tilt;
        let outline = LOGO.map(|(x, y)| {
            let (x, y) = (x - LOGO_PIVOT.0, y - LOGO_PIVOT.1);
            (cx + x * cos - y * sin, cy + x * sin + y * cos)
        });

        let mut mask = Mask::new(WIDTH, HEIGHT);
        mask.fill_polygon(&outline);
        let shadow = mask.blurred(SHADOW_SIGMA);

        for (i, p) in px.iter_mut().enumerate() {
            let s = shadow.data[i] * SHADOW_STRENGTH * frame.logo_alpha;
            if s <= 0.0 {
                continue;
            }
            blend(p, [0.0; 3], s);
            let c = mask.data[i].min(1.0);
            if c > 0.0 {
                let x = (i % WIDTH) as f32 + 0.5 - cx;
                let y = (i / WIDTH) as f32 + 0.5 - cy;
                let ux = x * cos + y * sin + LOGO_PIVOT.0;
                let uy = -x * sin + y * cos + LOGO_PIVOT.1;
                let color = std::array::from_fn(|k| {
                    (ux * GRADIENT[0][k] + uy * GRADIENT[1][k] + GRADIENT[2][k]).clamp(0.0, 255.0)
                });
                blend(p, color, c * frame.logo_alpha);
            }
        }
    }
}
