//! Draws the overlay images into 32-bit premultiplied ARGB buffers.

use crate::settings::{CrosshairSettings, FrameStyle, RestFrameSettings};

const WHITE: [u8; 3] = [255, 255, 255];
const BLACK: [u8; 3] = [0, 0, 0];

/// The screen as the player sees it.
#[derive(Clone, Copy)]
pub struct View {
    pub width: i32,
    pub height: i32,
    /// Distance from the eyes to the screen, in pixels of that screen.
    pub distance: f32,
}

impl View {
    /// Visual angle (°) of the circle around the screen centre through this point.
    fn fov_at(&self, x: f32, y: f32) -> f32 {
        let radius = (x - self.width as f32 / 2.0).hypot(y - self.height as f32 / 2.0);
        2.0 * (radius / self.distance).atan().to_degrees()
    }

    /// Size in pixels of something that covers this visual angle (°).
    fn pixels(&self, degrees: f32) -> f32 {
        2.0 * self.distance * (degrees / 2.0).to_radians().tan()
    }

    /// Pattern strength: 0 within `inner` degrees, rising linearly to 1 at `outer`.
    fn strength(&self, x: f32, y: f32, inner: i32, outer: i32) -> f32 {
        let width = (outer - inner).max(1) as f32;
        ((self.fov_at(x, y) - inner as f32) / width).clamp(0.0, 1.0)
    }
}

fn pixel(color: [u8; 3], alpha: f32) -> u32 {
    let channel = |c: u8| (c as f32 * alpha + 0.5) as u32;
    let a = (255.0 * alpha + 0.5) as u32;
    a << 24 | channel(color[0]) << 16 | channel(color[1]) << 8 | channel(color[2])
}

/// Draws the rest frame at full strength; the window's own alpha fades it.
pub fn draw_rest_frame(buf: &mut [u32], view: View, settings: &RestFrameSettings) {
    let (inner, outer) = (settings.inner_fov, settings.outer_fov);
    match settings.style {
        FrameStyle::Dots => draw_dots(buf, view, settings),
        FrameStyle::Horizon => draw_horizon(buf, view, inner),
        FrameStyle::Vignette => {
            for (i, px) in buf.iter_mut().enumerate() {
                let (x, y) = (i as i32 % view.width, i as i32 / view.width);
                *px = pixel(BLACK, view.strength(x as f32 + 0.5, y as f32 + 0.5, inner, outer));
            }
        }
    }
}

/// A jittered grid of dots.
fn draw_dots(buf: &mut [u32], view: View, settings: &RestFrameSettings) {
    let radius = (view.pixels(settings.dot_size as f32 / 10.0) / 2.0).max(1.0);
    let cell = radius * (std::f32::consts::PI * 100.0 / settings.dot_density as f32).sqrt();
    let jitter = (cell / 2.0 - radius).max(0.0);

    for row in 0..(view.height as f32 / cell).ceil() as i32 {
        for col in 0..(view.width as f32 / cell).ceil() as i32 {
            let noise = hash(col as u32, row as u32);
            let offset = |bits: u32| ((bits & 0xff) as f32 / 127.5 - 1.0) * jitter;
            let center = (
                (col as f32 + 0.5) * cell + offset(noise),
                (row as f32 + 0.5) * cell + offset(noise >> 8),
            );
            let white = settings.white_dots && noise >> 16 & 1 == 0;
            draw_dot(buf, view, center, radius, if white { WHITE } else { BLACK }, settings);
        }
    }
}

fn draw_dot(buf: &mut [u32], view: View, center: (f32, f32), radius: f32, color: [u8; 3], settings: &RestFrameSettings) {
    let range = |c: f32, max: i32| ((c - radius - 1.0) as i32).max(0)..((c + radius + 2.0) as i32).min(max);
    for y in range(center.1, view.height) {
        for x in range(center.0, view.width) {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let coverage = (radius + 0.5 - (px - center.0).hypot(py - center.1)).clamp(0.0, 1.0);
            if coverage > 0.0 {
                let strength = view.strength(px, py, settings.inner_fov, settings.outer_fov);
                buf[(y * view.width + x) as usize] = pixel(color, coverage * strength);
            }
        }
    }
}

/// A white line with black outlines at mid-height, outside the clear centre.
fn draw_horizon(buf: &mut [u32], view: View, inner: i32) {
    const SOFT_EDGE: i32 = 4;
    let core = (view.height / 720).max(1);
    let middle = view.height as f32 / 2.0;
    let top = view.height / 2 - core * 3 / 2;
    for y in 0..core * 3 {
        let color = if y / core == 1 { WHITE } else { BLACK };
        for x in 0..view.width {
            let strength = view.strength(x as f32 + 0.5, middle, inner, inner + SOFT_EDGE);
            buf[((top + y) * view.width + x) as usize] = pixel(color, strength);
        }
    }
}

/// Draws the cross centred in a square buffer with sides of `side` pixels.
pub fn draw_crosshair(buf: &mut [u32], side: i32, settings: &CrosshairSettings) {
    let [r, g, b, _] = settings.color;
    let thickness = settings.thickness as i32;
    let start = (side - thickness) / 2;
    let bar = start..start + thickness;
    for y in 0..side {
        for x in 0..side {
            let inside = bar.contains(&x) || bar.contains(&y);
            buf[(y * side + x) as usize] = if inside { pixel([r, g, b], 1.0) } else { 0 };
        }
    }
}

fn hash(x: u32, y: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
    h = (h ^ h >> 15).wrapping_mul(0xC2B2_AE3D);
    h ^ h >> 13
}

#[cfg(test)]
mod tests {
    use super::*;

    const STYLES: [FrameStyle; 3] = [FrameStyle::Dots, FrameStyle::Horizon, FrameStyle::Vignette];
    /// A 27" 1440p monitor (59.7 cm wide) seen from 60 cm.
    const VIEW: View = View { width: 2560, height: 1440, distance: 60.0 * 2560.0 / 59.7 };

    fn render(view: View, settings: RestFrameSettings) -> Vec<u32> {
        let mut buf = vec![0; (view.width * view.height) as usize];
        draw_rest_frame(&mut buf, view, &settings);
        buf
    }

    fn alpha(px: u32) -> f64 {
        (px >> 24) as f64 / 255.0
    }

    #[test]
    fn visual_angles_match_the_geometry() {
        // Half of 59.7 cm at 60 cm is atan(0.4975) = 26.45°.
        assert!((VIEW.fov_at(0.0, 720.0) - 52.9).abs() < 0.1);
        assert_eq!(VIEW.fov_at(1280.0, 720.0), 0.0);
        // 1.5° at 60 cm is 1.571 cm.
        assert!((VIEW.pixels(1.5) - 1.571 * 2560.0 / 59.7).abs() < 0.1);
    }

    #[test]
    fn the_centre_is_never_touched() {
        for style in STYLES {
            let buf = render(VIEW, RestFrameSettings { style, ..Default::default() });
            for (i, &px) in buf.iter().enumerate() {
                let (x, y) = ((i as i32 % VIEW.width) as f32, (i as i32 / VIEW.width) as f32);
                assert!(px == 0 || VIEW.fov_at(x + 0.5, y + 0.5) > 36.0, "{style:?} drew at {x},{y}");
            }
        }
    }

    #[test]
    fn dots_cover_the_requested_share() {
        for (dot_density, dot_size) in [(50, 15), (25, 40), (25, 2)] {
            // A small clear area, so nearly the whole screen has the full strength.
            let buf = render(VIEW, RestFrameSettings { dot_density, dot_size, inner_fov: 10, outer_fov: 11, ..Default::default() });
            let edge: Vec<f64> = buf.iter().enumerate()
                .filter(|(i, _)| VIEW.fov_at((*i as i32 % VIEW.width) as f32, (*i as i32 / VIEW.width) as f32) > 12.0)
                .map(|(_, &p)| alpha(p)).collect();
            let covered = edge.iter().sum::<f64>() / edge.len() as f64 * 100.0;
            assert!((covered - dot_density as f64).abs() < 3.0, "{dot_density}% at size {dot_size}: covered {covered}");
        }
    }

    #[test]
    fn white_dots_are_optional() {
        let whites = |white_dots| render(VIEW, RestFrameSettings { white_dots, ..Default::default() })
            .iter().filter(|&&p| p & 0xff > 0).count();
        assert_eq!(whites(false), 0);
        assert!(whites(true) > 0);
    }

    #[test]
    fn pixels_are_premultiplied() {
        for style in STYLES {
            for px in render(VIEW, RestFrameSettings { style, white_dots: true, ..Default::default() }) {
                let a = px >> 24;
                assert!(px >> 16 & 0xff <= a && px >> 8 & 0xff <= a && px & 0xff <= a);
            }
        }
    }

    #[test]
    fn tiny_buffers_do_not_panic() {
        for style in STYLES {
            render(View { width: 16, height: 9, distance: 5.0 }, RestFrameSettings { style, ..Default::default() });
        }
    }
}
