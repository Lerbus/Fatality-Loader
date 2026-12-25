use crate::{
    canvas::{blend, grey, Canvas, Rgb, ACCENT},
    changelog::{self, Changelog},
    raster::Mask,
    text,
    timeline::Glitch,
};

pub const WIDTH: usize = 680;
pub const HEIGHT: usize = 450;

const BORDER: Rgb = grey(38.0);
const PANEL: Rgb = grey(28.0);
const PANEL_HEADER: Rgb = grey(25.0);
const WHITE: Rgb = grey(245.0);
const DIM: Rgb = grey(106.0);
const ONLINE: Rgb = [119.0, 246.0, 74.0];

const REGULAR: f32 = 500.0;
const SEMIBOLD: f32 = 600.0;
const EXTRABOLD: f32 = 800.0;

const LABELS: &[(&str, f32, f32, f32, Rgb)] = &[
    ("Counter-Strike 2", 74.0, 101.0, SEMIBOLD, WHITE),
    ("Products: 1", 74.0, 119.0, REGULAR, DIM),
    ("fatality cs2", 40.0, 161.0, EXTRABOLD, WHITE),
    ("Status:", 40.0, 179.0, SEMIBOLD, DIM),
    ("Online", 90.0, 179.0, SEMIBOLD, ONLINE),
    ("Version: \u{200A}1.32.1", 217.0, 179.0, SEMIBOLD, DIM),
    ("Changelog", 365.0, 105.0, SEMIBOLD, WHITE),
    ("Expires:", 365.0, 336.0, REGULAR, WHITE),
    ("Last update:", 365.0, 354.0, REGULAR, WHITE),
];

const TITLE: (usize, usize, usize, usize) = (14, 16, 124, 32);
const ACCOUNT: &[(&str, f32)] = &[("never", 336.0), ("1337 days ago", 354.0)];
const ACCOUNT_RIGHT: f32 = 645.0;

const USERNAME: &str = "User";
const USERNAME_RIGHT: f32 = 616.0;
const USERNAME_BASELINE: f32 = 36.0;

const CHANGELOG: &str = "\
loader:
- project created
";

const EXIT: (usize, usize, usize, usize) = (350, 390, 145, 40);
const LOAD: (usize, usize, usize, usize) = (515, 390, 145, 40);

const SOLDIER_POS: (usize, usize) = (33, 89);
const AVATAR_POS: (usize, usize) = (626, 15);
const AVATAR_SIZE: usize = 32;

fn inside((x, y, w, h): (usize, usize, usize, usize), px: i32, py: i32) -> bool {
    (x as i32..(x + w) as i32).contains(&px) && (y as i32..(y + h) as i32).contains(&py)
}

pub fn exit_hit(x: i32, y: i32) -> bool {
    inside(EXIT, x, y)
}

pub fn load_hit(x: i32, y: i32) -> bool {
    inside(LOAD, x, y)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub glitch: Glitch,
    pub exit_hover: f32,
    pub load_hover: f32,
    pub changelog: f32,
    pub scroll: f32,
}

pub struct Products {
    base: Canvas,
    pub changelog: Changelog,
    title: Mask,
    exit: Mask,
    load: Mask,
}

impl Default for Products {
    fn default() -> Self {
        Self::with_changelog(CHANGELOG)
    }
}

impl Products {
    pub fn with_changelog(content: &str) -> Self {
        let line = |s, weight, x, y| text::line((WIDTH, HEIGHT), s, 14.0, weight, x, y).0;
        let part = |(l, t, w, h): (usize, usize, usize, usize), s, px, weight, x, y| {
            text::line((w, h), s, px, weight, x - l as f32, y - t as f32).0
        };
        let mut c = Canvas::new(WIDTH, HEIGHT);
        stripes(&mut c, include_bytes!("../assets/pattern_product.png"));

        c.rect((0, 2, WIDTH, 57), 0.0, PANEL);
        c.rect((0, 59, WIDTH, 1), 0.0, BORDER);
        draw_avatar(&mut c, include_bytes!("../assets/avatar.jpg"));

        panel(&mut c, (20, 80, 310, 350), Some(48));
        draw_png(
            &mut c,
            include_bytes!("../assets/soldier.png"),
            SOLDIER_POS,
            DIM,
        );
        c.rect((30, 140, 290, 50), 4.0, grey(21.0));
        c.rect((31, 141, 288, 48), 3.0, grey(19.0));
        c.rect((28, 156, 2, 18), 0.0, ACCENT);
        for y in [156, 173] {
            blend(&mut c.px[y * WIDTH + 28], PANEL, 0.5);
        }

        panel(&mut c, (350, 80, 310, 210), Some(38));
        panel(&mut c, (350, 310, 310, 60), None);

        for &(s, x, y, weight, color) in LABELS {
            c.mask(&line(s, weight, x, y), color);
        }

        let right = |s, px, weight, end, y| {
            let at = |x| text::line((WIDTH, HEIGHT), s, px, weight, x, y);
            at(end - at(0.0).1).0
        };
        for &(s, y) in ACCOUNT {
            c.mask(&right(s, 14.0, REGULAR, ACCOUNT_RIGHT, y), DIM);
        }
        c.mask(
            &right(USERNAME, 13.0, SEMIBOLD, USERNAME_RIGHT, USERNAME_BASELINE),
            WHITE,
        );

        Self {
            base: c,
            changelog: Changelog::new(content, 14.0, REGULAR),
            title: part(TITLE, "FATALITY", 22.0, EXTRABOLD, 20.0, 40.0),
            exit: part(EXIT, "Exit", 14.0, SEMIBOLD, 410.0, 415.0),
            load: part(LOAD, "Load", 14.0, SEMIBOLD, 572.0, 415.0),
        }
    }

    pub fn render(&self, frame: &Frame, previous: Option<&Frame>, out: &mut [u8]) {
        if previous.is_none() {
            self.base.write_bgra(out);
        }
        if previous.map(|p| (p.changelog, p.scroll)) != Some((frame.changelog, frame.scroll)) {
            let mut c = self.base.crop(changelog::VIEW);
            self.changelog
                .draw(&mut c, frame.scroll, frame.changelog, WHITE);
            c.write_bgra_at(out, WIDTH, changelog::VIEW.0, changelog::VIEW.1);
        }

        let mut c = self.base.crop(TITLE);
        let Glitch { red, blue } = frame.glitch;
        c.mask(&shifted(&self.title, red), [255.0, 0.0, 0.0]);
        c.mask(&shifted(&self.title, blue), [0.0, 0.0, 255.0]);
        c.mask(&self.title, WHITE);
        c.write_bgra_at(out, WIDTH, TITLE.0, TITLE.1);

        for (rect, label, idle, hovered, hover) in [
            (EXIT, &self.exit, DIM, WHITE, frame.exit_hover),
            (LOAD, &self.load, WHITE, ONLINE, frame.load_hover),
        ] {
            let mut color = idle;
            blend(&mut color, hovered, hover);
            let mut c = self.base.crop(rect);
            bordered(&mut c, (0, 0, rect.2, rect.3), 5.0, PANEL);
            c.mask(label, color);
            c.write_bgra_at(out, WIDTH, rect.0, rect.1);
        }
    }
}

fn bordered(c: &mut Canvas, (x, y, w, h): (usize, usize, usize, usize), radius: f32, fill: Rgb) {
    c.rect((x, y, w, h), radius, BORDER);
    c.rect((x + 1, y + 1, w - 2, h - 2), radius - 1.0, fill);
}

fn panel(c: &mut Canvas, (x, y, w, h): (usize, usize, usize, usize), header: Option<usize>) {
    match header {
        None => bordered(c, (x, y, w, h), 4.0, PANEL),
        Some(head) => {
            bordered(c, (x, y, w, h), 4.0, PANEL_HEADER);
            c.rect((x + 1, y + 1 + head, w - 2, 1), 0.0, BORDER);
            let body = y + 2 + head;
            c.rect((x + 1, body, w - 2, 8), 0.0, PANEL);
            c.rect((x + 1, body, w - 2, y + h - 1 - body), 3.0, PANEL);
        }
    }
}

fn shifted(mask: &Mask, (dx, dy): (f32, f32)) -> Mask {
    let mut out = Mask::new(mask.w, mask.h);
    let (ix, iy) = (dx.floor(), dy.floor());
    let (fx, fy) = (dx - ix, dy - iy);
    for (i, &c) in mask.data.iter().enumerate().filter(|(_, c)| **c > 0.0) {
        let x = (i % mask.w) as i32 + ix as i32;
        let y = (i / mask.w) as i32 + iy as i32;
        for (ox, oy, k) in [
            (0, 0, (1.0 - fx) * (1.0 - fy)),
            (1, 0, fx * (1.0 - fy)),
            (0, 1, (1.0 - fx) * fy),
            (1, 1, fx * fy),
        ] {
            let (x, y) = (x + ox, y + oy);
            if (0..mask.w as i32).contains(&x) && (0..mask.h as i32).contains(&y) {
                out.data[y as usize * mask.w + x as usize] += c * k;
            }
        }
    }
    out
}

fn draw_avatar(c: &mut Canvas, bytes: &[u8]) {
    let mut decoder = jpeg_decoder::Decoder::new(bytes);
    let data = decoder.decode().expect("embedded JPEG is valid");
    let info = decoder.info().expect("decoded above");
    let (w, h) = (info.width as usize, info.height as usize);
    let n = info.pixel_format.pixel_bytes();
    assert!(matches!(n, 1 | 3), "avatar.jpg must be RGB or grayscale");

    let side = w.min(h);
    let (left, top) = ((w - side) / 2, (h - side) / 2);
    let span = |i: usize| {
        let a = i * side / AVATAR_SIZE;
        a..((i + 1) * side).div_ceil(AVATAR_SIZE).max(a + 1)
    };
    let r = AVATAR_SIZE as f32 / 2.0;
    for j in 0..AVATAR_SIZE {
        for i in 0..AVATAR_SIZE {
            let mut color = [0.0; 3];
            for y in span(j) {
                for x in span(i) {
                    let p = &data[((top + y) * w + left + x) * n..][..n];
                    for (k, v) in color.iter_mut().enumerate() {
                        *v += p[k.min(n - 1)] as f32;
                    }
                }
            }
            let count = (span(i).len() * span(j).len()) as f32;
            let d = (i as f32 + 0.5 - r).hypot(j as f32 + 0.5 - r);
            let at = (AVATAR_POS.1 + j) * c.w + AVATAR_POS.0 + i;
            blend(
                &mut c.px[at],
                color.map(|v| v / count),
                (r + 0.5 - d).clamp(0.0, 1.0),
            );
        }
    }
}

fn stripes(c: &mut Canvas, bytes: &[u8]) {
    let mut decoder = png::Decoder::new(bytes);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().expect("embedded PNG is valid");
    let mut data = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut data).expect("embedded PNG is valid");
    let (period, rows) = (info.width as usize, info.height as usize);
    for y in 2..c.h.min(rows) {
        let row = &data[y * info.line_size..][..period];
        for x in 0..c.w {
            c.px[y * c.w + x] = grey(row[x % period] as f32);
        }
    }
}

fn draw_png(c: &mut Canvas, bytes: &[u8], (x, y): (usize, usize), color: Rgb) {
    let mut decoder = png::Decoder::new(bytes);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().expect("embedded PNG is valid");
    let mut data = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut data).expect("embedded PNG is valid");
    let (w, h) = (info.width as usize, info.height as usize);
    let n = info.color_type.samples();
    for j in 0..h {
        for i in 0..w {
            let a = data[j * info.line_size + i * n + n - 1] as f32 / 255.0;
            blend(&mut c.px[(y + j) * c.w + x + i], color, a);
        }
    }
}
