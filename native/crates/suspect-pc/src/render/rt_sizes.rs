//! Per-device native RT prebuild sizes. Inspired by Tequila 6c821b9a6.
//! Cache only the aligned sizes, never resources, geometry contents or pointers.
use super::{BOTTOM, Geometry, Sum, TOP};
use std::hash::Hasher;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

const MAX: usize = 32;
const SLOTS: usize = 1024;
type Shape = [u64; 5];
type Sizes = [u64; 3];

fn shape(g: &Geometry) -> Shape {
    // Keep all source shape bits used by Geometry::for_card, even if the
    // translation discards some. Transform presence is the only varying address
    // property in driver_sizes. Index presence follows the format and counts.
    let w = &g.0;
    if g.of_triangles() {
        [w[0], u64::from(g.transform() != 0), w[2], w[3], g.stride()]
    } else {
        [w[0], w[1], 0, 0, g.stride()]
    }
}

#[derive(Default)]
struct Entry {
    header: Option<[u32; 3]>,
    shapes: Vec<Shape>,
    sizes: Sizes,
}

pub(super) struct Cache {
    slots: Box<[Mutex<Entry>]>,
    verify: bool,
    bad: AtomicBool,
    hits: AtomicU64,
    misses: AtomicU64,
    bypass: AtomicU64,
}

impl Cache {
    pub(super) fn configured() -> Self {
        match std::env::var("SUSPECT_NATIVE_RT_SIZE_CACHE").as_deref() {
            Ok("1") => Self::new(SLOTS, false),
            Ok("verify") => Self::new(SLOTS, true),
            _ => Self::new(0, false),
        }
    }

    fn new(n: usize, verify: bool) -> Self {
        Self {
            slots: (0..n).map(|_| Mutex::new(Entry::default())).collect(),
            verify,
            bad: AtomicBool::new(false),
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
            bypass: AtomicU64::new(0),
        }
    }

    pub(super) fn query(
        &self,
        header: [u32; 3],
        geo: &[Geometry],
        driver: impl FnOnce() -> Sizes,
    ) -> Sizes {
        if self.slots.is_empty() || self.bad.load(Relaxed) {
            return driver();
        }
        if geo.len() > MAX
            || !matches!(header[0], TOP | BOTTOM)
            || (header[0] == TOP && !geo.is_empty())
            || geo.iter().any(|g| g.0[0] as u32 > 1)
        {
            self.bypass.fetch_add(1, Relaxed);
            return driver();
        }
        let mut h = Sum::default();
        for word in header {
            h.write_u32(word);
        }
        for g in geo {
            for word in shape(g) {
                h.write_u64(word);
            }
        }
        let slot = &self.slots[h.finish() as usize % self.slots.len()];
        // Never wait for another caller, and never hold a slot across a driver call.
        let Ok(entry) = slot.try_lock() else {
            self.bypass.fetch_add(1, Relaxed);
            return driver();
        };
        if entry.header == Some(header) && entry.shapes.iter().copied().eq(geo.iter().map(shape)) {
            let cached = entry.sizes;
            drop(entry);
            self.hits.fetch_add(1, Relaxed);
            if !self.verify {
                return cached;
            }
            let actual = driver();
            if actual != cached && !self.bad.swap(true, Relaxed) {
                tracing::error!(
                    "RT size cache disabled: {header:?} cached {cached:?}, driver {actual:?}"
                );
            }
            return actual;
        }
        drop(entry);
        self.misses.fetch_add(1, Relaxed);
        let actual = driver();
        if let Ok(mut entry) = slot.try_lock() {
            entry.shapes.clear();
            entry.shapes.extend(geo.iter().map(shape));
            entry.header = Some(header);
            entry.sizes = actual;
        }
        actual
    }

    pub(super) fn report(&self) -> String {
        let mode = if self.bad.load(Relaxed) {
            "disabled after mismatch"
        } else if self.slots.is_empty() {
            "off"
        } else if self.verify {
            "verify"
        } else {
            "on"
        };
        format!(
            "RT size cache {mode}: {} hits, {} misses, {} bypassed",
            self.hits.load(Relaxed),
            self.misses.load(Relaxed),
            self.bypass.load(Relaxed)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        FAST_TRACE, FLOATS_3, Inputs, NUMBERS_16, PACKED, SMALL,
        tests::{rays, triangles},
    };
    use super::*;

    #[test]
    fn lucki_exact_keys_survive_collisions() {
        let c = Cache::new(1, false);
        let g = triangles([NUMBERS_16, FLOATS_3], [300, 200], 1, 2, 12);
        let h = [BOTTOM, FAST_TRACE, 1];
        assert_eq!(c.query(h, &[g], || [1; 3]), [1; 3]);
        let mut relocated = g;
        relocated.0[4] += 16;
        relocated.0[5] += 16;
        assert_eq!(c.query(h, &[relocated], || panic!("miss")), [1; 3]);
        for i in [0, 1, 2, 3, 6] {
            let mut modified = g;
            modified.0[i] ^= if i == 0 { 1 << 32 } else { 1 };
            assert_eq!(c.query(h, &[modified], || [2; 3]), [2; 3]);
            assert_eq!(c.query(h, &[g], || [1; 3]), [1; 3]);
        }
        let a = Geometry([1, 3, 128, 24, 0, 0, 0]);
        let b = Geometry([1, 4, 128, 24, 0, 0, 0]);
        assert_eq!(c.query([BOTTOM, 0, 2], &[a, b], || [3; 3]), [3; 3]);
        assert_eq!(c.query([BOTTOM, 0, 2], &[b, a], || [4; 3]), [4; 3]);
        for h in [[TOP, 0, 1], [TOP, 0, 2], [TOP, FAST_TRACE, 2]] {
            assert_eq!(c.query(h, &[], || h.map(u64::from)), h.map(u64::from));
        }
        let guard = c.slots[0].lock().unwrap();
        assert_eq!(c.query(h, &[g], || [7; 3]), [7; 3]);
        drop(guard);
        c.query([BOTTOM, 0, 33], &[g; 33], || [9; 3]);
        assert_eq!(c.bypass.load(Relaxed), 2);
    }

    #[test]
    fn lucki_mismatch_disables_cache() {
        let c = Cache::new(1, true);
        let h = [TOP, 0, 5];
        for n in 1..=3 {
            assert_eq!(c.query(h, &[], || [n; 3]), [n; 3]);
        }
        assert!(c.bad.load(Relaxed));
        assert_eq!(c.hits.load(Relaxed), 1);
    }

    #[test]
    fn lucki_prebuild_driver() {
        let Some((_gpu, mut r)) = rays() else {
            eprintln!("no D3D12 device");
            return;
        };
        if !r.builds {
            eprintln!("no DXR support");
            return;
        }
        for verify in [true, false] {
            r.prebuild = Cache::new(SLOTS, verify);
            let mut cases = 0;
            let mut check = |kind, count, geo: &[Geometry]| {
                let of = Inputs::new(kind, FAST_TRACE, count, 0);
                let expected = r.driver_sizes(kind, of.wanted(), count, geo);
                assert_eq!(r.sizes(&of, geo), expected);
                assert_eq!(r.sizes(&of, geo), expected);
                cases += 1;
            };
            for n in 1..=64 {
                let g = triangles([NUMBERS_16, FLOATS_3], [3 * n, 3 * n], 16, 32, 12);
                let p = triangles([PACKED, SMALL], [3 * n, 3 * n], 16, 32, 8);
                let a = Geometry([1, u64::from(n), 128, 24, 0, 0, 0]);
                check(TOP, n, &[]);
                check(BOTTOM, 1, &[g]);
                check(BOTTOM, 1, &[a]);
                check(BOTTOM, 2, &[p, g]);
            }
            eprintln!("{cases} driver cases, {}", r.prebuild.report());
            assert!(!r.prebuild.bad.load(Relaxed));
            assert!(r.prebuild.hits.load(Relaxed) >= cases);
        }
    }
}
