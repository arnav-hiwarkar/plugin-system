use recipe_ir_probe::*;
use std::collections::{BTreeMap, BTreeSet};

const HEADER: &str = "param radius px 24.0
param threshold 0.8
param persistence 0.6
param strength 1.0
input source
input mask optional
stream trail 1
";

fn glow_graph_text() -> String {
    format!(
        "recipe 1
{HEADER}node out add_light base=#src in=#mix strength=$strength
node keep keep in=#mix stream=:trail
node mix add_scaled b=#prev in=#soft k=$persistence
node prev history back=1.0 stream=:trail
node soft blur in=#masked radius=px($radius)
node masked mask_if_bound coverage=:mask in=#lit
node lit highlights in=#src threshold=$threshold
node src read input=:source
output out
"
    )
}

fn glow_chain_text() -> String {
    format!(
        "chain 1
{HEADER}step prev history back=1.0 stream=:trail
step src read input=:source
step - highlights threshold=$threshold
step - mask_if_bound coverage=:mask
step - blur radius=px($radius)
step mix add_scaled b=#prev k=$persistence
step - keep stream=:trail
step - add_light base=#src strength=$strength
"
    )
}

fn envs() -> Vec<Env> {
    let mut out = Vec::new();
    for (scale, bound) in [(1.0, true), (0.5, false), (0.25, true)] {
        let mut params = BTreeMap::new();
        params.insert("radius".to_owned(), 40.0);
        params.insert("persistence".to_owned(), 0.3);
        params.insert("strength".to_owned(), 2.5);
        let bound: BTreeSet<String> = if bound {
            ["mask".to_owned()].into()
        } else {
            BTreeSet::new()
        };
        out.push(Env {
            params,
            scale,
            bound,
        });
    }
    out
}

fn evaluations(r: &Recipe) -> Vec<Result<Evaluation, IrError>> {
    envs().iter().map(|e| r.evaluate(e)).collect()
}

#[test]
fn authored_order_is_not_evaluation_order() {
    let authored = parse_recipe(&glow_graph_text()).unwrap();
    assert!(matches!(
        authored.evaluate(&envs()[0]),
        Err(IrError::UseBeforeDefinition { .. })
    ));
}

#[test]
fn graph_text_round_trip_preserves_order_and_bindings() {
    let canonical = parse_recipe(&glow_graph_text())
        .unwrap()
        .canonical()
        .unwrap();
    let text = print_recipe(&canonical);
    let reparsed = parse_recipe(&text).unwrap();
    assert_eq!(reparsed, canonical);
    assert_eq!(print_recipe(&reparsed.canonical().unwrap()), text);
    assert_eq!(evaluations(&reparsed), evaluations(&canonical));
    let first = canonical.evaluate(&envs()[0]).unwrap();
    assert_eq!(first.rounds, 1);
    assert!(first.output.contains("strength=2.5"));
    assert!(first.output.contains("radius=40.0"));
    let unbound = canonical.evaluate(&envs()[1]).unwrap();
    assert!(!unbound.output.contains("mask_if_bound"));
    assert!(unbound.output.contains("radius=20.0"));
}

#[test]
fn chain_round_trip_and_equivalence_with_graph() {
    let chain = parse_chain(&glow_chain_text()).unwrap();
    assert_eq!(parse_chain(&print_chain(&chain)).unwrap(), chain);
    let from_chain = chain.lower().unwrap();
    let graph = parse_recipe(&glow_graph_text())
        .unwrap()
        .canonical()
        .unwrap();
    assert_eq!(evaluations(&from_chain), evaluations(&graph));
    let as_graph_text = print_recipe(&from_chain.canonical().unwrap());
    assert_eq!(
        evaluations(&parse_recipe(&as_graph_text).unwrap()),
        evaluations(&graph)
    );
}

#[test]
fn every_node_permutation_has_one_canonical_text() {
    let base = parse_recipe(&glow_graph_text()).unwrap();
    let expected = print_recipe(&base.canonical().unwrap());
    let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..500 {
        let mut shuffled = base.clone();
        for i in (1..shuffled.nodes.len()).rev() {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let j = (seed >> 33) as usize % (i + 1);
            shuffled.nodes.swap(i, j);
        }
        assert_eq!(print_recipe(&shuffled.canonical().unwrap()), expected);
    }
}

fn canonical_sorted_by_id(r: &Recipe) -> Recipe {
    let mut out = r.clone();
    out.nodes.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

#[test]
fn falsifier_reordering_canonicalizer_is_caught() {
    let base = parse_recipe(&glow_graph_text()).unwrap();
    let good = evaluations(&base.canonical().unwrap());
    let broken = canonical_sorted_by_id(&base);
    assert_ne!(
        evaluations(&parse_recipe(&print_recipe(&broken)).unwrap()),
        good
    );

    let chain = parse_chain(&glow_chain_text()).unwrap();
    let mut sorted_steps = chain.clone();
    sorted_steps
        .steps
        .sort_by(|a, b| a.op.name().cmp(b.op.name()));
    let reordered = sorted_steps.lower().map(|r| evaluations(&r));
    assert_ne!(reordered, Ok(evaluations(&chain.lower().unwrap())));
}

#[test]
fn falsifier_dropped_or_baked_binding_is_caught() {
    let base = parse_recipe(&glow_graph_text())
        .unwrap()
        .canonical()
        .unwrap();
    let good = evaluations(&base);

    let mut dropped = base.clone();
    dropped
        .nodes
        .iter_mut()
        .find(|n| n.id == "mix")
        .unwrap()
        .args
        .remove("k");
    assert!(matches!(
        parse_recipe(&print_recipe(&dropped)).unwrap().check(),
        Err(IrError::MissingArg { .. })
    ));

    let mut baked = base.clone();
    baked
        .nodes
        .iter_mut()
        .find(|n| n.id == "out")
        .unwrap()
        .args
        .insert("strength".into(), Expr::Lit(1.0));
    assert_ne!(
        evaluations(&parse_recipe(&print_recipe(&baked)).unwrap()),
        good
    );
}

#[test]
fn feedback_cycle_is_rejected_but_history_is_admitted() {
    let cyclic =
        glow_graph_text().replace("node mix add_scaled b=#prev", "node mix add_scaled b=#out");
    assert!(matches!(
        parse_recipe(&cyclic).unwrap().canonical(),
        Err(IrError::Cycle(_))
    ));
    let too_deep = glow_graph_text().replace("history back=1.0", "history back=2.0");
    assert!(matches!(
        parse_recipe(&too_deep).unwrap().check(),
        Err(IrError::HistoryTooDeep(_))
    ));
    let two_keeps = glow_graph_text().replace(
        "output out",
        "node keep2 keep in=#soft stream=:trail\noutput out",
    );
    assert!(matches!(
        parse_recipe(&two_keeps).unwrap().check(),
        Err(IrError::KeepCount(_))
    ));
}

#[test]
fn analysis_dependent_step_costs_a_probe_round_and_nesting_is_bounded() {
    let one = "chain 1
param target 0.18
input source
step src read input=:source
step st statistics
step - exposure gain=div($target,#st.mean_luma)
";
    let chain = parse_chain(one).unwrap();
    assert_eq!(parse_chain(&print_chain(&chain)).unwrap(), chain);
    let eval = chain.lower().unwrap().evaluate(&envs()[0]).unwrap();
    assert_eq!(eval.rounds, 2);
    assert_eq!(
        eval.output,
        "exposure(gain=div(0.18,probe[statistics(in=read(input=:source))].mean_luma),in=read(input=:source))"
    );

    let nested =
        format!("{one}step st2 statistics\nstep - exposure gain=div($target,#st2.mean_luma)\n");
    let lowered = parse_chain(&nested).unwrap().lower().unwrap();
    assert_eq!(lowered.evaluate(&envs()[0]), Err(IrError::ProbeRounds(3)));

    let stat_as_image = "chain 1\ninput source\nstep src read input=:source\nstep st statistics\nstep - blur in=#st radius=1.0\n";
    assert!(matches!(
        parse_chain(stat_as_image).unwrap().lower(),
        Err(IrError::WrongType { .. })
    ));
}
