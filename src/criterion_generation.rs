//! Synthetic storage-capacity experiment: the criterion generator is part of
//! the evaluator. Neither its source label nor a successful comparison proves
//! that the requirement is justified in the physical world.

use crate::{Comparison, Evidence};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetPolicy {
    Fixed { target_gb: u32 },
    ObservationOffset { offset_gb: i32 },
    AboveDeclaredBound { bound_gb: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CriterionGeneration {
    pub id: &'static str,
    pub version: u32,
    pub source: &'static str,
    pub use_context: &'static str,
    /// An asserted witness about the requirement, not an authenticated proof.
    pub justification: Evidence,
    pub policy: TargetPolicy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationError {
    NegativeTarget,
    ObservationExceedsDeclaredBound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageReport {
    pub capacity_gb: u32,
    pub generation: CriterionGeneration,
    pub target_gb: i64,
    /// Arithmetic conformity only; does not establish criterion applicability.
    pub comparison: Comparison,
}

impl StorageReport {
    pub fn verdict(&self) -> bool {
        matches!(self.comparison, Comparison::Conforms { .. })
    }
}

/// Compare a supplied capacity to the generated target. Widen before arithmetic
/// so even a requirement above u32::MAX is representable. A violated bound is
/// an invalid model assumption, not a failed capacity test.
pub fn assess(
    capacity_gb: u32,
    generation: CriterionGeneration,
) -> Result<StorageReport, GenerationError> {
    let capacity = i64::from(capacity_gb);
    let target_gb = match generation.policy {
        TargetPolicy::Fixed { target_gb } => i64::from(target_gb),
        TargetPolicy::ObservationOffset { offset_gb } => capacity + i64::from(offset_gb),
        TargetPolicy::AboveDeclaredBound { bound_gb } => {
            if capacity_gb > bound_gb {
                return Err(GenerationError::ObservationExceedsDeclaredBound);
            }
            i64::from(bound_gb) + 1
        }
    };
    if target_gb < 0 {
        return Err(GenerationError::NegativeTarget);
    }
    let residual = capacity - target_gb;
    let comparison = if residual >= 0 {
        Comparison::Conforms { residual }
    } else {
        Comparison::Deviates { residual }
    };
    Ok(StorageReport {
        capacity_gb,
        generation,
        target_gb,
        comparison,
    })
}

/// Empirical binary entropy in bits, treating each supplied row as equally
/// weighted. Empty input has no empirical distribution. For deterministic
/// verdicts with a fixed policy and input as the only varying factor, this is
/// also the mutual information between the input and verdict in that sample.
/// It is not a measure of validity, usefulness or information in the full report.
pub fn verdict_entropy(verdicts: &[bool]) -> Option<f64> {
    if verdicts.is_empty() {
        return None;
    }
    let p = verdicts.iter().filter(|&&v| v).count() as f64 / verdicts.len() as f64;
    if p == 0.0 || p == 1.0 {
        Some(0.0)
    } else {
        Some(-p * p.log2() - (1.0 - p) * (1.0 - p).log2())
    }
}

pub const CAPACITIES_GB: [u32; 5] = [64, 128, 256, 512, 1024];

pub fn example_policies() -> [CriterionGeneration; 4] {
    [
        CriterionGeneration {
            id: "fixed-128",
            version: 1,
            source: "synthetic workload specification",
            use_context: "illustrative 128 GB workload",
            justification: Evidence::Supported("assumed fixture requirement"),
            policy: TargetPolicy::Fixed { target_gb: 128 },
        },
        CriterionGeneration {
            id: "observation-plus-one",
            version: 1,
            source: "synthetic observation-dependent rule",
            use_context: "demonstrate guaranteed failure",
            justification: Evidence::Missing,
            policy: TargetPolicy::ObservationOffset { offset_gb: 1 },
        },
        CriterionGeneration {
            id: "observation-minus-one",
            version: 1,
            source: "synthetic observation-dependent rule",
            use_context: "demonstrate guaranteed success for positive capacities",
            justification: Evidence::Missing,
            policy: TargetPolicy::ObservationOffset { offset_gb: -1 },
        },
        CriterionGeneration {
            id: "bound-plus-one",
            version: 1,
            source: "synthetic declared capability bound",
            use_context: "demonstrate failure across a bounded domain",
            justification: Evidence::Missing,
            policy: TargetPolicy::AboveDeclaredBound { bound_gb: 1024 },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_requirement_discriminates_fixture_capacities() {
        let policy = example_policies()[0];
        let verdicts: Vec<_> = CAPACITIES_GB
            .iter()
            .map(|&x| assess(x, policy).unwrap().verdict())
            .collect();
        assert_eq!(verdicts, vec![false, true, true, true, true]);
        assert!((verdict_entropy(&verdicts).unwrap() - 0.721_928_094_887_362_3).abs() < 1e-12);
    }

    #[test]
    fn observation_dependent_rules_match_hard_coded_verdicts() {
        let policies = example_policies();
        for (index, expected) in [(1, false), (2, true)] {
            let verdicts: Vec<_> = CAPACITIES_GB
                .iter()
                .map(|&x| assess(x, policies[index]).unwrap().verdict())
                .collect();
            assert_eq!(verdicts, vec![expected; CAPACITIES_GB.len()]);
            assert_eq!(verdict_entropy(&verdicts), Some(0.0));
        }
    }

    #[test]
    fn bound_plus_one_fails_within_domain_but_rejects_bound_violation() {
        let policy = example_policies()[3];
        for x in 0..=1024 {
            assert!(!assess(x, policy).unwrap().verdict());
        }
        assert_eq!(
            assess(1025, policy),
            Err(GenerationError::ObservationExceedsDeclaredBound)
        );
    }

    #[test]
    fn requirement_arithmetic_is_widened_and_negative_targets_are_rejected() {
        let policies = example_policies();
        let r = assess(u32::MAX, policies[1]).unwrap();
        assert_eq!(r.target_gb, i64::from(u32::MAX) + 1);
        assert_eq!(r.comparison, Comparison::Deviates { residual: -1 });
        assert_eq!(assess(0, policies[2]), Err(GenerationError::NegativeTarget));
    }

    #[test]
    fn report_retains_generator_and_observation_even_when_verdict_collapses() {
        let policy = example_policies()[1];
        let a = assess(64, policy).unwrap();
        let b = assess(1024, policy).unwrap();
        assert_eq!(a.comparison, b.comparison);
        assert_eq!(a.generation, policy);
        assert_eq!(a.generation.justification, Evidence::Missing);
        assert_ne!(a.capacity_gb, b.capacity_gb);
        assert_ne!(a.target_gb, b.target_gb);
    }

    #[test]
    fn constant_verdict_can_also_arise_under_a_fixed_requirement() {
        let policy = example_policies()[0];
        let verdicts: Vec<_> = [128, 256, 512]
            .iter()
            .map(|&x| assess(x, policy).unwrap().verdict())
            .collect();
        assert_eq!(verdict_entropy(&verdicts), Some(0.0));
        assert_eq!(verdict_entropy(&[]), None);
        assert_eq!(verdict_entropy(&[false, true]), Some(1.0));
    }
}
