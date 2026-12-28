//! What the search already knows about the compositions it met: once it cools down, it mostly tries the same ones again.

/// Compositions that are remembered. The next one in the same slot takes the place of the previous one.
const SLOTS: usize = 1 << 14;

#[derive(Clone, Copy)]
pub struct Known {
    pub penalty: f64,
    /// The cost without its penalty or, when it was refused before the end of its estimate, what it costs at least.
    pub cost: Result<f64, f64>,
}

pub struct Memo {
    slots: Vec<Option<(Key, Known)>>,
}

/// A digest of 128 bits: two compositions of a search never share it in practice.
pub type Key = (u64, u64);

impl Memo {
    pub fn new() -> Self {
        Self { slots: vec![None; SLOTS] }
    }

    pub fn get(&self, key: Key) -> Option<Known> {
        self.slots[key.0 as usize % SLOTS].filter(|(own, _)| *own == key).map(|(_, known)| known)
    }

    pub fn insert(&mut self, key: Key, known: Known) {
        self.slots[key.0 as usize % SLOTS] = Some((key, known));
    }
}

/// The digest of a composition, given as a number for each element.
pub fn key(places: impl Iterator<Item = u64>) -> Key {
    let mix = |hash: u64, value: u64, factor: u64| {
        let product = u128::from(hash ^ value) * u128::from(factor);
        (product as u64) ^ (product >> 64) as u64
    };
    places.fold((0x243F_6A88_85A3_08D3, 0x1319_8A2E_0370_7344), |(a, b), value| {
        (mix(a, value, 0x9E37_79B9_7F4A_7C15), mix(b.rotate_left(23), value, 0xD6E8_FEB8_6659_FD93))
    })
}
