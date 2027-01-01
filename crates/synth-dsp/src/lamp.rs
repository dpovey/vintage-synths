//! A light bulb and the light sensors around it, for effects that are moved by light. The bulb is a hot wire: it warms by the power in it, cools by what it
//! shines, and lags behind. A sensor conducts as long as light sets charges free in it: many at once, and then they find each other ever more slowly as they get
//! fewer, so it is quick to answer light and slow to forget it.
//!
//! `Coupled` is an LED with such sensors, a Hamamatsu one; `led_cell` has a Vactec one, with a law of its own.
//!
//! The values are those of one unit of 1968, fitted to what was published of it; `notes/phase-se68.md` says how and how well.

/// Of the bulb, 28 V and 40 mA when fully lit: its resistance cold, how hot it is when fully lit, and its power then.
const COLD_OHMS: f32 = 105.0;
const LIT_K: f32 = 1458.0;
const LIT_W: f32 = 1.12;
const ROOM_K: f32 = 300.0;
/// Joules for each kelvin.
const HEAT: f32 = 4.167e-5;
/// How steeply its light grows with its heat, in kelvin: light of 700 nm by Wien's law.
const COLOUR_K: f32 = 20_614.0;

#[derive(Clone, Copy)]
pub struct Lamp {
    kelvin: f32,
}
impl Lamp {
    /// Lit steadily by this current.
    pub fn steady(amps: f32) -> Self {
        let (mut low, mut high) = (ROOM_K, 2.0 * LIT_K);
        for _ in 0..40 {
            let mid = 0.5 * (low + high);
            if Self::watts(amps, mid) > 0.0 { low = mid } else { high = mid }
        }
        Self { kelvin: low }
    }
    pub fn ohms(&self) -> f32 {
        Self::ohms_at(self.kelvin)
    }
    fn ohms_at(kelvin: f32) -> f32 {
        COLD_OHMS * (kelvin / ROOM_K).powf(1.2)
    }
    /// What warms it, less what it gives off.
    fn watts(amps: f32, kelvin: f32) -> f32 {
        amps * amps * Self::ohms_at(kelvin) - LIT_W * (kelvin.powi(4) - ROOM_K.powi(4)) / LIT_K.powi(4)
    }
    /// `seconds` on with this current, at most a millisecond.
    pub fn step(&mut self, amps: f32, seconds: f32) {
        self.kelvin = (self.kelvin + seconds / HEAT * Self::watts(amps, self.kelvin)).max(ROOM_K);
    }
    /// 1 when fully lit.
    pub fn light(&self) -> f32 {
        (COLOUR_K * (1.0 / LIT_K - 1.0 / self.kelvin)).exp()
    }
}

/// What a sensor is made like. Conductance is in microsiemens.
#[derive(Clone, Copy)]
pub struct Cell {
    /// How fast full light sets charges free.
    pub gain: f32,
    /// How fast they find each other: `loss * conductance^LAW` a second.
    pub loss: f32,
    /// What it conducts in the dark.
    pub dark: f32,
    /// What is left of its resistance in any light, in ohms.
    pub least: f32,
}
const LAW: f32 = 2.0394;

#[derive(Clone, Copy)]
pub struct Sensor {
    cell: Cell,
    lit: f32,
}
impl Sensor {
    /// After a long time in this light.
    pub fn steady(cell: Cell, light: f32) -> Self {
        Self { cell, lit: (cell.gain * light / cell.loss).powf(1.0 / LAW) }
    }
    /// The light in which a cell with `gain` equal to `loss` comes to conduct so many microsiemens: for one whose data sheet says what it comes to.
    pub fn light_for(microsiemens: f32) -> f32 {
        microsiemens.powf(LAW)
    }
    pub fn step(&mut self, light: f32, seconds: f32) {
        let c = &self.cell;
        self.lit = (self.lit + seconds * c.gain * light) / (1.0 + seconds * c.loss * self.lit.powf(LAW - 1.0));
    }
    pub fn ohms(&self) -> f32 {
        1e6 / (self.lit + self.cell.dark) + self.cell.least
    }
}

/// An LED and light sensors in one dark case, which an LED has no lag of its own in: a Hamamatsu P873-13, by its data sheet. `notes/filter-mu72.md` says how its speeds were chosen.
#[derive(Clone, Copy)]
pub struct Coupled {
    sensor: Sensor,
}
/// What the sheet's curve comes to, in kiloohms by milliamperes.
const SHEET: (f32, f32, f32) = (20.5, 1.1, 1.3);
/// The law of how it gets there is that of `Sensor`. How fast is ours: the middle of what its data sheet and its maker's catalogue leave open, and when it gets darker so many times as fast.
const FORGETS: Cell = Cell { gain: 0.35, loss: 0.35, dark: 0.1, least: 0.0 };
const DARKER: f32 = 1.3 / 0.35;
impl Coupled {
    /// What a sensor conducts in the dark, in siemens.
    pub const DARK: f32 = 1e-6 * FORGETS.dark;
    /// Siemens of a sensor after long in the light of so many amperes, without what it conducts in the dark.
    pub fn lit(amperes: f32) -> f32 {
        1e-3 / (SHEET.0 * (amperes * 1e3).max(1e-6).powf(-SHEET.1) + SHEET.2)
    }
    fn light(amperes: f32) -> f32 {
        Sensor::light_for(1e6 * Self::lit(amperes))
    }
    /// After a long time with so many amperes in its LED.
    pub fn steady(amperes: f32) -> Self {
        Self { sensor: Sensor::steady(FORGETS, Self::light(amperes)) }
    }
    /// In the dark, and never lit.
    pub fn dark() -> Self {
        Self { sensor: Sensor::steady(FORGETS, 0.0) }
    }
    /// `seconds` on with so many amperes, at most a few milliseconds.
    pub fn step(&mut self, amperes: f32, seconds: f32) {
        let faster = if 1e6 * Self::lit(amperes) < 1e6 / self.sensor.ohms() - FORGETS.dark { DARKER } else { 1.0 };
        self.sensor.step(Self::light(amperes), faster * seconds);
    }
    pub fn ohms(&self) -> f32 {
        self.sensor.ohms()
    }
}
