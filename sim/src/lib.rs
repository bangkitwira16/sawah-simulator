//! One canal serving a row of paddies. Water is in integer units.
pub const PADDIES: usize = 24;
pub const CAP: u32 = 30; // most a paddy can store
pub const USE: u32 = 4; // daily demand
pub const GATE: u32 = 12; // most one gate delivers per day

#[derive(Clone, Copy)]
pub enum Planner { Rotation, DeficitFirst }

pub struct Day { pub inflow: u32, pub delivered: u32, pub seepage: u32, pub unused: u32, pub store: Vec<u32>, pub short: usize }

fn next(seed: &mut u64) -> u32 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 33) as u32
}

pub fn run(planner: Planner, mut seed: u64, days: usize) -> Vec<Day> {
    let mut store = vec![CAP / 2; PADDIES];
    (0..days).map(|d| {
        let inflow = 70 + next(&mut seed) % 50;
        let mut order: Vec<usize> = (0..PADDIES).collect();
        match planner {
            Planner::Rotation => order.rotate_left((d * 8) % PADDIES),
            Planner::DeficitFirst => order.sort_by_key(|&i| store[i]),
        }
        let (mut left, mut delivered, mut seepage) = (inflow, 0, 0);
        for i in order {
            // Farther paddies lose more: 1 unit per 8 positions.
            let loss = (i / 8) as u32;
            if left <= loss { continue; }
            let give = (CAP - store[i]).min(GATE).min(left - loss);
            if give == 0 { continue; }
            store[i] += give;
            left -= give + loss;
            delivered += give;
            seepage += loss;
        }
        let mut short = 0;
        for s in store.iter_mut() {
            if *s < USE { short += 1; }
            *s = s.saturating_sub(USE);
        }
        Day { inflow, delivered, seepage, unused: left, store: store.clone(), short }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn water_balances_and_stores_fit() {
        for seed in 0..200 {
            for p in [Planner::Rotation, Planner::DeficitFirst] {
                for d in run(p, seed, 90) {
                    assert_eq!(d.inflow, d.delivered + d.seepage + d.unused);
                    assert!(d.store.iter().all(|&s| s <= CAP));
                }
            }
        }
    }
    #[test]
    fn replay_is_identical() {
        let f = || run(Planner::DeficitFirst, 7, 90).iter().map(|d| d.store.clone()).collect::<Vec<_>>();
        assert_eq!(f(), f());
    }
}
