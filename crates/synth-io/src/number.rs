//! The numbers that Windows' sound devices take a sample as, all with the low byte first.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    F32,
    F64,
    I32,
    I24,
    I16,
    /// A whole number of so many bits, in the lower part of 32.
    Low(u32),
}

impl Kind {
    pub fn bytes(self) -> usize {
        match self { Kind::F64 => 8, Kind::F32 | Kind::I32 | Kind::Low(_) => 4, Kind::I24 => 3, Kind::I16 => 2 }
    }
    /// Safety: `p` is where such a number is.
    pub unsafe fn get(self, p: *const u8) -> f32 {
        unsafe {
            match self {
                Kind::F32 => p.cast::<f32>().read_unaligned(),
                Kind::F64 => p.cast::<f64>().read_unaligned() as f32,
                Kind::I32 => p.cast::<i32>().read_unaligned() as f32 / 2_147_483_648.0,
                Kind::I24 => (i32::from_le_bytes([0, *p, *p.add(1), *p.add(2)]) >> 8) as f32 / 8_388_608.0,
                Kind::I16 => p.cast::<i16>().read_unaligned() as f32 / 32768.0,
                Kind::Low(bits) => p.cast::<i32>().read_unaligned() as f32 / (1_u32 << (bits - 1)) as f32,
            }
        }
    }
    /// Safety: `p` is where such a number has room. A number too large becomes the largest.
    pub unsafe fn put(self, p: *mut u8, x: f32) {
        let whole = |full: f64| (x as f64 * full).round().clamp(-full, full - 1.0) as i32;
        unsafe {
            match self {
                Kind::F32 => p.cast::<f32>().write_unaligned(x),
                Kind::F64 => p.cast::<f64>().write_unaligned(x as f64),
                Kind::I32 => p.cast::<i32>().write_unaligned(whole(2_147_483_648.0)),
                Kind::I24 => p.copy_from_nonoverlapping(whole(8_388_608.0).to_le_bytes().as_ptr(), 3),
                Kind::I16 => p.cast::<i16>().write_unaligned(whole(32768.0) as i16),
                Kind::Low(bits) => p.cast::<i32>().write_unaligned(whole((1_u32 << (bits - 1)) as f64)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_keeps_a_number() {
        for (kind, near) in [(Kind::F32, 0.0), (Kind::F64, 0.0), (Kind::I32, 1e-7), (Kind::I24, 2e-7), (Kind::I16, 2e-5), (Kind::Low(16), 2e-5), (Kind::Low(18), 5e-6), (Kind::Low(20), 2e-6), (Kind::Low(24), 2e-7)] {
            for x in [0.0, 0.5, -0.5, -1.0, 0.1234] {
                let mut b = [0xAA_u8; 9];
                // Safety: room for any of them
                let y = unsafe { kind.put(b.as_mut_ptr(), x); kind.get(b.as_ptr()) };
                assert!((x - y).abs() <= near, "{kind:?}: {x} is {y}");
                assert!(b[kind.bytes()..].iter().all(|b| *b == 0xAA), "{kind:?} writes no more than its bytes");
            }
            if !matches!(kind, Kind::F32 | Kind::F64) {
                let mut b = [0_u8; 4];
                let y = unsafe { kind.put(b.as_mut_ptr(), 1.5); kind.get(b.as_ptr()) };
                assert!(y > 0.999 && y <= 1.0, "{kind:?}: too much is the most, not {y}");
            }
        }
        // in the lower part, with the sign above it
        let mut b = [0_u8; 4];
        unsafe { Kind::Low(24).put(b.as_mut_ptr(), -1.0) };
        assert_eq!(i32::from_le_bytes(b), -8_388_608);
    }
}
