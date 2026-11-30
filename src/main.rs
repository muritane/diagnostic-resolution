use diagnostic_resolution::{bit_partition, scenarios};

fn main() {
    let reports = scenarios();
    println!("DIAGNOSTIC RESOLUTION — synthetic examples\n");
    for report in &reports {
        println!("{} | legacy={} | {:?}", report.observation.id, report.legacy_bit(), report.comparison);
        println!("  source: {} | evidence: {:?}", report.observation.source, report.observation.provenance);
        println!("  criterion: {}@{} ({:?}) | {}", report.criterion.id, report.criterion.version,
            report.criterion.purpose, report.criterion.use_context);
        println!("  reading: {:?} | target: {:?} | relation: {:?}", report.observation.reading,
            report.criterion.target, report.criterion.relation);
        println!("  applicability: {:?}", report.criterion.applicability);
        println!("  findings: {:?}", report.findings);
        println!("  unresolved discrepancy loci: {:?}\n", report.unresolved_loci);
    }
    let groups = bit_partition(&reports);
    println!("Binary partition (only these six fixtures):");
    println!("  false: {:?}", groups[0]);
    println!("  true:  {:?}", groups[1]);
}
