use icentral_brandes::{brandes_block, incremental_brandes, BrandesGraph};
use icentral_component::Component;
use icentral_edge::Edge;
use icentral_edges::InsertEdge;
use icentral_graph::Graph;
use icentral_graph_hash::GraphHash;
use icentral_nodeid::NodeId;
use icentral_scores::BetweennessScores;
use renew_traits::{CreateNamedEmpty, InitWithSize};
use std::sync::{Arc, Mutex};

fn graph(edges: &[(usize, usize)]) -> Graph<GraphHash> {
    graph_with_size(4, edges)
}

fn graph_with_size(size: usize, edges: &[(usize, usize)]) -> Graph<GraphHash> {
    let mut graph = Graph::empty("update fixture");
    graph.init_size(size);
    for &(u, v) in edges {
        graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
    }
    graph
}

#[test]
fn every_five_vertex_nonedge_matches_full_recomputation() {
    let edges: Vec<_> = (0..5)
        .flat_map(|u| (u + 1..5).map(move |v| (u, v)))
        .collect();
    let nodes: Vec<_> = (0..5).map(NodeId::from).collect();
    let mut checks = 0;
    for mask in 0..(1 << edges.len()) {
        let before: Vec<_> = edges
            .iter()
            .enumerate()
            .filter_map(|(bit, &edge)| (mask & (1 << bit) != 0).then_some(edge))
            .collect();
        let original = graph_with_size(5, &before);
        let baseline = BrandesGraph::new(&original, nodes.clone())
            .unwrap()
            .scores(1)
            .unwrap();
        let original = Arc::new(Mutex::new(original));
        for (bit, &(u, v)) in edges.iter().enumerate() {
            if mask & (1 << bit) != 0 {
                continue;
            }
            let mut scores = BetweennessScores::new(5, "initial scores");
            for (&node, &score) in nodes.iter().zip(&baseline) {
                scores.set_score_for_node(node, score);
            }
            incremental_brandes(
                Arc::clone(&original),
                NodeId::from(v),
                NodeId::from(u),
                &mut scores,
            )
            .unwrap();
            let mut modified = graph_with_size(5, &before);
            modified.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
            let expected = BrandesGraph::new(&modified, nodes.clone())
                .unwrap()
                .scores(1)
                .unwrap();
            for (&node, score) in nodes.iter().zip(expected) {
                assert!(
                    (scores.score_for_node(node) - score).abs() < 1e-12,
                    "edges={before:?} edit=({u},{v}) vertex={node} expected={score}, got={}",
                    scores.score_for_node(node)
                );
            }
            checks += 1;
        }
    }
    assert_eq!(checks, 5_120);
}

#[test]
fn reversed_insertion_endpoints_and_two_source_distance_cases() {
    let mut scores = BetweennessScores::new(4, "path baseline");
    scores.set_score_for_node(NodeId::from(1), 2.0);
    scores.set_score_for_node(NodeId::from(2), 2.0);
    let path = Arc::new(Mutex::new(graph(&[(0, 1), (1, 2), (2, 3)])));
    incremental_brandes(path, NodeId::from(3), NodeId::zero(), &mut scores).unwrap();
    assert_eq!(
        [0, 1, 2, 3].map(|i| scores.score_for_node(NodeId::from(i))),
        [0.5; 4]
    );
}

#[test]
fn insertion_connects_a_previously_unreachable_side() {
    let mut scores = BetweennessScores::new(4, "disconnected baseline");
    let graph = Arc::new(Mutex::new(graph(&[(0, 1), (2, 3)])));
    incremental_brandes(graph, NodeId::from(1), NodeId::from(2), &mut scores).unwrap();
    assert_eq!(
        [0, 1, 2, 3].map(|i| scores.score_for_node(NodeId::from(i))),
        [0.0, 2.0, 2.0, 0.0]
    );
}

#[test]
fn invalid_insertions_leave_scores_unchanged() {
    let path = Arc::new(Mutex::new(graph(&[(0, 1), (1, 2), (2, 3)])));
    let mut scores = BetweennessScores::new(4, "unchanged scores");
    scores.set_score_for_node(NodeId::from(1), 2.0);
    for (u, v) in [(0, 0), (0, 1), (1, 0), (0, 7)] {
        assert!(incremental_brandes(
            Arc::clone(&path),
            NodeId::from(u),
            NodeId::from(v),
            &mut scores
        )
        .is_err());
        assert_eq!(
            [0, 1, 2, 3].map(|i| scores.score_for_node(NodeId::from(i))),
            [0.0, 2.0, 0.0, 0.0]
        );
    }
}

#[test]
fn source_blocks_add_each_contribution_once() {
    let path = graph(&[(0, 1), (1, 2), (2, 3)]);
    let component = Arc::new(Mutex::new(Component::new_from_graph_ref(&path, "path")));
    let scores = Arc::new(Mutex::new(Vec::new()));
    for ids in [[0, 2], [1, 3]] {
        let ids = Arc::new(Mutex::new(ids.map(NodeId::from).to_vec()));
        brandes_block(Arc::clone(&scores), Arc::clone(&component), ids).unwrap();
    }
    assert_eq!(*scores.lock().unwrap(), [0.0, 2.0, 2.0, 0.0]);
}

#[test]
fn sparse_graph_labels_survive_full_partial_and_single_source_traversals() {
    use icentral_brandes::{
        brandes_bc, brandes_bc_hash_out, brandes_betweenness_centrality,
        brandes_betweenness_centrality_iteration, brandes_iter_hash_out, brandes_iter_with_graph,
    };
    use icentral_scores::CreateScoresVector;

    let mut graph = Graph::<GraphHash>::empty("sparse path");
    for (src, dst) in [(20, 400), (400, 900)] {
        graph.insert_edge(&Edge::new_with_ids(src, dst)).unwrap();
    }
    let [a, b, c] = [20, 400, 900].map(NodeId::from);
    let check = |scores: BetweennessScores, middle: f64| {
        assert_eq!(scores.len(), 3);
        assert_eq!([a, b, c].map(|v| scores.score_for_node(v)), [0.0, middle, 0.0]);
    };
    check(graph.create_scores_vector(), 0.0);
    check(brandes_betweenness_centrality(&graph).unwrap(), 1.0);
    check(brandes_bc(&mut graph, None).unwrap(), 1.0);
    check(brandes_bc_hash_out(&graph, None).unwrap(), 1.0);
    // A source budget returns raw contributions, even when it covers all nodes.
    for limit in 0..=3 {
        let expected = graph.limited_nodeid_range(Some(limit))
            .into_iter().filter(|&v| v != b).count() as f64;
        check(brandes_bc(&mut graph, Some(limit)).unwrap(), expected);
        check(brandes_bc_hash_out(&graph, Some(limit)).unwrap(), expected);
    }
    let mut scores = graph.create_scores_vector();
    brandes_betweenness_centrality_iteration(&graph, a, &mut scores).unwrap();
    brandes_iter_hash_out(&graph, c, &mut scores).unwrap();
    brandes_iter_with_graph(&mut graph, a, &mut scores).unwrap();
    assert!(brandes_iter_hash_out(&graph, NodeId::zero(), &mut scores).is_err());
    check(scores, 3.0);
}

#[test]
fn incremental_rejects_missing_dense_keys_before_accessing_neighbors() {
    use icentral_scores::CreateScoresVector;

    let mut graph = Graph::<GraphHash>::empty("sparse edit");
    graph.insert_edge(&Edge::new_with_ids(20, 400)).unwrap();
    let mut scores = graph.create_scores_vector();
    let graph = Arc::new(Mutex::new(graph));
    assert!(incremental_brandes(
        Arc::clone(&graph), NodeId::zero(), NodeId::from(1), &mut scores,
    ).is_err());
    assert!(!graph.is_poisoned());
    assert_eq!(scores.len(), 2);
    assert_eq!(scores.score_for_node(NodeId::from(20)), 0.0);
    assert_eq!(scores.score_for_node(NodeId::from(400)), 0.0);
}
