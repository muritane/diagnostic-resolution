use diagnostic_resolution::criterion_generation::{
    assess, example_policies, verdict_entropy, CAPACITIES_GB,
};

fn main() {
    println!("Synthetic criterion generation; capacities in GB: {CAPACITIES_GB:?}");
    for generation in example_policies() {
        let mut verdicts = Vec::new();
        println!("\n{}@{}: {:?}", generation.id, generation.version, generation.policy);
        println!("  source: {} | justification: {:?}", generation.source, generation.justification);
        for capacity in CAPACITIES_GB {
            let report = assess(capacity, generation).expect("valid synthetic fixture");
            verdicts.push(report.verdict());
            println!(
                "  capacity={} target={} comparison={:?}",
                report.capacity_gb, report.target_gb, report.comparison
            );
        }
        println!("  verdicts={verdicts:?}; entropy={:.3} bits",
            verdict_entropy(&verdicts).expect("nonempty fixture"));
    }
}
