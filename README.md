# Diagnostic Resolution Under Constraint

## Attributability, observability, and the cost of collapsing distinctions

**Status:** architectural field note and Rust learning experiment. Neither a theory of human behavior nor a universal evaluative standard. The experiment is synthetic; it does not establish empirical claims about people.

[![Rust CI](https://github.com/muritane/diagnostic-resolution/actions/workflows/ci.yml/badge.svg)](https://github.com/muritane/diagnostic-resolution/actions/workflows/ci.yml)

## 0. Orientation

A system can produce a verdict without possessing the distinctions needed to diagnose the event that triggered it. When a verdict is attributed to the observed entity rather than to the observation–model–criterion relation, the diagnostic limitation becomes difficult to see.

> A discrepancy is a relation between representations. It is not, by itself, a localized failure or an intrinsic deficiency of the referent.

This note extends the model–reality correspondence and distinction-preservation work in [organizational-persistence](https://github.com/muritane/organizational-persistence). It asks what happens when the output of a bounded observer is itself a compressed representation, and what remains recoverable from that output.

## 1. The observer is implemented within the substrate

An observer, sensor, model, criterion, and evaluation are themselves implemented processes. A model can participate in causal transformations through an implemented interface, but defining a desired outcome neither creates the capacities required for it nor grants the definition ontological authority.

An impossible cloud-building specification can still cause expenditure, discussion, or experimental work. That effect depends on existing people, institutions, and material mechanisms, not on the specified building being physically feasible. Distinguish representational correspondence, feasibility of an intended operation, and causal effects of the representation itself.

This is not a rejection of standards or goals. A standard can coordinate actions, and a person's goal may be empirically relevant. The question is whether the specific attribution, comparison, and subsequent intervention have a supported interface to the domain. A normative requirement does not establish the empirical assumptions needed for its implementation.

## 2. Attributability comes before evaluation

A category is not a universal obligation imposed on everything classified under it. A physical NAND circuit has a width, but human passage clearance is not automatically relevant to evaluating its logical behavior. A dog can be encoded as bits; that does not make a Boolean operation between dogs a physically implemented capability of the animals.

Likewise, a `Human` object with a `utility` field establishes a representational convention, not a measured property of a human or a causal optimization process. A valid API message could come from a person, a script, a simulator, or another service. An atmospheric cloud does not instantiate a `Cloud` struct: sensor interactions, processing, and classification produce a record.

Separately examine:

| Layer | Question |
|---|---|
| Observation | What signals are accessible, at what resolution? |
| Provenance | What supports the claimed origin and quality? |
| Domain attribution | What establishes the relationship between the representation and its referent? |
| Predicate applicability | What establishes the relevance of this property and comparison to this use-context? |
| Criterion | What is predicted, specified or desired, by which model version? |
| Comparison | What relation holds among the available values? |
| Diagnosis | Which candidate failure loci can be distinguished with the available evidence? |
| Attribution | What evidence licenses attaching a diagnosis to an entity or process? |

Internal type correctness is not empirical grounding. Applicability may be missing, disputed, or supported within a particular scope. Even support is revisable. No domain name grants permission to skip these distinctions.

## 3. Evaluation as a lossy channel

For a fixed observer and criterion, consider this schematic pipeline:

```text
local phenomenon / interaction
       | sensor or interface (partial projection)
       v
observation + provenance
       | domain interpretation + applicability evidence
       v
represented reading + versioned criterion + context
       | comparison
       v
structured report + unresolved hypotheses
       | optional compression
       v
             bool
```

Let `X` be a finite set of candidate situations, `P` the observation projection, `E` the evaluation, and `B` the binary encoding. The observed status is `y = B(E(P(x)))`. These maps may discard different distinctions. A binary result partitions the candidates into at most two equivalence classes. If two situations share a result, that result alone cannot distinguish them. For `n` distinguishable alternatives, a fixed-length unique binary identifier requires at least `ceil(log2(n))` bits. A binary result has entropy at most one bit (and potentially less); this does not bound the information retained in other channels or a sequence of tests.

The operational question is not whether compression is bad. Compression is necessary in bounded systems. It is whether the distinctions required by a particular downstream operation remain recoverable. A pass/fail bit may be sufficient for a narrow gate; it is generally insufficient as a diagnosis of a discrepancy with many potential causes. More output bits alone do not create missing sensor information, or make indistinguishable causes identifiable.

The observer may also lose distinctions before the evaluator runs. No change of error type can recreate them. Additional measurements, interventions, alternative models, or revised projections may be needed. In a dynamical-system sense, observability is about reconstructing state from outputs under specified dynamics; this experiment uses the broader engineering sense of diagnostic visibility and does not calculate a formal observability rank.

## 4. A generic exception is not a diagnosis

```rust
// A deliberately impoverished interface:
fn legacy_status(comparison: Comparison) -> bool {
    matches!(comparison, Comparison::Conforms { .. })
}
```

The result `false` combines two fundamentally different states: a comparison could be established and showed a deviation, or the preconditions for comparison could not be established. It further combines several distinct instances of each state.

A diagnostic report should distinguish those cases, retain provenance and the criterion, and expose alternative loci when they remain unresolved. It should not manufacture certainty. Classifying a discrepancy does not locate its cause. Attaching the label `USER ERROR` to every exception merely changes the attribution, not the available knowledge.

The same caution applies to labels such as irrational, wrong, deficient, or suboptimal. Some uses of these words have clear, operationally useful criteria (for example a demonstrable contradiction in an argument). Others mix an unverified model of a process with a normative judgement. This experiment targets the latter diagnostic pattern; it does not establish how frequent it is or deny that humans deliberate or make mistakes.

## 5. Run the Rust experiment

Requires stable Rust and Cargo (edition 2021). No external crates, network calls, or inputs are required.

```sh
cargo run
cargo test
```

The library evaluates six hand-authored fixtures. The binary prints full reports and then the partition under a legacy bit. Expected comparisons (not captured execution output):

| Fixture | Legacy bit | Retained distinction |
|---|---:|---|
| door-ok | true | conforms; +50 mm |
| door-narrow | false | deviates; -100 mm, relative to passage specification |
| door-unobserved | false | missing reading and provenance |
| nand-as-door | false | domain and metric mismatch |
| human-utility | false | disputed provenance and missing applicability |
| nand-deviation | false | deviates; +1 in bit encoding, cause unresolved |

The false bucket contains five cases; the true bucket contains one. This is a deliberately constructed collision, not a frequency estimate. The residual is a signed numeric difference in the declared reading representation, not a magnitude of intrinsic deficiency. The candidate loci are illustrative, unranked and not exhaustive. Even a conforming reading does not establish causal correctness.

The gate example concerns a physical implementation under an asserted test fixture, not the abstract definition of NAND. The door example is a specification check, not a claim that the door has a duty to be wider. The human example is deliberately ungrounded: its invented utility score is not a measurement of a real person.

## 6. Rust learning path

- **Enums and pattern matching:** `Reading`, `Evidence`, `Finding`, `Comparison` preserve alternatives and payloads instead of encoding missing evidence as zero.
- **Structs and ownership:** `Report` owns the observation and criterion so a comparison remains inspectable; `clone()` in fixtures is explicit.
- **Option versus a negative result:** `Option<Reading>` distinguishes no reading from a zero-valued reading.
- **Collections and borrowing:** `Vec<Finding>` accumulates independent findings; `bit_partition` returns borrowed identifiers from a slice.
- **Tests:** binary collisions, multiple findings, disputed evidence, unresolved causal attribution, criterion revision and safe arithmetic are exercised by six unit tests.

Next experiments:

1. Replace the closed `Domain`/`Reading` enums with typed capabilities (`Criterion<M>`, `Observation<M>`) using newtypes or traits. Try a `compile_fail` doctest for comparing millimeters to bits. Keep runtime provenance checks: a type system cannot establish real-world applicability merely by compiling.
2. Replace `Evidence::Supported(&'static str)` with a scoped witness tied to the source, predicate, use-context, timestamp and criterion version. Model missing, conflicting, stale and revised evidence. The current evidence flags are trusted synthetic assertions, not a verification subsystem.
3. Implement an observation projection from a small simulated world with hidden variables. Generate alternative hidden states yielding identical observations, then add a second sensor and measure which equivalence classes split.
4. Add a bounded diagnostic budget and compare different output encodings against a declared downstream use-context. Avoid replacing a single absolute verdict with an absolute score for diagnostic quality.
5. Retain criterion versions and raw observation references, and model the effect of a report on a later state. Compare an intervention based on the boolean with one based on the retained candidate distinctions.

## 7. Relationship to the existing repositories

This experiment is intentionally a small downstream companion, not a replacement for the existing architecture.

- [Model–reality correspondence persistence](https://github.com/muritane/organizational-persistence/blob/main/model_reality_correspondence_persistence.md): the observer/model belongs to reality without being identical to its referent.
- [Distinction preservation under information loss](https://github.com/muritane/organizational-persistence/blob/main/distinction_preservation_under_information_loss.md): a compressed representation cannot reconstruct distinctions it has lost without further constraints.
- [Recoverable structure and sufficient representation](https://github.com/muritane/organizational-persistence/blob/main/recoverable_structure_sufficient_representation.md): the required distinction set is relative to the use-context; a conclusion does not preserve its derivation by default.
- [Relational constraint substrate](https://github.com/muritane/relational_constraint_substrate): begin with recoverable distinctions and relations rather than taking familiar categories as fundamental.
- [Invariant-generating constraint substrate](https://github.com/muritane/invariant_generating_constraint_substrate): recognition depends on what remains recoverable under projection.
- [Epistemic hygiene](https://github.com/muritane/constraint_grammar_discovery/blob/main/docs/30_architecture_ops/epistemic_hygiene.md): expose structure progressively for optional inspection rather than requiring universal attention.
- [The load-bearing stack as a type system](https://github.com/muritane/constraint_grammar_discovery/blob/main/docs/90_meta/type_system.md): distinguish under-typed claims from false ones; structural typing does not establish truth.
- [Authority injection and constraint realism](https://github.com/muritane/constraint_architecture/blob/main/docs/6_governance/authority_injection_and_constraint_realism.md): declared authority cannot suspend physical constraints.
- [Executability filter](https://github.com/muritane/executability-filter): execution-relevance is a limited structural test, not a universal correctness criterion.

## 8. Limits and reflexivity

This program is another selective domain model. Its enum variants, findings, and candidate failure loci are chosen by its author and do not exhaust the domain. The fields are public and can be populated with untrue evidence; nothing here authenticates sources, estimates sensor uncertainty, or verifies a claim against physical reality. The examples demonstrate properties of the implemented mapping, not a discovery about the prevalence of human irrationality. This repository retains its existing [CC BY 4.0 license](LICENSE).

A report must remain open to revision under further observations, including observations about its own inadequacy. Otherwise the proposed solution repeats the original problem at another layer.

> Preserve the distinctions required for diagnosis. Make the conditions of comparison inspectable. Do not attribute unresolved uncertainty to the observed entity merely because the evaluator can produce a verdict.

## 9. Criterion generation and verdict-guaranteeing evaluation

The earlier experiment holds the criterion fixed while examining the distinctions lost in observation and verdict compression. This companion experiment also makes the **generation of the criterion** inspectable.

For a nonnegative scalar capacity (x), consider the predicate `x >= target`. If a genuine upper bound (B) applies throughout the declared domain, the requirement (B+1) rejects every member of that domain. Alternatively, defining the target as (x+1) rejects every input without even needing to know its upper bound. Defining it as (x-1) accepts every positive input. These comparisons are arithmetically correct under their stated assumptions; they need not be justified requirements.

An objective physical bound does not confer objective authority on a chosen requirement. A discrepancy can be induced by the criterion generator without changing the observation or the evaluated system. Constructing a target is not equivalent to realizing it.

For a deterministic evaluator `Y = E(X)`, the mutual information `I(X;Y) = H(Y)` under a specified input distribution (because `H(Y|X) = 0`). A constant verdict therefore conveys zero bits distinguishing inputs, whether it always approves or always rejects. This concerns the verdict channel, not the information in the implementation, generated target, provenance, report, or other observations. A constant verdict may still correctly answer a narrow question for a homogeneous domain.

### Executable comparison

```sh
cargo run --example criterion_generation
cargo test --locked
```

The example uses five equally weighted, synthetic storage capacities (64, 128, 256, 512, 1024 GB). No measurements or claims about a real device are made.

| Policy | Generated target | Pass rate | Verdict entropy |
|---|---|---:|---:|
| Fixed | 128 GB | 80% | 0.722 bits |
| Observation-dependent | capacity + 1 GB | 0% | 0 bits |
| Observation-dependent | capacity - 1 GB | 100% | 0 bits |
| Above declared bound | 1024 + 1 GB | 0% | 0 bits |

These are expected results for the stated fixture distribution, not population estimates. The minus-one policy is demonstrated on positive capacities; a negative storage target is rejected. An observation outside a declared bound is reported as a generation error, not silently counted as a failure. Arithmetic is widened before calculating a target or residual.

The separate [criterion-generation module](src/criterion_generation.rs) preserves the policy, source, version, context and asserted justification alongside the capacity, generated target and comparison. It deliberately leaves the original diagnostic API unchanged. Its comparisons describe arithmetic conformity, not established empirical applicability. The same constant verdict can arise under a legitimate fixed requirement, so neither low entropy nor input dependence alone establishes manipulation.

### Distinctions for evaluating the evaluator

- **Measurement:** what does the observation actually establish?
- **Generation:** how was the threshold produced, and which inputs affect it?
- **Applicability and justification:** why does the requirement belong to this use-context? Who controls its revision, and under what constraints?
- **Discrimination:** which relevant differences can change the verdict under a declared test distribution?
- **Consequence:** what downstream operation is licensed by the verdict, and which distinctions must remain recoverable?

The generation provenance is a synthetic assertion, not an authentication mechanism or a proof of relevance. Adaptive thresholds can be useful in control and planning; the pathology is not adaptivity itself but treating a verdict guaranteed by construction as independently informative about the subject. A physically infeasible target may also be a valid research objective without implying a defect in every current implementation.

This extends the earlier distinction-preservation experiment and connects to the [metric validity](https://github.com/muritane/constraint_architecture/blob/main/docs/1_structural/typing_discipline.md#9-metric-validity) and [authority over threshold modification](https://github.com/muritane/constraint_architecture/blob/main/docs/6_governance/governance_layer.md) work. It is a small counterexample, not a universal metric of evaluator quality.
