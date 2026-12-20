//! Reproducible finite-world census of natural population candidates, not live
//! simulation, rendered biodiversity, or mobile performance evidence.
use std::collections::{BTreeMap, BTreeSet};

use eidolith::genesis::Size;
use eidolith::worldforge::population::{query_with_profile, Movement, Region, REGION_SIDE};
use eidolith::worldforge::{Profile, WorldKey};

type TraitKey = (u8, u8, u8, u8, u8);
type Anchor = (i32, i32);

#[derive(Default, Debug, Eq, PartialEq)]
struct Survey {
    regions: usize,
    empty_regions: usize,
    fauna: BTreeMap<&'static str, usize>,
    habitat: BTreeMap<u8, usize>,
    traits: BTreeSet<(&'static str, TraitKey)>,
    placements: BTreeSet<Anchor>,
    modes: [usize; 3],
    landmarks: usize,
}
impl Survey {
    fn count(&self) -> usize {
        self.modes.iter().sum()
    }

    // Integer basis points; no floating-point/libm variation in reports.
    fn dominant_species_bp(&self) -> usize {
        ratio_bp(self.fauna.values().copied().max().unwrap_or(0), self.count())
    }
}
fn ratio_bp(numerator: usize, denominator: usize) -> usize {
    if denominator == 0 { 0 } else { ((numerator as u128 * 10_000) / denominator as u128) as usize }
}

fn collect(seed: i64, profile: Profile, reverse: bool) -> Survey {
    let key = WorldKey::choose([1; 16], Size::Tiny, Some(seed), || unreachable!());
    let (width, height) = key.size.dimensions();
    assert_eq!(width % (2 * REGION_SIDE), 0);
    assert_eq!(height % REGION_SIDE, 0);
    let regions: Vec<_> = (0..height / REGION_SIDE)
        .flat_map(|y| (-width / (2 * REGION_SIDE)..width / (2 * REGION_SIDE))
            .map(move |x| Region { x, y }))
        .collect();
    let visit = |result: &mut Survey, r: Region| {
        let record = query_with_profile(key, profile, r).expect("survey region lies in world");
        result.regions += 1;
        result.empty_regions += usize::from(record.fauna.iter().all(Option::is_none));
        result.landmarks += usize::from(record.landmark.is_some());
        for candidate in record.fauna.into_iter().flatten() {
            *result.fauna.entry(candidate.species_name).or_default() += 1;
            *result.habitat.entry(candidate.habitat as u8).or_default() += 1;
            let t = candidate.lineage;
            let trait_key = (t.body_variant, t.pattern, t.size_percent, t.preferred_group, t.alert_radius);
            result.traits.insert((candidate.species_name, trait_key));
            assert!(result.placements.insert((candidate.x, candidate.y)));
            result.modes[match candidate.movement {
                Movement::Grounded => 0,
                Movement::Swimming => 1,
                Movement::Flying => 2,
            }] += 1;
        }
    };
    let mut result = Survey::default();
    if reverse {
        regions.into_iter().rev().for_each(|r| visit(&mut result, r));
    } else {
        regions.into_iter().for_each(|r| visit(&mut result, r));
    }
    result
}

fn jaccard_bp<T: Ord>(a: &BTreeSet<T>, b: &BTreeSet<T>) -> usize {
    ratio_bp(a.intersection(b).count(), a.union(b).count())
}
fn print_comparison(name: &str, a: &Survey, b: &Survey) {
    let species_a = a.fauna.keys().collect();
    let species_b = b.fauna.keys().collect();
    println!("{name},species_jaccard_bp={},lineage_jaccard_bp={},anchor_jaccard_bp={}",
        jaccard_bp(&species_a, &species_b),
        jaccard_bp(&a.traits, &b.traits),
        jaccard_bp(&a.placements, &b.placements));
}

fn main() {
    let mut seeds = Vec::new();
    for arg in std::env::args().skip(1).take(17) {
        seeds.push(arg.parse::<i64>().expect("arguments must be signed 64-bit seeds"));
    }
    assert!(seeds.len() <= 16, "survey supports up to 16 seeds");
    if seeds.is_empty() {
        seeds = vec![-17, 82, 83, 123_456];
    }
    println!("profile,seed,regions,empty_regions,fauna,species,habitats,lineages,grounded,swimming,flying,landmarks,dominant_species_bp");
    for profile in [Profile::Classic, Profile::Continental] {
        let mut preceding: Option<(i64, Survey)> = None;
        for &seed in &seeds {
            let s = collect(seed, profile, false);
            let [grounded, swimming, flying] = s.modes;
            println!("{profile:?},{seed},{},{},{},{},{},{},{grounded},{swimming},{flying},{},{}",
                s.regions, s.empty_regions, s.count(), s.fauna.len(), s.habitat.len(),
                s.traits.len(), s.landmarks, s.dominant_species_bp());
            if let Some((a, earlier)) = preceding {
                print_comparison(&format!("compare,{profile:?},{a},{seed}"), &earlier, &s);
            }
            preceding = Some((seed, s));
        }
    }
    for &seed in &seeds {
        print_comparison(&format!("compare-profiles,{seed}"),
            &collect(seed, Profile::Classic, false), &collect(seed, Profile::Continental, false));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enumeration_order_has_no_effect_in_either_profile() {
        for profile in [Profile::Classic, Profile::Continental] {
            assert_eq!(collect(-17, profile, false), collect(-17, profile, true));
        }
    }

    #[test]
    fn seed_changes_actual_anchors_without_assuming_unique_species_pools() {
        for profile in [Profile::Classic, Profile::Continental] {
            let a = collect(82, profile, false);
            let b = collect(83, profile, false);
            assert_eq!((a.regions, b.regions), (128, 128));
            for s in [&a, &b] {
                assert_eq!(s.placements.len(), s.count());
                assert_eq!(s.fauna.values().sum::<usize>(), s.count());
                assert_eq!(s.habitat.values().sum::<usize>(), s.count());
                assert!(s.modes.iter().all(|&n| n > 0));
            }
            assert_ne!(a.placements, b.placements);
            assert_ne!(a.traits, b.traits);
        }
    }

    #[test]
    fn jaccard_and_concentration_use_explicit_denominators() {
        assert_eq!(jaccard_bp(&BTreeSet::from([1, 2]), &BTreeSet::from([1, 3])), 3333);
        assert_eq!(jaccard_bp::<u8>(&BTreeSet::new(), &BTreeSet::new()), 0);
        let s = Survey { fauna: BTreeMap::from([("one", 3), ("two", 1)]), modes: [1, 1, 2], ..Survey::default() };
        assert_eq!(s.dominant_species_bp(), 7500);
    }
}
