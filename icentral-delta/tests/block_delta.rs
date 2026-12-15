use icentral_bcc::BiconnectedComponentsStat;
use icentral_delta::BiconnectedComponentsDelta;
use icentral_distances::DistanceMap;
use icentral_edge::Edge;
use icentral_edges::InsertEdge;
use icentral_errors::BetweennessCentralityError;
use icentral_graph_hash::GraphHash;
use icentral_nodeid::NodeId;
use icentral_scores::BetweennessScores;
use renew_traits::CreateNamedEmpty;
use std::time::Duration;

#[test]
fn sparse_block_delta_accounts_for_external_vertices_and_iteration_budgets() {
    let mut block = BiconnectedComponentsDelta::<GraphHash>::empty("block");
    for (a, b) in [(2, 5), (5, 9), (2, 9)] {
        block
            .bcc_subgraph_mut()
            .insert_edge(&Edge::new_with_ids(a, b))
            .unwrap();
    }
    let src = NodeId::from(2);
    let dst = NodeId::from(9);
    let vertex = NodeId::from(5);
    block.bcc_fast_subgraph_reset_with_graphhash();
    let local = block.bcc_fast_subgraph_label_map_outin(dst);
    block.map_delta_articulation_point(local, &vec![1, 1]);

    let mut stats = BiconnectedComponentsStat::default();
    let mut delta = BetweennessScores::new_from_nodeids(vec![src, vertex, dst], "delta");
    block
        .compute_bc_maxiter_exp(&mut delta, src, dst, &mut stats, None, Some(0))
        .unwrap();
    assert_eq!(
        [stats.num_d0_iter, stats.num_d1_iter, stats.num_d2_iter],
        [1, 0, 0]
    );
    assert_eq!(delta.score_for_node(vertex), 0.0);

    block
        .compute_bc_exp(&mut delta, src, dst, &mut stats, None, None)
        .unwrap();
    assert_eq!(
        [stats.num_d0_iter, stats.num_d1_iter, stats.num_d2_iter],
        [1, 0, 2]
    );
    assert_eq!(
        [src, vertex, dst].map(|v| delta.score_for_node(v)),
        [0.0, -3.0, 0.0]
    );
    assert!(block.bcc_subgraph().has_edge(&Edge::new(src, dst)));
}

#[test]
fn delta_iterations_propagate_invalid_sources_without_recording_work() {
    let mut block = BiconnectedComponentsDelta::<GraphHash>::empty("block");
    let [src, dst, invalid] = [0, 1, 2].map(NodeId::from);
    block
        .bcc_subgraph_mut()
        .insert_edge(&Edge::new(src, dst))
        .unwrap();
    block.bcc_fast_subgraph_reset_with_graphhash();

    let mut scores = BetweennessScores::new(2, "scores");
    scores.set_score_for_node(src, 7.0);
    let mut counts = vec![0; 3];
    let mut elapsed = vec![Duration::ZERO; 3];
    let sources = vec![invalid];
    let mut src_distances = DistanceMap::new(3, "source distances");
    let mut dst_distances = DistanceMap::new(3, "destination distances");
    src_distances.set_zero_distance(invalid);
    dst_distances.set_distance_for_node(invalid, 1.0);
    let adjacent = block.do_d1_iter(
        &mut scores,
        None,
        &sources,
        &mut counts,
        &mut elapsed,
        src,
        dst,
        &src_distances,
        &dst_distances,
    );
    assert!(matches!(
        adjacent,
        Err(BetweennessCentralityError::NoKey { key: 2 })
    ));

    dst_distances.set_distance_for_node(invalid, 2.0);
    let distant = block.do_d2_iter(
        &mut scores,
        None,
        &sources,
        &mut counts,
        &mut elapsed,
        src,
        dst,
        &src_distances,
        &dst_distances,
    );
    assert!(matches!(
        distant,
        Err(BetweennessCentralityError::NoKey { key: 2 })
    ));
    assert_eq!(
        [src, dst].map(|node| scores.score_for_node(node)),
        [7.0, 0.0]
    );
    assert_eq!(counts, vec![0; 3]);
    assert_eq!(elapsed, vec![Duration::ZERO; 3]);
}

#[test]
fn single_source_delta_uses_the_updated_fast_graph_and_preserves_ties() {
    let mut block = BiconnectedComponentsDelta::<GraphHash>::empty("path");
    for i in 0..4 {
        block.bcc_subgraph_mut().insert_edge(&Edge::new_with_ids(i, i + 1)).unwrap();
    }
    block.bcc_fast_subgraph_reset_with_graphhash();
    let nodes = [0, 1, 2, 3, 4].map(NodeId::from);
    let [a, b, c, d, _] = nodes.map(|v| block.bcc_fast_subgraph_label_map_outin(v));
    let mut scores = BetweennessScores::new(5, "delta");

    block.iteration2_step2(a, &vec![], &mut scores).unwrap();
    block.iteration(b, a, c, 1.0, 1.0, &mut scores).unwrap();
    assert_eq!(nodes.map(|v| scores.score_for_node(v)), [0.0; 5]);

    // After inserting 0--3, vertex 2 is reached equally via 1 and 3.
    block.iteration(a, d, a, 3.0, 0.0, &mut scores).unwrap();
    assert_eq!(nodes.map(|v| scores.score_for_node(v)), [0.0, -1.25, -1.0, 0.25, 0.0]);
}

#[test]
fn debug_recomputation_adds_the_new_dependency_and_restores_topology() {
    let mut block = BiconnectedComponentsDelta::<GraphHash>::empty("debug path");
    for i in 0..3 {
        block.bcc_subgraph_mut().insert_edge(&Edge::new_with_ids(i, i + 1)).unwrap();
    }
    let nodes = [0, 1, 2, 3].map(NodeId::from);
    let [a, b, c, _] = nodes;
    let mut scores = BetweennessScores::new(4, "scores");
    scores.set_score_for_node(b, 2.0);
    block.dbg_iteration(a, a, c, 0.0, 2.0, &mut scores).unwrap();
    assert_eq!(nodes.map(|v| scores.score_for_node(v)), [0.0, 1.0, 0.0, 0.0]);
    assert!(!block.bcc_subgraph().has_edge(&Edge::new(a, c)));
    block.dbg_iteration(a, b, a, 1.0, 0.0, &mut scores).unwrap();
    assert!(block.bcc_subgraph().has_edge(&Edge::new(a, b)));
    assert_eq!(nodes.map(|v| scores.score_for_node(v)), [0.0, 1.0, 0.0, 0.0]);
}
