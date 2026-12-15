use icentral_nodeid::{GetLimitedNodeIdRange, GetNodeIdRange, NodeId};
use icentral_scores::BetweennessScores;

#[test]
fn accumulation_halving_and_reuse_preserve_unordered_pair_scores() {
    let a = NodeId::from(1);
    let b = NodeId::from(2);
    let mut scores = BetweennessScores::new(3, "indexed");
    scores.increase_score_for_node(a, 3.0);
    scores.increase_score_for_node(a, 1.0);
    scores.set_score_for_node(b, 2.0);
    scores.decrease_score_for_node(b, 0.5);
    scores.halve();
    assert_eq!(scores.score_for_node(a), 2.0);
    assert_eq!(scores.score_for_node(b), 0.75);
    assert_eq!(scores.limited_nodeid_range(Some(2)), [NodeId::zero(), a]);
    scores.reinit(4);
    assert_eq!(scores.len(), 4);
    assert!(scores
        .nodeid_range()
        .iter()
        .all(|&v| scores.score_for_node(v) == 0.0));
}

#[test]
fn sparse_ids_preserve_their_original_labels() {
    let a = NodeId::from(41);
    let b = NodeId::from(103);
    let mut scores = BetweennessScores::new_from_nodeids(vec![a, b], "mapped");
    scores.increase_score_for_node(b, 3.0);
    scores.halve();
    let mut nodes = scores.nodeid_range();
    nodes.sort_unstable();
    assert_eq!(nodes, [a, b]);
    assert_eq!(scores.score_for_node(a), 0.0);
    assert_eq!(scores.score_for_node(b), 1.5);
}
