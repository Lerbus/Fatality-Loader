use crate::raster::Mask;

pub type Rgb = [f32; 3];

pub const ACCENT: Rgb = [194.0, 23.0, 80.0];

const PATTERN: [[u8; 5]; 5] = [
    [20, 20, 20, 21, 22],
    [20, 20, 21, 22, 20],
    [20, 21, 22, 20, 20],
    [21, 22, 20, 20, 20],
    [22, 20, 20, 20, 21],
];

pub const fn grey(v: f32) -> Rgb {
    [v; 3]
}

pub fn blend(dst: &mut Rgb, src: Rgb, a: f32) {
    for (d, s) in dst.iter_mut().zip(src) {
        *d += (s - *d) * a;
    }
}

#[derive(Clone)]
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Rgb>,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        let px = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                if y < 2 {
                    ACCENT
                } else {
                    grey(PATTERN[y % 5][x % 5] as f32)
                }
            })
            .collect();
        Self { w, h, px }
    }

    pub fn rect(&mut self, (x, y, w, h): (usize, usize, usize, usize), radius: f32, color: Rgb) {
        let (hw, hh) = (w as f32 / 2.0, h as f32 / 2.0);
        for j in 0..h {
            for i in 0..w {
                let qx = (i as f32 + 0.5 - hw).abs() - hw + radius;
                let qy = (j as f32 + 0.5 - hh).abs() - hh + radius;
                let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius;
                let cover = (0.5 - d).clamp(0.0, 1.0);
                blend(&mut self.px[(y + j) * self.w + x + i], color, cover);
            }
        }
    }

    pub fn mask(&mut self, mask: &Mask, color: Rgb) {
        for (p, c) in self.px.iter_mut().zip(&mask.data) {
            if *c > 0.0 {
                blend(p, color, *c);
            }
        }
    }

    pub fn crop(&self, (x, y, w, h): (usize, usize, usize, usize)) -> Canvas {
        let px = (y..y + h)
            .flat_map(|j| &self.px[j * self.w + x..][..w])
            .copied()
            .collect();
        Canvas { w, h, px }
    }

    pub fn write_bgra_at(&self, out: &mut [u8], stride: usize, x: usize, y: usize) {
        for (j, row) in self.px.chunks_exact(self.w).enumerate() {
            let at = ((y + j) * stride + x) * 4;
            for (o, p) in out[at..at + self.w * 4].chunks_exact_mut(4).zip(row) {
                let b = |v: f32| (v + 0.5) as u8;
                o.copy_from_slice(&[b(p[2]), b(p[1]), b(p[0]), 255]);
            }
        }
    }

    pub fn write_bgra(&self, out: &mut [u8]) {
        self.write_bgra_at(out, self.w, 0, 0);
    }
}
