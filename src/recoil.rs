mod profiles {
    include!("spray_profiles.rs");
}
pub const DURATIONS: [f64; 7] = [1.25, 4., 6.5, 2.25, 2.75, 2.5, 1.5];
#[derive(Default, Clone, Debug)]
pub struct Recoil {
    pub age: f64,
    pub pressed: bool,
    pub crouched: bool,
    pub crouch_down: bool,
}
impl Recoil {
    pub fn tick(&mut self, dt: f64, weapon: usize) {
        if dt <= 0. {
            return;
        }
        let d = DURATIONS[weapon.min(6)];
        self.age = if self.pressed {
            (self.age + dt).min(d)
        } else {
            (self.age - dt * d).max(0.)
        };
    }
    pub fn crouch(&mut self, down: bool, toggle: bool) {
        if toggle {
            if down && !self.crouch_down {
                self.crouched = !self.crouched;
            }
        } else {
            self.crouched = down;
        }
        self.crouch_down = down;
    }
    pub fn point(&self, weapon: usize, scale: f64) -> [f64; 2] {
        let p = profile(self.age, self.crouched, weapon);
        [p[0] * scale, p[1] * scale]
    }
}
pub fn profile(age: f64, crouched: bool, weapon: usize) -> [f64; 2] {
    if weapon > 0 && weapon < 7 {
        let sets: [[&[[f64; 2]]; 2]; 6] = [
            [&profiles::ARES_S, &profiles::ARES_C],
            [&profiles::ODIN_S, &profiles::ODIN_C],
            [&profiles::SPECTRE_S, &profiles::SPECTRE_C],
            [&profiles::PHANTOM_S, &profiles::PHANTOM_C],
            [&profiles::VANDAL_S, &profiles::VANDAL_C],
            [&profiles::FRENZY_S, &profiles::FRENZY_C],
        ];
        let p = sets[weapon - 1][crouched as usize];
        let pos = age.clamp(0., DURATIONS[weapon]) * 4.;
        let i = (pos as usize).min(p.len() - 1);
        if i == p.len() - 1 {
            return p[i];
        }
        let t = pos - i as f64;
        return [
            p[i][0] + t * (p[i + 1][0] - p[i][0]),
            p[i][1] + t * (p[i + 1][1] - p[i][1]),
        ];
    }
    let time = [0., 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 1., 1.25];
    let xs = [
        [0., 0., 0., 0., -1., 4., 8., 8., 4., -4., -17.],
        [0., 0., -3., -1., -2., 4., 7., 6., 8., -3., -10.],
    ];
    let ys = [
        [0., 0., 0., 0., -7., -28., -44., -53., -54., -53., -60.],
        [0., 0., 0., 0., 0., -12., -27., -46., -43., -43., -47.],
    ];
    let c = crouched as usize;
    let age = age.max(0.);
    for i in 1..time.len() {
        if age < time[i] {
            let t = (age - time[i - 1]) / (time[i] - time[i - 1]);
            return [
                xs[c][i - 1] + t * (xs[c][i] - xs[c][i - 1]),
                ys[c][i - 1] + t * (ys[c][i] - ys[c][i - 1]),
            ];
        }
    }
    [xs[c][10], ys[c][10]]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reference() {
        let mut r = Recoil {
            pressed: true,
            ..Default::default()
        };
        r.tick(0.6, 0);
        let p = r.point(0, 1.);
        assert!((p[0] - 8.).abs() < 1e-8 && (p[1] + 44.).abs() < 1e-8);
        r.crouch(true, false);
        assert!((r.point(0, 1.)[1] + 27.).abs() < 1e-8);
        for (w, duration) in DURATIONS.iter().enumerate() {
            r.age = 0.;
            r.pressed = true;
            r.tick(100., w);
            assert_eq!(r.age, *duration);
            r.pressed = false;
            r.tick(1., w);
            assert_eq!(r.age, 0.);
        }
    }
    #[test]
    fn stance_toggle() {
        let mut r = Recoil::default();
        r.crouch(true, true);
        assert!(r.crouched);
        r.crouch(true, true);
        assert!(r.crouched);
        r.crouch(false, true);
        r.crouch(true, true);
        assert!(!r.crouched);
    }
}
