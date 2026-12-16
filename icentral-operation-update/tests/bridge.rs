use icentral_component::CompType;
use icentral_edge::Edge;
use icentral_edges::{GetEdges, HasEdge, InsertEdge};
use icentral_errors::BCError;
use icentral_graph::Graph;
use icentral_graph_hash::GraphHash;
use icentral_nodeid::NodeId;
use icentral_operation::Operation;
use icentral_operation_update::update_bc;
use icentral_scores::BetweennessScores;
use renew_traits::CreateNamedEmpty;

// Delta is the contribution of the crossing pairs alone, before adding seeds.
// The public wrapper changes scores but leaves the caller's graph intact.
fn check_bridge(links: &[(usize, usize)], bridge: Edge, workers: usize, delta: &[f64]) {
    let mut graph = Graph::<GraphHash>::empty("bridge");
    let n = delta.len();
    for v in 0..n {
        graph.set_neighbors(NodeId::from(v), Vec::new());
    }
    for &(u, v) in links {
        graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
    }
    let seed = |v: usize| (v as f64 - 3.5) * 0.25;
    for op in [Operation::Insertion, Operation::Deletion] {
        if op.is_deletion() {
            graph.insert_edge(&bridge).unwrap();
        }
        let edges = graph.edges().clone();
        let rows: Vec<_> = (0..n).map(|v| graph.neighbors(NodeId::from(v))).collect();
        for edit in [bridge, bridge.reversed()] {
            let mut scores = BetweennessScores::new(n, "seeded scores");
            for v in 0..n {
                scores.set_score_for_node(NodeId::from(v), seed(v));
            }
            let result = update_bc(
                &mut scores,
                &mut graph,
                CompType::BiconnectedComponent,
                edit,
                Some(workers),
                Some(op),
            );
            if workers == 0 {
                assert!(matches!(result, Err(BCError::DataMismatch { .. })));
            } else {
                result.unwrap();
            }
            assert_eq!(graph.edges().len(), edges.len());
            assert!(edges.iter().all(|e| graph.edges().has_edge(e)));
            for (v, &change) in delta.iter().enumerate() {
                let id = NodeId::from(v);
                assert_eq!(graph.neighbors(id), rows[v]);
                let expected = if workers == 0 {
                    seed(v)
                } else if op.is_insertion() {
                    seed(v) + change
                } else {
                    seed(v) - change
                };
                let got = scores.score_for_node(id);
                assert!(
                    (got - expected).abs() < 1e-9,
                    "{op:?} {edit:?}, vertex {v}: {got} vs {expected}"
                );
            }
        }
    }
}

#[test]
fn bridge_splits_tied_routes_and_preserves_bystanders() {
    // Each of the three vertices across the cut sends half a route
    // through each arm of the diamond to vertex 3. The edge 7-8 stays apart.
    check_bridge(
        &[(0, 1), (0, 2), (1, 3), (2, 3), (4, 5), (5, 6), (7, 8)],
        Edge::new_with_ids(0, 4),
        2,
        &[9.0, 1.5, 1.5, 0.0, 8.0, 4.0, 0.0, 0.0, 0.0],
    );
}

#[test]
fn bridge_excludes_endpoints_on_singleton_sides() {
    check_bridge(&[], Edge::new_with_ids(0, 1), 1, &[0.0, 0.0]);
    check_bridge(
        &[(0, 1), (1, 2)],
        Edge::new_with_ids(2, 3),
        1,
        &[0.0, 1.0, 2.0, 0.0],
    );
}

#[test]
fn bridge_rejects_zero_workers_without_changing_scores() {
    check_bridge(&[(0, 1)], Edge::new_with_ids(1, 2), 0, &[0.0, 1.0, 0.0]);
}

#[test]
fn bridge_handles_more_shortest_routes_than_f64_can_count() {
    const LAYERS: usize = 1025;
    let sink = 2 * LAYERS + 1;
    let (l, r, a, b, target) = (sink + 1, sink + 2, sink + 3, sink + 4, sink + 5);
    let isolated = sink + 6;
    let mut links = vec![(0, 1), (0, 2)];
    let mut delta = vec![0.0; isolated + 1];
    delta[0] = target as f64;
    // All suffix counts overflow. The final target receives one third
    // of its routes through a, two thirds through b.
    links.extend([
        (sink, l),
        (sink, r),
        (l, a),
        (l, b),
        (r, b),
        (a, target),
        (b, target),
    ]);
    delta[sink] = 5.0;
    delta[l] = 13.0 / 6.0;
    delta[r] = 5.0 / 6.0;
    delta[a] = 1.0 / 3.0;
    delta[b] = 2.0 / 3.0;
    for k in 0..LAYERS {
        for v in [2 * k + 1, 2 * k + 2] {
            // Each vertex gets half of every later layer and half of the
            // routes to the sink (2^1025) and each of five later vertices.
            delta[v] = (LAYERS - k - 1) as f64 + 3.0;
            if k + 1 == LAYERS {
                links.push((v, sink));
            } else {
                links.extend([(v, 2 * k + 3), (v, 2 * k + 4)]);
            }
        }
    }
    check_bridge(&links, Edge::new_with_ids(0, isolated), 1, &delta);
}
