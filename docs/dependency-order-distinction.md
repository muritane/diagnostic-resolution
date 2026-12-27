# Dependency–Order Distinction

An extension of [Diagnostic Resolution](../README.md) and [Counterfactual Support Removal](https://github.com/muritane/counterfactual_support_removal).

## Formal result

Let D(a,b; c,h) mean that a depends on b for a specified operation, context c and horizon h. Establish dependency by intervention or supported causal evidence, accounting for substitutes. This is not a value judgment.

For a fixed context and horizon, suppose every dependency edge must imply a strict order a ≺ b. A directed cycle a₀ → … → a₀ then implies a₀ ≺ a₀ by transitivity, contradicting irreflexivity. Conversely, for a finite acyclic graph, its nonempty-path reachability relation is a strict partial order and a topological ordering exists. Neither construction establishes intrinsic worth or legitimate authority. Collapsing strongly connected components yields a DAG but loses distinctions inside components.

## Typed relations

Keep resource transfer, dependency, access control, metric comparison, institutional authority and normative evaluation distinct. An interface controller may deny access without possessing authority outside that interface. A numerical comparison requires a metric, units, context and direction; a global ranking additionally requires an aggregation rule and justified scope. Incomparability is not equality.

Oxygen is a useful consistency probe: if dependency implies inferiority, breathing would imply human inferiority to oxygen. This is not itself a contradiction; reciprocal dependency or another cycle supplies the formal counterexample.

## Evaluation-layer ablation

Separate the operational graph from labels and policies. Remove only descriptive status labels while holding the graph and policies fixed. Then compare reachable operations, resource transfers and costs. If a label is consumed by a policy, removing it is a different intervention and may change reachability. Preserve this distinction rather than assuming all status signals are inert.

## Resource-backed processing

Requests, rejection, retries, simulations, recognition and forgiveness may be modeled as state transitions with resource costs: time, attention, metabolic energy, memory and communication. These quantities need not share units or be interchangeable currencies. Subjective reports and attachment-related variables can be added as observations or state variables when they improve explanatory or predictive resolution; neither their exclusion nor their inclusion establishes a metaphysical conclusion.

A fictional begging/revenge loop can be represented as request → denial → repeated processing → status change → reversed access control. Compare it with a protocol that terminates, retries with a budget, or selects another provider. Whether a loop is defective depends on its objective, termination conditions and costs. The narrative may intentionally optimize recognition or audience satisfaction rather than resource access. This is an illustrative model, not an empirical claim about human behavior.

## Experiment

Run `cargo run --example dependency_order` and `cargo test --example dependency_order`. The finite synthetic graph checks whether all dependency edges can be embedded in a strict order. It does not infer a hierarchy of worth, measure human cognition, or implement an access-control simulator.
