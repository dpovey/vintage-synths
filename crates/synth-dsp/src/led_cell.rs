//! An LED and the light sensors in one case with it, for effects that are moved by light. Unlike the bulb in `lamp`, an LED shines at once as its current says, so all that lags is the
//! sensor. In the light it gains charges in step with the current, until it conducts what it does in the long run. In the dark they find each other, ever more slowly as they get fewer.
//! This is a Vactec one; `lamp::Coupled` is a Hamamatsu one, with the law of the bulb's sensors.

/// A type of sensor and its LED, by its data sheet or a measurement.
pub struct Kind {
    /// What it comes to conduct: milliamperes in the LED and microsiemens, both going up. Between two points and beyond the ends it goes by a power of the current.
    pub rests: &'static [(f32, f32)],
    /// How much more it conducts each millisecond in the light of a milliampere, in microsiemens.
    pub builds: f32,
    /// What it loses each millisecond in the dark: `loses * microsiemens^LAW`.
    pub loses: f32,
    pub law: f32,
}

/// Two sensors beside one LED. Where they rest, from 1 mA up, is the middle of two old Vactec ones with both their sensors, measured at modularsynthesis.com/vactrols. Below that we found
/// no measurement: it goes on as the data sheet's curve for one sensor does, kept in the dark before. The sheet warns that at 1 mA and less a unit may conduct far less than that.
/// How fast it answers is fitted to the same sheet's curves for light that goes on and off at 10 and 40 mA, by `scripts/led_cell_fit.py`: it conducts 0.64 to 2.1 times what they say, and mostly within
/// a third.
pub const VTL5C3_2: Kind = Kind {
    rests: &[(0.15, 2.17), (0.2, 3.85), (0.3, 7.7), (0.5, 17.6), (1.0, 48.5), (2.0, 99.0), (5.0, 236.0), (10.0, 418.0), (20.0, 730.0), (40.0, 1090.0)],
    builds: 3.296,
    loses: 0.0188,
    law: 1.577,
};

#[derive(Clone, Copy)]
pub struct LedCell {
    kind: &'static Kind,
    microsiemens: f32,
}
impl LedCell {
    /// After a long time with this current.
    pub fn steady(kind: &'static Kind, milliamperes: f32) -> Self {
        Self { kind, microsiemens: kind.rest(milliamperes) }
    }
    /// `seconds` on, a millisecond at most.
    pub fn step(&mut self, milliamperes: f32, seconds: f32) {
        let (k, ms, rest, now) = (self.kind, 1e3 * seconds, self.kind.rest(milliamperes), self.microsiemens);
        self.microsiemens = if now < rest {
            (now + ms * k.builds * milliamperes).min(rest)
        } else if now > rest {
            let law = k.law - 1.0;
            (now.powf(-law) + law * k.loses * ms).powf(-1.0 / law).max(rest)
        } else {
            rest
        };
    }
    pub fn siemens(&self) -> f32 {
        1e-6 * self.microsiemens
    }
}
impl Kind {
    /// Microsiemens after a long time with this current.
    pub fn rest(&self, milliamperes: f32) -> f32 {
        if milliamperes <= 0.0 { return 0.0 }
        let i = self.rests.iter().skip(1).position(|p| p.0 >= milliamperes).unwrap_or(self.rests.len() - 2);
        let ((a, x), (b, y)) = (self.rests[i], self.rests[i + 1]);
        x * (milliamperes / a).powf((y / x).ln() / (b / a).ln())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_rests_where_it_was_measured() {
        for (ma, us) in VTL5C3_2.rests {
            let mut c = LedCell::steady(&VTL5C3_2, *ma);
            assert!((1e6 * c.siemens() / us - 1.0).abs() < 1e-3);
            // and it gets there from the dark and from the brightest light
            for from in [0.0, 40.0] {
                c = LedCell::steady(&VTL5C3_2, from);
                for _ in 0..3000 { c.step(*ma, 1e-3); }
                assert!((1e6 * c.siemens() / us - 1.0).abs() < 1e-3, "{ma} mA from {from}");
            }
        }
        assert!(VTL5C3_2.rest(0.0) == 0.0 && VTL5C3_2.rest(1e-4) > 0.0 && VTL5C3_2.rest(1e-4) < 1e-3);
    }
    /// The data sheet's curves are of one sensor with other resting values, so this begins and ends at theirs. Milliseconds after the light goes on or off, and kiloohms.
    #[test]
    fn it_follows_the_light_about_as_the_data_sheet_has_it() {
        const SHEET: Kind = Kind { rests: &[(10.0, 400.0), (40.0, 1000.0)], ..VTL5C3_2 };
        let on: [(f32, &[(f32, f32)]); 2] = [(40.0, &[(0.5, 18.0), (1.0, 6.6), (2.0, 2.9), (4.0, 1.33), (8.0, 1.0)]), (10.0, &[(1.0, 52.0), (2.0, 19.5), (4.0, 7.0), (6.0, 4.0), (10.0, 2.55)])];
        let off: [(f32, &[(f32, f32)]); 2] = [(40.0, &[(3.0, 3.7), (10.0, 21.0), (20.0, 92.0), (40.0, 290.0), (100.0, 900.0)]), (10.0, &[(5.0, 17.0), (10.0, 42.0), (20.0, 140.0), (40.0, 350.0), (97.0, 1000.0)])];
        for (light, curves) in [(true, on), (false, off)] {
            for (ma, points) in curves {
                for step in [0.02, 0.5] {
                    let mut c = LedCell::steady(&SHEET, if light { 0.0 } else { ma });
                    let mut ms = 0.0;
                    for (at, kiloohms) in points {
                        while ms < at - 0.5 * step { c.step(if light { ma } else { 0.0 }, 1e-3 * step); ms += step }
                        let times = c.siemens() * 1e3 * kiloohms;
                        println!("{ma} mA {}, {at} ms in steps of {step}: {:.2} kiloohms, sheet {kiloohms}", if light { "on" } else { "off" }, 1e-3 / c.siemens());
                        assert!(times > 0.55 && times < 2.2);
                    }
                }
            }
        }
    }
}
