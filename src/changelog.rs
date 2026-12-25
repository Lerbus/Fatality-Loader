use crate::{
    canvas::{blend, grey, Canvas},
    raster::Mask,
    text,
};

type Rect = (usize, usize, usize, usize);

pub const VIEW: Rect = (351, 120, 308, 169);
const TEXT_LEFT: usize = 14;
const TEXT_WIDTH: f32 = 262.0;
const FIRST_BASELINE: usize = 27;
const LINE_HEIGHT: usize = 17;
const BOTTOM_SPACE: usize = 14;

const TRACK: Rect = (301, 4, 3, 161);
const MIN_THUMB: f32 = 11.0;
const GRAB_MARGIN: i32 = 5;

pub const WHEEL_STEP: f32 = 3.0 * LINE_HEIGHT as f32;

pub struct Changelog {
    text: Mask,
}

impl Changelog {
    pub fn new(content: &str, px: f32, weight: f32) -> Self {
        let measure = |s: &str| text::line((1, 1), s, px, weight, 0.0, 0.0).1;
        let lines: Vec<String> = content.lines().flat_map(|l| wrap(l, &measure)).collect();
        let last = FIRST_BASELINE + LINE_HEIGHT * lines.len().saturating_sub(1);
        let mut text = Mask::new(VIEW.2, last + BOTTOM_SPACE);
        for (i, line) in lines.iter().enumerate() {
            let baseline = FIRST_BASELINE + LINE_HEIGHT * i;
            let top = baseline + 1 - LINE_HEIGHT;
            let height = 2 * LINE_HEIGHT;
            let left = TEXT_LEFT as f32;
            let strip = text::line(
                (VIEW.2, height),
                line,
                px,
                weight,
                left,
                (baseline - top) as f32,
            )
            .0;
            for (d, s) in text.data[top * VIEW.2..].iter_mut().zip(strip.data) {
                *d = (*d + s).min(1.0);
            }
        }
        Self { text }
    }

    pub fn max_scroll(&self) -> f32 {
        self.text.h.saturating_sub(VIEW.3) as f32
    }

    fn thumb_height(&self) -> f32 {
        (TRACK.3 as f32 * VIEW.3 as f32 / self.text.h as f32).clamp(MIN_THUMB, TRACK.3 as f32)
    }

    pub fn drag_ratio(&self) -> f32 {
        self.max_scroll() / (TRACK.3 as f32 - self.thumb_height()).max(1.0)
    }

    pub fn draw(&self, view: &mut Canvas, scroll: f32, alpha: f32, color: [f32; 3]) {
        let max = self.max_scroll();
        let offset = scroll.clamp(0.0, max).round() as usize;
        for (p, m) in view.px.iter_mut().zip(&self.text.data[offset * VIEW.2..]) {
            blend(p, color, m * alpha);
        }
        if max > 0.0 {
            let (x, y, w, h) = TRACK;
            let thumb = self.thumb_height();
            let top = (h as f32 - thumb) * scroll.clamp(0.0, max) / max;
            view.rect(TRACK, 1.0, grey(22.0));
            view.rect(
                (x, y + top.round() as usize, w, thumb.floor() as usize),
                1.0,
                grey(25.0),
            );
        }
    }
}

pub fn view_hit(x: i32, y: i32) -> bool {
    let (l, t, w, h) = VIEW;
    (l as i32..(l + w) as i32).contains(&x) && (t as i32..(t + h) as i32).contains(&y)
}

pub fn scrollbar_hit(x: i32, y: i32) -> bool {
    let left = (VIEW.0 + TRACK.0) as i32;
    view_hit(x, y) && (left - GRAB_MARGIN..left + TRACK.2 as i32 + GRAB_MARGIN).contains(&x)
}

fn wrap(line: &str, measure: &impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in line.split(' ') {
        let current = lines.last_mut().expect("never empty");
        let longer = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if current.is_empty() || measure(&longer) <= TEXT_WIDTH {
            *current = longer;
        } else {
            lines.push(word.to_string());
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_lines(n: usize) -> Changelog {
        Changelog::new(&vec!["- entry"; n].join("\n"), 14.0, 500.0)
    }

    #[test]
    fn scrolls_only_when_text_does_not_fit() {
        assert_eq!(with_lines(2).max_scroll(), 0.0);
        assert_eq!(with_lines(8).max_scroll(), 0.0);
        assert!(with_lines(9).max_scroll() > 0.0);
        assert!(with_lines(40).max_scroll() > with_lines(20).max_scroll());
        assert_eq!(Changelog::new("", 14.0, 500.0).max_scroll(), 0.0);
    }

    #[test]
    fn dragging_the_thumb_reaches_the_end() {
        let c = with_lines(40);
        let travel = TRACK.3 as f32 - c.thumb_height();
        assert!((travel * c.drag_ratio() - c.max_scroll()).abs() < 0.01);
    }

    #[test]
    fn wraps_like_the_original() {
        let measure = |s: &str| text::line((1, 1), s, 14.0, 500.0, 0.0, 0.0).1;
        assert_eq!(
            wrap(
                "- fixed new workshop config and script load failure",
                &measure
            ),
            ["- fixed new workshop config and script", "load failure"]
        );
        assert_eq!(
            wrap(
                "- added rapidfire (charging and discharging depends on the last shot",
                &measure
            ),
            [
                "- added rapidfire (charging and",
                "discharging depends on the last shot"
            ]
        );
    }
}
