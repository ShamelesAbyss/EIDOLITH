//! HEREDITAS v1: deterministic recombination of fictional game trait values.
//!
//! This module does not model real DNA, organisms, or biochemical processes.
//! Trait meanings, schema identity, persistence, and parent order belong to
//! the game. This primitive stores and combines only bounded integer values.
#![forbid(unsafe_code)]

pub const MAX_LOCI: usize = 64;
const Q16_ONE: u32 = 1 << 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProbabilityQ16(u32);

impl ProbabilityQ16 {
    pub const NEVER: Self = Self(0);
    pub const HALF: Self = Self(Q16_ONE / 2);
    pub const ALWAYS: Self = Self(Q16_ONE);

    /// Exactly `raw / 65536`; both impossible and certain are representable.
    pub const fn from_raw(raw: u32) -> Option<Self> {
        if raw <= Q16_ONE { Some(Self(raw)) } else { None }
    }

    fn selects(self, word: u64) -> bool {
        ((word >> 48) as u32) < self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TraitRule {
    pub min: u16,
    pub max: u16,
    /// How often a value is selected from ordered parent A rather than B.
    pub inherit_a: ProbabilityQ16,
    pub mutation: ProbabilityQ16,
    /// Upper bound on the size of an attempted signed integer change.
    pub max_delta: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReproductionKey {
    pub world_seed: u64,
    /// A caller-assigned, stable, unique birth/creation ordinal per world.
    pub birth_ordinal: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecombineError {
    InvalidLocusCount,
    InvertedBounds { locus: usize },
    ParentAOutsideBounds { locus: usize },
    ParentBOutsideBounds { locus: usize },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Offspring<const N: usize> {
    pub values: [u16; N],
    /// Per-locus original parent selection, before any mutation.
    pub inherited_from_a: u64,
    /// A mutation was sampled and its configured delta was not zero.
    pub mutation_attempts: u64,
    /// The resulting value actually changed (boundary clamp can cancel it).
    pub effective_mutations: u64,
}

/// Recombine two explicitly ordered parents with no allocation or mutable RNG.
///
/// The caller must persist stable ordered identities, ordinal, trait rules and
/// replay schema/version alongside the saved world when it needs replay. Locus
/// order is schema, not semantic identity: reordering it changes selected
/// streams. Appending an unrelated valid locus does not change existing streams.
/// Invalid settings reject the entire child instead of truncating or repairing
/// parental data. This only uses integer arithmetic and explicitly wrapped
/// entropy expansion; it is not a security PRNG.
pub fn recombine_v1<const N: usize>(
    parent_a: &[u16; N],
    parent_b: &[u16; N],
    rules: &[TraitRule; N],
    key: ReproductionKey,
) -> Result<Offspring<N>, RecombineError> {
    if N == 0 || N > MAX_LOCI {
        return Err(RecombineError::InvalidLocusCount);
    }
    for i in 0..N {
        let r = rules[i];
        if r.min > r.max {
            return Err(RecombineError::InvertedBounds { locus: i });
        }
        if !(r.min..=r.max).contains(&parent_a[i]) {
            return Err(RecombineError::ParentAOutsideBounds { locus: i });
        }
        if !(r.min..=r.max).contains(&parent_b[i]) {
            return Err(RecombineError::ParentBOutsideBounds { locus: i });
        }
    }

    let key = mix64(key.world_seed ^ 0x0b61_966b_484b_d61d)
        ^ mix64(key.birth_ordinal ^ 0x39f0_47fe_e521_1247);
    let mut out = Offspring {
        values: [0; N],
        inherited_from_a: 0,
        mutation_attempts: 0,
        effective_mutations: 0,
    };
    for i in 0..N {
        let r = rules[i];
        let bit = 1_u64 << i;
        let from_a = r.inherit_a.selects(sample(key, i, 0));
        let inherited = if from_a {
            out.inherited_from_a |= bit;
            parent_a[i]
        } else {
            parent_b[i]
        };
        let mut value = inherited;
        if r.max_delta != 0 && r.mutation.selects(sample(key, i, 1)) {
            out.mutation_attempts |= bit;
            let sign = if sample(key, i, 2) & 1 == 0 { -1 } else { 1 };
            let magnitude = 1 + scale_word(sample(key, i, 3), r.max_delta);
            let changed = i32::from(inherited) + sign * i32::from(magnitude);
            value = changed.clamp(i32::from(r.min), i32::from(r.max)) as u16;
            if inherited != value {
                out.effective_mutations |= bit;
            }
        }
        out.values[i] = value;
    }
    Ok(out)
}

fn sample(key: u64, locus: usize, channel: u64) -> u64 {
    let lane = 1 + 4 * locus as u64 + channel;
    mix64(key.wrapping_add(lane.wrapping_mul(0x9e37_79b9_7f4a_7c15)))
}

/// Bounded, constant-time multiply-high range scaling into [0, bound).
/// Bucket populations differ by at most one word, with no retry/loop.
fn scale_word(word: u64, bound: u16) -> u16 {
    ((u128::from(word) * u128::from(bound)) >> 64) as u16
}

fn mix64(mut word: u64) -> u64 {
    word = (word ^ (word >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    word = (word ^ (word >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    word ^ (word >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: ReproductionKey = ReproductionKey { world_seed: 4507, birth_ordinal: 27 };
    const RULE: TraitRule = TraitRule {
        min: 0,
        max: u16::MAX,
        inherit_a: ProbabilityQ16::HALF,
        mutation: ProbabilityQ16::NEVER,
        max_delta: 0,
    };

    #[test]
    fn exact_threshold_endpoints_and_parent_selection() {
        assert_eq!(ProbabilityQ16::from_raw(65_537), None);
        assert_eq!(ProbabilityQ16::from_raw(65_536), Some(ProbabilityQ16::ALWAYS));
        let rules = [
            TraitRule { inherit_a: ProbabilityQ16::ALWAYS, ..RULE },
            TraitRule { inherit_a: ProbabilityQ16::NEVER, ..RULE },
            TraitRule { inherit_a: ProbabilityQ16::ALWAYS, ..RULE },
        ];
        let out = recombine_v1(&[0, 1, 65535], &[9, 15, 8], &rules, KEY).unwrap();
        assert_eq!(out.values, [0, 15, 65535]);
        assert_eq!(out.inherited_from_a, 0b101);
        assert_eq!(out.mutation_attempts, 0);
        assert_eq!(out.effective_mutations, 0);
    }

    #[test]
    fn attempted_and_effective_mutations_are_distinct() {
        let locked = TraitRule {
            min: 100,
            max: 100,
            mutation: ProbabilityQ16::ALWAYS,
            max_delta: u16::MAX,
            ..RULE
        };
        let other = TraitRule {
            mutation: ProbabilityQ16::ALWAYS,
            max_delta: 1,
            ..RULE
        };
        let disabled = TraitRule { max_delta: 0, ..other };
        let out = recombine_v1(&[100, 90, 99], &[100, 90, 99], &[locked, other, disabled], KEY).unwrap();
        assert_eq!(out.mutation_attempts, 0b011);
        assert_eq!(out.effective_mutations, 0b010);
        assert_eq!(out.values[0], 100);
        assert_eq!(out.values[1].abs_diff(90), 1);
        assert_eq!(out.values[2], 99);
    }

    #[test]
    fn invalid_inputs_reject_entire_child_and_count_is_bounded() {
        assert_eq!(recombine_v1(&[],&[],&[],KEY), Err(RecombineError::InvalidLocusCount));
        assert_eq!(recombine_v1(&[0;65],&[0;65],&[RULE;65],KEY), Err(RecombineError::InvalidLocusCount));
        let bounded = TraitRule { min: 100, max: 200, ..RULE };
        let inverted = TraitRule { min: 200, max: 100, ..RULE };
        assert_eq!(recombine_v1(&[1, 101],&[1,101],&[RULE,inverted],KEY),
                   Err(RecombineError::InvertedBounds { locus:1 }));
        assert_eq!(recombine_v1(&[1, 999],&[1,101],&[RULE,bounded],KEY),
                   Err(RecombineError::ParentAOutsideBounds { locus:1 }));
        assert_eq!(recombine_v1(&[1, 101],&[1,999],&[RULE,bounded],KEY),
                   Err(RecombineError::ParentBOutsideBounds { locus:1 }));
    }

    #[test]
    fn exactly_sixty_four_loci_uses_highest_mask_bit() {
        let all = TraitRule {
            inherit_a: ProbabilityQ16::ALWAYS,
            mutation: ProbabilityQ16::ALWAYS,
            max_delta: 1,
            ..RULE
        };
        let out = recombine_v1(&[100;64],&[101;64],&[all;64],KEY).unwrap();
        assert_eq!(out.inherited_from_a, u64::MAX);
        assert_eq!(out.effective_mutations, u64::MAX);
        assert!(out.values.iter().all(|x| x.abs_diff(100)==1));
    }

    #[test]
    fn independent_streams_ignore_appended_loci_or_an_unrelated_rule_change() {
        let mutable = TraitRule { mutation: ProbabilityQ16::HALF, max_delta: 15, ..RULE };
        let stem = recombine_v1(&[123,234], &[321,432], &[mutable;2],KEY).unwrap();
        let appended = recombine_v1(&[123,234,151], &[321,432,210], &[mutable;3],KEY).unwrap();
        let altered = recombine_v1(&[123,234], &[321,432], &[RULE,mutable],KEY).unwrap();
        assert_eq!(stem.values[..],appended.values[..2]);
        assert_eq!(stem.inherited_from_a,appended.inherited_from_a & 3);
        assert_eq!(stem.mutation_attempts,appended.mutation_attempts & 3);
        assert_eq!(stem.effective_mutations,appended.effective_mutations & 3);
        assert_eq!(stem.values[1],altered.values[1]);
        assert_eq!(stem.mutation_attempts & 2,altered.mutation_attempts & 2);
    }

    #[test]
    fn deterministic_bounded_replay_includes_large_unsigned_ordinals() {
        let rules = [
            TraitRule { min:1,max:200,mutation:ProbabilityQ16::HALF,max_delta:16,..RULE },
            TraitRule { min:0,max:u16::MAX,mutation:ProbabilityQ16::ALWAYS,max_delta:u16::MAX,..RULE },
        ];
        let mut seen_masks = 0_u8;
        for i in 0_u64..512 {
            let key = ReproductionKey { world_seed: i ^ KEY.world_seed,
                birth_ordinal: u64::MAX - i };
            let a = [5, u16::MAX];
            let b = [195, 0];
            let out = recombine_v1(&a,&b,&rules,key).unwrap();
            assert_eq!(out,recombine_v1(&a,&b,&rules,key).unwrap());
            seen_masks |= 1 << out.inherited_from_a;
            for j in 0..2 {
                let bit = 1 << j;
                let original = if out.inherited_from_a & bit != 0 {a[j]} else {b[j]};
                assert!((rules[j].min..=rules[j].max).contains(&out.values[j]));
                assert!(out.values[j].abs_diff(original) <= rules[j].max_delta);
                assert_eq!(out.effective_mutations & bit != 0, out.values[j] != original);
            }
        }
        assert_eq!(seen_masks, 0b1111);
    }
}
