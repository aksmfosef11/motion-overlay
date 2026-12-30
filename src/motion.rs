//! Turns mouse movement into the opacity of the rest frame.
//!
//! In a mouse-look game the mouse *is* the camera, so its speed is the rotation
//! speed of the scene. That gives the "opacity follows visual motion" behaviour of
//! Cao et al. (2018) without reading the game's memory or screen.
//!
//! Cao & Kopper (2023) map the 10th to 90th percentile of a known video's optical flow
//! to 0 to 100% opacity. A game has no such range, so the speeds below are design
//! choices, tuned to ignore aiming and react to actual turning.

use crate::settings::RestFrameSettings;

/// Mouse counts per full in-game turn at a typical setup (800 DPI, 40 cm/360°).
/// The sensitivity setting shifts this for faster or slower setups.
const COUNTS_PER_TURN: f32 = 12_600.0;
/// Rotation (°/s) below which the frame stays at its resting opacity.
const START_SPEED: f32 = 30.0;
/// Rotation (°/s) at which the frame reaches its turning opacity.
const FULL_SPEED: f32 = 120.0;

/// How long (s) a turn must last before it counts. Flick shots are shorter, so a
/// series of them does not make the frame pulse in the player's peripheral vision.
const MIN_TURN: f32 = 0.15;

/// Fade time constants (s). The slow release bridges the gaps between mouse swipes.
const ATTACK: f32 = 0.3;
const RELEASE: f32 = 1.2;
/// Used when the frame leaves the screen, so it does not linger over a menu.
const HIDE: f32 = 0.2;

/// The fading state of the rest frame.
#[derive(Clone, Copy)]
pub struct Fader {
    /// Current opacity, 0..=1.
    pub opacity: f32,
    /// Seconds of sustained turning, up to MIN_TURN.
    turning: f32,
}

impl Fader {
    pub const HIDDEN: Self = Self { opacity: 0.0, turning: 0.0 };

    /// Advances to the opacity for a mouse speed in counts per second, `dt` seconds
    /// after the previous step. Returns true once there is nothing left to animate.
    pub fn follow_mouse(&mut self, settings: &RestFrameSettings, counts_per_second: f32, dt: f32) -> bool {
        let amount = turn_amount(settings.sensitivity, counts_per_second);
        self.turning = (self.turning + if amount > 0.0 { dt } else { -dt }).clamp(0.0, MIN_TURN);
        let amount = if self.turning >= MIN_TURN { amount } else { 0.0 };

        let rest = settings.rest_opacity as f32 / 100.0;
        let turn = (settings.turn_opacity as f32 / 100.0).max(rest);
        self.fade_to(rest + (turn - rest) * amount, dt) && counts_per_second == 0.0 && self.turning == 0.0
    }

    /// Fades to a fixed opacity. Returns true once it is reached.
    pub fn fade_to(&mut self, target: f32, dt: f32) -> bool {
        let time_constant = if target > self.opacity {
            ATTACK
        } else if target == 0.0 {
            HIDE
        } else {
            RELEASE
        };
        self.opacity = target + (self.opacity - target) * (-dt / time_constant).exp();
        if (self.opacity - target).abs() < 0.002 {
            self.opacity = target;
        }
        self.opacity == target
    }
}

/// How strongly a mouse speed counts as turning: 0 while aiming, 1 in a fast turn.
fn turn_amount(sensitivity: i32, counts_per_second: f32) -> f32 {
    let gain = 2f32.powf((sensitivity - 5) as f32 / 2.0);
    let speed = counts_per_second * gain * 360.0 / COUNTS_PER_TURN;
    ((speed - START_SPEED) / (FULL_SPEED - START_SPEED)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: RestFrameSettings = RestFrameSettings {
        rest_opacity: 10,
        turn_opacity: 30,
        ..crate::settings::AppSettings::DEFAULT.rest_frame
    };
    const TICK: f32 = 0.033;

    fn counts(degrees_per_second: f32) -> f32 {
        degrees_per_second * COUNTS_PER_TURN / 360.0
    }

    /// Plays (degrees per second, seconds) segments; returns the opacity at every tick.
    fn play(settings: &RestFrameSettings, segments: &[(f32, f32)]) -> Vec<f32> {
        let mut fader = Fader { opacity: settings.rest_opacity as f32 / 100.0, turning: 0.0 };
        let mut opacities = vec![];
        for &(speed, seconds) in segments {
            for _ in 0..(seconds / TICK) as i32 {
                fader.follow_mouse(settings, counts(speed), TICK);
                opacities.push(fader.opacity);
            }
        }
        opacities
    }

    #[test]
    fn aiming_keeps_the_resting_opacity() {
        assert!(play(&S, &[(25.0, 3.0)]).iter().all(|&o| o == 0.10));
    }

    #[test]
    fn flick_shots_do_not_pulse() {
        let flicks = [(400.0, 0.1), (0.0, 0.4)].repeat(10);
        assert!(play(&S, &flicks).iter().all(|&o| o == 0.10));
    }

    #[test]
    fn a_sustained_turn_reaches_the_turning_opacity_and_fades_back() {
        let opacities = play(&S, &[(200.0, 1.5), (0.0, 8.0)]);
        let peak = opacities.iter().copied().fold(0.0, f32::max);
        assert!(peak > 0.29 && peak <= 0.30, "peak {peak}");
        assert_eq!(*opacities.last().unwrap(), 0.10);
    }

    #[test]
    fn turning_with_repeated_swipes_does_not_flicker() {
        let swipes = [(200.0, 0.35), (0.0, 0.2)].repeat(10);
        let settled = &play(&S, &swipes)[80..];
        let ripple = settled.iter().copied().fold(0.0, f32::max) - settled.iter().copied().fold(1.0, f32::min);
        assert!(ripple < 0.08, "ripple {ripple}");
    }

    #[test]
    fn higher_sensitivity_reacts_to_slower_turns() {
        let peak = |sensitivity| *play(&RestFrameSettings { sensitivity, ..S }, &[(60.0, 1.0)]).last().unwrap();
        assert!(peak(1) < peak(5) && peak(5) < peak(10));
    }

    #[test]
    fn turning_never_makes_the_frame_fainter() {
        let inverted = RestFrameSettings { rest_opacity: 60, turn_opacity: 20, ..S };
        assert!(play(&inverted, &[(500.0, 1.0)]).iter().all(|&o| o == 0.60));
    }

    #[test]
    fn fade_is_independent_of_tick_rate_and_settles() {
        let (mut once, mut split) = (Fader::HIDDEN, Fader::HIDDEN);
        once.fade_to(1.0, 0.1);
        (0..10).for_each(|_| { split.fade_to(1.0, 0.01); });
        assert!((once.opacity - split.opacity).abs() < 0.001);
        assert!(once.fade_to(0.0, 10.0));
    }
}
