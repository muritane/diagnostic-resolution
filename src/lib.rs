//! A deliberately small diagnostic architecture, not a theory of human behavior.
//! All evidence in the demo is synthetic. Types preserve distinctions; they do
//! not prove that the distinctions correspond to the world.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain { Door, Circuit, Human }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric { ClearanceMm, NandOutput, UtilityPoints }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading { Millimeters(i32), Bit(bool), Points(i32) }

impl Reading {
    fn metric(self) -> Metric {
        match self {
            Self::Millimeters(_) => Metric::ClearanceMm,
            Self::Bit(_) => Metric::NandOutput,
            Self::Points(_) => Metric::UtilityPoints,
        }
    }
    fn number(self) -> i64 {
        match self {
            Self::Millimeters(x) | Self::Points(x) => i64::from(x),
            Self::Bit(x) => if x { 1 } else { 0 },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evidence { Missing, Disputed, Supported(&'static str) }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relation { AtLeast, Equal }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose { Prediction, Specification }

#[derive(Debug, Clone)]
pub struct Observation {
    pub id: &'static str,
    pub source: &'static str,
    pub domain: Domain,
    pub reading: Option<Reading>,
    pub provenance: Evidence,
}

#[derive(Debug, Clone)]
pub struct Criterion {
    pub id: &'static str,
    pub version: u32,
    pub domain: Domain,
    pub target: Reading,
    pub relation: Relation,
    pub purpose: Purpose,
    pub use_context: &'static str,
    pub applicability: Evidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finding {
    DomainMismatch,
    ReadingMissing,
    MetricMismatch,
    ProvenanceMissing,
    ProvenanceDisputed,
    ApplicabilityMissing,
    ApplicabilityDisputed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    NotEstablished,
    Conforms { residual: i64 },
    Deviates { residual: i64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hypothesis { Observation, Interface, Model, Implementation, Context }

#[derive(Debug, Clone)]
pub struct Report {
    pub observation: Observation,
    pub criterion: Criterion,
    pub findings: Vec<Finding>,
    pub comparison: Comparison,
    // Candidate loci, not inferred or ranked causes.
    pub unresolved_loci: Vec<Hypothesis>,
}

impl Report {
    /// A consciously lossy projection: true only for established conformity.
    /// False conflates nonconformity with lack of grounds for comparison.
    pub fn legacy_bit(&self) -> bool {
        matches!(self.comparison, Comparison::Conforms { .. })
    }
}

/// The exercise's declared checks, not an exhaustive set of epistemic checks.
/// Collect independent problems instead of returning the first error.
pub fn evaluate(observation: Observation, criterion: Criterion) -> Report {
    let mut findings = Vec::new();
    if observation.domain != criterion.domain { findings.push(Finding::DomainMismatch); }
    match observation.reading {
        None => findings.push(Finding::ReadingMissing),
        Some(x) if x.metric() != criterion.target.metric() => findings.push(Finding::MetricMismatch),
        _ => {},
    }
    match observation.provenance {
        Evidence::Missing => findings.push(Finding::ProvenanceMissing),
        Evidence::Disputed => findings.push(Finding::ProvenanceDisputed),
        Evidence::Supported(_) => {},
    }
    match criterion.applicability {
        Evidence::Missing => findings.push(Finding::ApplicabilityMissing),
        Evidence::Disputed => findings.push(Finding::ApplicabilityDisputed),
        Evidence::Supported(_) => {},
    }
    let comparison = if findings.is_empty() {
        // Missing readings are recorded above; no unchecked unwrap is needed.
        match observation.reading {
            Some(reading) => {
                let residual = reading.number() - criterion.target.number();
                let conforms = match criterion.relation {
                    Relation::AtLeast => residual >= 0,
                    Relation::Equal => residual == 0,
                };
                if conforms { Comparison::Conforms { residual } }
                else { Comparison::Deviates { residual } }
            }
            None => Comparison::NotEstablished,
        }
    } else { Comparison::NotEstablished };
    let unresolved_loci = if matches!(comparison, Comparison::Deviates { .. }) {
        vec![Hypothesis::Observation, Hypothesis::Interface, Hypothesis::Model,
             Hypothesis::Implementation, Hypothesis::Context]
    } else { Vec::new() };
    Report { observation, criterion, findings, comparison, unresolved_loci }
}

/// Count collisions for a finite set of supplied reports, not the world.
pub fn bit_partition(reports: &[Report]) -> [Vec<&str>; 2] {
    let mut groups = [Vec::new(), Vec::new()];
    for r in reports { groups[if r.legacy_bit() { 1 } else { 0 }].push(r.observation.id); }
    groups
}

pub fn scenarios() -> Vec<Report> {
    let door = Criterion { id: "passage", version: 1, domain: Domain::Door,
        target: Reading::Millimeters(900), relation: Relation::AtLeast,
        purpose: Purpose::Specification, use_context: "900 mm passage specification",
        applicability: Evidence::Supported("declared test fixture") };
    let obs = Observation { id: "door-ok", source: "synthetic caliper", domain: Domain::Door,
        reading: Some(Reading::Millimeters(950)), provenance: Evidence::Supported("fixture") };
    let narrow = Observation { id: "door-narrow", reading: Some(Reading::Millimeters(800)), ..obs.clone() };
    let absent = Observation { id: "door-unobserved", reading: None, provenance: Evidence::Missing, ..obs.clone() };
    let cross = Observation { id: "nand-as-door", source: "synthetic logic probe", domain: Domain::Circuit,
        reading: Some(Reading::Bit(true)), ..obs.clone() };
    let human = Observation { id: "human-utility", source: "synthetic API", domain: Domain::Human,
        reading: Some(Reading::Points(3)), provenance: Evidence::Disputed };
    let utility = Criterion { id: "utility-assumption", version: 1, domain: Domain::Human,
        target: Reading::Points(10), relation: Relation::AtLeast, purpose: Purpose::Prediction,
        use_context: "hypothesized utility maximization", applicability: Evidence::Missing };
    let nand = Criterion { id: "nand-11", version: 1, domain: Domain::Circuit,
        target: Reading::Bit(false), relation: Relation::Equal, purpose: Purpose::Specification,
        use_context: "physical circuit with supplied inputs 1,1", applicability: Evidence::Supported("fixture") };
    let circuit = Observation { id: "nand-deviation", source: "synthetic logic probe", domain: Domain::Circuit,
        reading: Some(Reading::Bit(true)), provenance: Evidence::Supported("fixture") };
    vec![evaluate(obs, door.clone()), evaluate(narrow, door.clone()),
         evaluate(absent, door.clone()), evaluate(cross, door),
         evaluate(human, utility), evaluate(circuit, nand)]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn binary_output_collapses_distinct_reports() {
        let reports = scenarios();
        let groups = bit_partition(&reports);
        assert_eq!(groups[0].len(), 5);
        assert_eq!(groups[1], vec!["door-ok"]);
        assert_ne!(reports[1].comparison, reports[2].comparison);
    }
    #[test]
    fn preserves_multiple_independent_findings() {
        let r = &scenarios()[3];
        assert_eq!(r.findings, vec![Finding::DomainMismatch, Finding::MetricMismatch]);
        assert_eq!(r.comparison, Comparison::NotEstablished);
    }
    #[test]
    fn an_api_message_does_not_establish_applicability() {
        let r = &scenarios()[4];
        assert!(r.findings.contains(&Finding::ApplicabilityMissing));
        assert!(r.findings.contains(&Finding::ProvenanceDisputed));
        assert_eq!(r.comparison, Comparison::NotEstablished);
    }
    #[test]
    fn residual_does_not_localize_cause() {
        let r = &scenarios()[5];
        assert_eq!(r.comparison, Comparison::Deviates { residual: 1 });
        assert_eq!(r.unresolved_loci.len(), 5);
    }
    #[test]
    fn changing_criterion_changes_evaluation_not_observation() {
        let reports = scenarios();
        let mut criterion = reports[1].criterion.clone();
        criterion.version += 1;
        criterion.target = Reading::Millimeters(750);
        let r = evaluate(reports[1].observation.clone(), criterion);
        assert_eq!(r.comparison, Comparison::Conforms { residual: 50 });
        assert_eq!(r.observation.reading, reports[1].observation.reading);
    }
    #[test]
    fn subtraction_does_not_overflow_i32() {
        let reports = scenarios();
        let mut obs = reports[0].observation.clone();
        let mut c = reports[0].criterion.clone();
        obs.reading = Some(Reading::Millimeters(i32::MAX));
        c.target = Reading::Millimeters(i32::MIN);
        assert_eq!(evaluate(obs, c).comparison, Comparison::Conforms { residual: 4_294_967_295 });
    }
}

pub mod criterion_generation;
