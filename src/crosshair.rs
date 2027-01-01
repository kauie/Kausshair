use crate::settings::{Crosshair, colorref_to_rgb};

pub fn distance(v: &Crosshair, mut x: f64, mut y: f64) -> f64 {
    let half = v.size as f64 * 0.5;
    let width = v.stroke.min(v.size) as f64 * 0.5;
    let rect = |u: f64, b: f64| u.max(b).min(0.) + u.max(0.).hypot(b.max(0.));
    let gap = (v.gap as f64 * 0.5).min(half - 0.5);
    let d = if v.shape == 3 {
        x.hypot(y) - half
    } else if v.shape == 4 && y < 0. {
        rect((x.abs() - half).max(gap - x.abs()), -y - width)
    } else if v.shape == 2 {
        (x.hypot(y) - (half - width)).abs() - width
    } else {
        if v.shape == 1 {
            let a = (x + y) * std::f64::consts::FRAC_1_SQRT_2;
            y = (x - y) * std::f64::consts::FRAC_1_SQRT_2;
            x = a;
        }
        let major = x.abs().max(y.abs());
        let minor = x.abs().min(y.abs());
        rect((major - half).max(gap - major), minor - width)
    };
    if v.dot && v.shape != 3 {
        d.min(x.hypot(y) - v.size.min(v.stroke) as f64 * 0.5)
    } else {
        d
    }
}
pub fn pixel(v: &Crosshair, x: f64, y: f64) -> u32 {
    let d = distance(v, x, y);
    let fill = (0.5 - d).clamp(0., 1.);
    let alpha = (0.5 + if v.outline { 1. } else { 0. } - d).clamp(0., 1.);
    let edge = alpha - fill;
    let fg = colorref_to_rgb(v.fill);
    let bg = colorref_to_rgb(v.edge);
    let mut out = ((alpha * 255.).round() as u32) << 24;
    for shift in [16, 8, 0] {
        out |= ((((fg >> shift) & 255) as f64 * fill + ((bg >> shift) & 255) as f64 * edge).round()
            as u32)
            << shift;
    }
    out
}
pub fn bitmap(v: &Crosshair, display_width: i32, display_height: i32) -> (i32, i32, Vec<u32>) {
    let mut w = v.size as i32 + 6;
    let mut h = w;
    w += (w ^ display_width) & 1;
    h += (h ^ display_height) & 1;
    let pixels = (0..w * h)
        .map(|i| {
            pixel(
                v,
                (i % w) as f64 + 0.5 - w as f64 * 0.5,
                (i / w) as f64 + 0.5 - h as f64 * 0.5,
            )
        })
        .collect();
    (w, h, pixels)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shapes() {
        for shape in 0..5 {
            let c = Crosshair {
                shape,
                ..Default::default()
            };
            let (w, h, p) = bitmap(&c, 1920, 1080);
            assert_eq!(w % 2, 0);
            assert_eq!(h % 2, 0);
            assert!(p.iter().any(|v| v >> 24 > 0));
            assert!(p.contains(&0));
        }
        let c = Crosshair::default();
        assert!(distance(&c, 0., 0.) > 0.);
        let d = Crosshair { dot: true, ..c };
        assert!(distance(&d, 0., 0.) < 0.);
    }
    #[test]
    fn legacy_colors() {
        let c = Crosshair {
            shape: 3,
            fill: 0x0000ff,
            ..Default::default()
        };
        assert_eq!(pixel(&c, 0., 0.), 0xffff0000);
    }
}
