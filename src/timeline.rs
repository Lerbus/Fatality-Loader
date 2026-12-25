pub const WINDOW_FADE: f32 = 0.5;
pub const PULSE_HALF: f32 = 0.702;
pub const PULSE_MIN: f32 = 0.1;
pub const INTRO_TIME: f32 = PULSE_HALF;
pub const SETTLE_TIME: f32 = 0.7;
pub const TILT_TIME: f32 = 0.5;
pub const TEXT_FADE: f32 = 0.7;
pub const HOVER_FADE: f32 = 0.15;

pub const SHOW_PRODUCTS: bool = true;
pub const MESSAGE_AT: f32 = INTRO_TIME + SETTLE_TIME;
pub const SWITCH_FADE: f32 = 0.5;
pub const BUTTON_FADE: f32 = 0.2;
const CHANGELOG_DELAY: f32 = 0.34;
const CHANGELOG_FADE: f32 = 0.35;

pub const PROGRESS_TIME: f32 = 1.0;

pub fn progress_at(t: f32) -> f32 {
    let x = (t / PROGRESS_TIME).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub fn changelog_at(t: f32) -> f32 {
    ease_out_cubic((t - CHANGELOG_DELAY) / CHANGELOG_FADE)
}

pub fn switch_out(t: f32) -> f32 {
    1.0 - (t / SWITCH_FADE).clamp(0.0, 1.0).powi(3)
}

pub fn switch_in(t: f32) -> f32 {
    ease_out_cubic(t / SWITCH_FADE)
}

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn ease_out_quint(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(5)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glitch {
    pub red: (f32, f32),
    pub blue: (f32, f32),
}

const GLITCH_STATES: [(f32, Glitch); 4] = [
    (
        0.15,
        Glitch {
            red: (-1.0, -1.0),
            blue: (0.0, 0.0),
        },
    ),
    (
        0.20,
        Glitch {
            red: (0.0, -1.0),
            blue: (-1.0, 0.0),
        },
    ),
    (
        0.15,
        Glitch {
            red: (0.0, 0.0),
            blue: (-1.0, -1.0),
        },
    ),
    (
        0.15,
        Glitch {
            red: (-1.0, 0.0),
            blue: (0.0, -1.0),
        },
    ),
];

pub fn glitch_at(t: f32) -> Glitch {
    let period: f32 = GLITCH_STATES.iter().map(|s| s.0).sum();
    let mut left = t.rem_euclid(period);
    for (len, state) in GLITCH_STATES {
        if left < len {
            return state;
        }
        left -= len;
    }
    GLITCH_STATES[3].1
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub logo_alpha: f32,
    pub tilt: f32,
    pub text_alpha: f32,
    pub hover: f32,
    pub progress: Option<f32>,
}

fn pulse(t: f32) -> f32 {
    let phase = (t / PULSE_HALF).rem_euclid(2.0);
    let k = if phase < 1.0 { phase } else { 2.0 - phase };
    PULSE_MIN + (1.0 - PULSE_MIN) * k
}

pub fn frame_at(t: f32, hover: f32) -> Frame {
    let logo_alpha = if t < INTRO_TIME {
        pulse(t)
    } else {
        let from = pulse(INTRO_TIME);
        from + (1.0 - from) * ((t - INTRO_TIME) / SETTLE_TIME).min(1.0)
    };
    let after = t - MESSAGE_AT;
    Frame {
        logo_alpha,
        tilt: ease_out_quint(after / TILT_TIME),
        text_alpha: (after / TEXT_FADE).clamp(0.0, 1.0),
        hover,
        progress: None,
    }
}

pub fn logo_frame(t: f32, progress: Option<f32>) -> Frame {
    Frame {
        logo_alpha: pulse(t),
        tilt: 0.0,
        text_alpha: 0.0,
        hover: 0.0,
        progress,
    }
}

pub fn is_settled(t: f32) -> bool {
    t > MESSAGE_AT + TILT_TIME.max(TEXT_FADE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logo_is_fully_lit_when_the_intro_ends() {
        assert!((pulse(0.0) - PULSE_MIN).abs() < 1e-5);
        assert!((pulse(INTRO_TIME) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn message_ends_fully_visible() {
        let f = frame_at(60.0, 0.0);
        assert_eq!((f.logo_alpha, f.tilt, f.text_alpha), (1.0, 1.0, 1.0));
        assert!(is_settled(60.0) && !is_settled(INTRO_TIME));
    }

    #[test]
    fn progress_runs_to_the_end_without_stopping() {
        assert_eq!((progress_at(0.0), progress_at(PROGRESS_TIME)), (0.0, 1.0));
        for i in 0..100 {
            let at = |i: i32| progress_at(PROGRESS_TIME * i as f32 / 100.0);
            assert!(at(i + 1) > at(i));
        }
    }

    #[test]
    fn windows_swap_without_a_jump() {
        assert_eq!((switch_out(0.0), switch_out(SWITCH_FADE)), (1.0, 0.0));
        assert_eq!((switch_in(0.0), switch_in(SWITCH_FADE)), (0.0, 1.0));
    }

    #[test]
    fn glitch_loops_through_its_states() {
        assert_eq!(glitch_at(0.05), glitch_at(0.70));
        assert_eq!(
            glitch_at(0.05),
            Glitch {
                red: (-1.0, -1.0),
                blue: (0.0, 0.0)
            }
        );
        assert_ne!(glitch_at(0.05), glitch_at(0.20));
    }
}
