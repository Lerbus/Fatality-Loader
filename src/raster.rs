pub struct Mask {
    pub w: usize,
    pub h: usize,
    pub data: Vec<f32>,
}

impl Mask {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            data: vec![0.0; w * h],
        }
    }

    pub fn fill_polygon(&mut self, pts: &[(f32, f32)]) {
        const SUB: usize = 16;
        let top = pts.iter().map(|p| p.1).fold(f32::MAX, f32::min).max(0.0) as usize;
        let bottom = pts
            .iter()
            .map(|p| p.1)
            .fold(f32::MIN, f32::max)
            .ceil()
            .max(0.0) as usize;
        let mut xs = Vec::with_capacity(pts.len());
        for y in top..bottom.min(self.h) {
            let row = &mut self.data[y * self.w..(y + 1) * self.w];
            for s in 0..SUB {
                let sy = y as f32 + (s as f32 + 0.5) / SUB as f32;
                xs.clear();
                for i in 0..pts.len() {
                    let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                    if (a.1 <= sy) != (b.1 <= sy) {
                        xs.push(a.0 + (sy - a.1) / (b.1 - a.1) * (b.0 - a.0));
                    }
                }
                xs.sort_by(f32::total_cmp);
                for span in xs.chunks_exact(2) {
                    let (l, r) = (span[0].max(0.0), span[1].min(self.w as f32));
                    for x in l as usize..(r.ceil().max(0.0) as usize).min(self.w) {
                        let cover = r.min(x as f32 + 1.0) - l.max(x as f32);
                        row[x] += cover.max(0.0) / SUB as f32;
                    }
                }
            }
        }
    }

    pub fn blurred(&self, sigma: f32) -> Mask {
        let radius = (sigma * 3.0).ceil() as isize;
        let mut kernel: Vec<f32> = (-radius..=radius)
            .map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp())
            .collect();
        let sum: f32 = kernel.iter().sum();
        kernel.iter_mut().for_each(|k| *k /= sum);

        let (w, h) = (self.w as isize, self.h as isize);
        let pass = |src: &[f32], dx: isize, dy: isize| {
            let mut out = vec![0.0; src.len()];
            for y in 0..h {
                for x in 0..w {
                    let mut acc = 0.0;
                    for (k, o) in kernel.iter().zip(-radius..) {
                        let (sx, sy) = (x + dx * o, y + dy * o);
                        if sx >= 0 && sy >= 0 && sx < w && sy < h {
                            acc += k * src[(sy * w + sx) as usize];
                        }
                    }
                    out[(y * w + x) as usize] = acc;
                }
            }
            out
        };
        let data = pass(&pass(&self.data, 1, 0), 0, 1);
        Mask {
            w: self.w,
            h: self.h,
            data,
        }
    }
}
