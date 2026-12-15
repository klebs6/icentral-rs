use icentral_alg::{icentral, icentral_block, icentral_serial, icentral_serial_iter};
use icentral_component::Component;
use icentral_distances::DistanceMap;
use icentral_edge::Edge;
use icentral_edges::InsertEdge;
use icentral_graph_hash::GraphHash;
use icentral_graph_interface::InsertNode;
use icentral_nodeid::NodeId;
use icentral_operation::Operation;
use icentral_scores::BetweennessScores;
use icentral_workspace::ICentralWorkspace;
use renew_traits::CreateNamedEmpty;
use std::sync::{Arc, Mutex};

#[path = "support/paths.rs"]
mod paths;
use paths::{adjacency, reference_scores, Pair};

fn component(n: usize, edges: &[Pair]) -> Component {
    let mut graph = GraphHash::empty("oracle graph");
    for vertex in 0..n {
        graph.insert_node(NodeId::from(vertex));
    }
    for &(u, v) in edges {
        graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
    }
    Component::new_from_graph_ref(&graph, "oracle component")
}

fn verify_update(n: usize, old_edges: &[Pair], edited_edge: Pair, op: Operation) {
    let old_neighbors = adjacency(n, old_edges);
    let old_scores = reference_scores(&old_neighbors);
    let mut new_edges = old_edges.to_vec();
    match op {
        Operation::Insertion => new_edges.push(edited_edge),
        Operation::Deletion => new_edges.retain(|&edge| edge != edited_edge),
    }
    let expected = reference_scores(&adjacency(n, &new_edges));

    let mut graph = component(n, old_edges);
    let mut delta = BetweennessScores::new(n, "oracle delta");
    let (u, v) = edited_edge;
    icentral_serial(&mut delta, &mut graph, Edge::new_with_ids(u, v), op).unwrap();

    let actual: Vec<_> = old_scores
        .iter()
        .enumerate()
        .map(|(vertex, before)| before + delta.score_for_node(NodeId::from(vertex)))
        .collect();
    for (vertex, (&actual_value, &expected_value)) in actual.iter().zip(&expected).enumerate() {
        assert!(
            (actual_value - expected_value).abs() <= 1e-12,
            "{op:?} {edited_edge:?} on {n} vertices with old edges {old_edges:?}: \
             vertex {vertex}, got {actual:?}, expected {expected:?}"
        );
    }
}

#[test]
fn forwards_both_new_shortest_paths_past_a_merge() {
    let edges = [(0, 1), (1, 2), (2, 3), (2, 4), (3, 5), (4, 5), (5, 6)];
    verify_update(7, &edges, (0, 2), Operation::Insertion);
}

#[test]
fn inserts_a_bridge_and_visits_the_newly_reachable_side() {
    verify_update(4, &[(0, 1), (2, 3)], (1, 2), Operation::Insertion);
}

#[test]
fn block_insertion_leaves_an_equidistant_source_unchanged() {
    let edges = [(0, 1), (1, 2)];
    let graph = Arc::new(Mutex::new(component(3, &edges)));
    let scores = Arc::new(Mutex::new(BetweennessScores::new(3, "block delta")));
    let sources = Arc::new(Mutex::new(vec![NodeId::from(1)]));
    icentral_block(
        Arc::clone(&scores),
        graph,
        Edge::new_with_ids(0, 2),
        sources,
        Operation::Insertion,
    )
    .unwrap();
    let scores = scores.lock().unwrap();
    assert_eq!(
        [0, 1, 2].map(|i| scores.score_for_node(NodeId::from(i))),
        [0.0; 3]
    );
}

#[test]
fn graph_hash_keeps_neighbors_at_shared_endpoints() {
    let mut graph = GraphHash::empty("path constructor");
    for (u, v) in [(0, 1), (1, 2), (2, 1)] {
        graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
    }
    let mut neighbors = graph.neighbors(NodeId::from(1));
    neighbors.sort_unstable();
    assert_eq!(neighbors, [NodeId::from(0), NodeId::from(2)]);
    assert_eq!(graph.num_edges(), 2);
}

#[test]
fn every_single_edge_edit_on_two_to_five_vertices_matches_the_oracle() {
    let mut checked = 0;
    for n in 2..=5 {
        let pairs: Vec<_> = (0..n)
            .flat_map(|u| (u + 1..n).map(move |v| (u, v)))
            .collect();
        for mask in 0..1 << pairs.len() {
            let old_edges: Vec<_> = pairs
                .iter()
                .copied()
                .enumerate()
                .filter_map(|(index, edge)| (mask & (1 << index) != 0).then_some(edge))
                .collect();
            for (index, &edge) in pairs.iter().enumerate() {
                let op = if mask & (1 << index) == 0 {
                    Operation::Insertion
                } else {
                    Operation::Deletion
                };
                verify_update(n, &old_edges, edge, op);
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 10_650);
}

#[test]
fn parallel_updates_match_the_oracle_with_uneven_and_excess_workers() {
    let separated = [(0, 1), (1, 2), (3, 4), (4, 5), (3, 5)];
    let connected = [(0, 1), (1, 2), (3, 4), (4, 5), (3, 5), (2, 3)];
    for (old, new, op) in [
        (&separated[..], &connected[..], Operation::Insertion),
        (&connected[..], &separated[..], Operation::Deletion),
    ] {
        let graph = Arc::new(Mutex::new(component(6, old)));
        let expected: Vec<_> = reference_scores(&adjacency(6, new))
            .into_iter()
            .zip(reference_scores(&adjacency(6, old)))
            .map(|(after, before)| after - before)
            .collect();
        for workers in [1, 2, 4, 6, 64] {
            let mut output = BetweennessScores::empty_mapped("parallel result");
            for _ in 0..2 {
                icentral(
                    workers,
                    &mut output,
                    graph.clone(),
                    Edge::new_with_ids(2, 3),
                    Some(op),
                )
                .unwrap();
                let actual: Vec<_> = (0..6)
                    .map(|v| output.score_for_node(NodeId::from(v)))
                    .collect();
                assert_eq!(actual, expected, "{op:?} using {workers} workers");
            }
        }
    }
}

#[test]
fn invalid_inputs_leave_existing_scores_intact() {
    let graph = Arc::new(Mutex::new(component(3, &[(0, 1), (1, 2)])));
    let valid = Edge::new_with_ids(0, 2);
    let mut output = BetweennessScores::new(3, "existing scores");
    let vertex = NodeId::from(1);
    output.set_score_for_node(vertex, 7.0);
    assert!(icentral(0, &mut output, graph.clone(), valid, None).is_err());
    assert!(icentral(
        2,
        &mut output,
        graph.clone(),
        Edge::new_with_ids(0, 3),
        None
    )
    .is_err());
    for (op, invalid_edge) in [
        (Operation::Insertion, Edge::new_with_ids(0, 0)),
        (Operation::Insertion, Edge::new_with_ids(1, 0)),
        (Operation::Deletion, valid),
    ] {
        assert!(icentral(2, &mut output, graph.clone(), invalid_edge, Some(op)).is_err());
    }
    assert!(icentral_serial_iter(
        vertex,
        &mut ICentralWorkspace::new_init_all(3, "existing workspace"),
        &DistanceMap::empty_mapped("missing distances"),
        &DistanceMap::new(3, "known distances"),
        &mut output,
        &graph.lock().unwrap(),
        valid,
        Operation::Insertion,
    )
    .is_err());
    assert_eq!(output.score_for_node(vertex), 7.0);

    let output = Arc::new(Mutex::new(output));
    let invalid = Arc::new(Mutex::new(vec![NodeId::from(0), NodeId::from(3)]));
    assert!(icentral_block(output.clone(), graph, valid, invalid, Operation::Insertion).is_err());
    assert_eq!(output.lock().unwrap().score_for_node(vertex), 7.0);
}

#[test]
fn overflowing_path_counts_leave_existing_scores_intact() {
    let diamonds = 1025;
    let vertices = 3 * diamonds + 1;
    let edges: Vec<_> = (0..diamonds)
        .flat_map(|i| {
            let entrance = 3 * i;
            [
                (entrance, entrance + 1),
                (entrance, entrance + 2),
                (entrance + 1, entrance + 3),
                (entrance + 2, entrance + 3),
            ]
        })
        .collect();
    let graph = component(vertices, &edges);
    let mut output = BetweennessScores::new(vertices, "existing scores");
    output.set_score_for_node(NodeId::zero(), 7.0);
    let error = icentral_serial(
        &mut output,
        &graph,
        Edge::new_with_ids(0, 3),
        Operation::Insertion,
    )
    .unwrap_err();
    assert!(format!("{error:?}").contains("shortest-path count"));
    assert_eq!(output.score_for_node(NodeId::zero()), 7.0);
}

#[test]
fn direct_source_calls_reject_invalid_edits_before_touching_scores_or_workspace() {
    use icentral_alg::{icentral_iter, icentral_iter_deletion, icentral_iter_insertion};

    let cycle = component(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]);
    let ids = [0, 1, 2, 3].map(NodeId::from);
    let source = ids[0];
    let mut scores = BetweennessScores::new(4, "single source");
    for id in ids {
        scores.set_score_for_node(id, id.val() as f64);
    }
    let mut workspace = ICentralWorkspace::new_init_all(4, "single source");
    workspace.stack_push(ids[3]);
    let duplicate = Edge::new_with_ids(0, 1);
    let diagonal = Edge::new_with_ids(0, 2);
    for (edge, op) in [
        (duplicate, Operation::Insertion),
        (duplicate.reversed(), Operation::Insertion),
        (diagonal, Operation::Deletion),
        (Edge::new_with_ids(0, 0), Operation::Insertion),
    ] {
        assert!(icentral_iter(
            &mut scores, &cycle, source, edge, &mut workspace, None, None, Some(op),
        )
        .is_err());
        assert_eq!(ids.map(|id| scores.score_for_node(id)), [0.0, 1.0, 2.0, 3.0]);
        assert_eq!(workspace.stack_len(), 1);
        assert_eq!(workspace.stack_node_at_index(0), ids[3]);
    }
    assert!(icentral_iter_insertion(
        4, &mut scores, &cycle, source, duplicate, &mut workspace, 1.0, true, Operation::Insertion,
    )
    .is_err());
    assert!(icentral_iter_deletion(&mut scores, &cycle, source, diagonal, &mut workspace).is_err());
    assert_eq!(ids.map(|id| scores.score_for_node(id)), [0.0, 1.0, 2.0, 3.0]);
    assert_eq!(workspace.stack_len(), 1);
    assert_eq!(workspace.stack_node_at_index(0), ids[3]);

    // Adding the diagonal removes two equal routes to 2. Source 0 accounts
    // for half of the unordered pair, reducing each intermediate by 1/4.
    icentral_iter(&mut scores, &cycle, source, diagonal, &mut workspace, None, None, None).unwrap();
    assert_eq!(ids.map(|id| scores.score_for_node(id)), [0.0, 0.75, 2.0, 2.75]);
}
