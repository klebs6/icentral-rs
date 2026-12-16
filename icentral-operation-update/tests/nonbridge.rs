use icentral_component::CompType;
use icentral_edge::Edge;
use icentral_edges::{GetEdges, HasEdge, InsertEdge};
use icentral_graph::Graph;
use icentral_graph_hash::GraphHash;
use icentral_nodeid::NodeId;
use icentral_operation::Operation;
use icentral_operation_update::update_bc;
use icentral_scores::BetweennessScores;
use renew_traits::CreateNamedEmpty;

fn check(
    links: &[(usize, usize)],
    edit: Edge,
    change: &[f64],
    workers: usize,
    operation: Operation,
) {
    let n = change.len();
    let mut graph = Graph::<GraphHash>::empty("block");
    let mut scores = BetweennessScores::new(n, "seed");
    let seed = |v: usize| (v % 7) as f64 / 8.0 - 0.25;
    for v in 0..n {
        let node = NodeId::from(v);
        graph.set_neighbors(node, vec![]);
        scores.set_score_for_node(node, seed(v));
    }
    if operation.is_deletion() {
        graph.insert_edge(&edit.reversed()).unwrap();
    }
    for &(u, v) in links {
        graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
    }
    let edges = graph.edges().clone();
    let rows: Vec<_> = (0..n).map(|v| graph.neighbors(NodeId::from(v))).collect();
    let result = update_bc(
        &mut scores,
        &mut graph,
        CompType::BiconnectedComponent,
        edit,
        Some(workers),
        Some(operation),
    );
    if workers == 0 {
        assert!(result.is_err());
    } else {
        result.unwrap();
    }
    assert_eq!(graph.edges().len(), edges.len());
    assert!(edges.iter().all(|e| graph.edges().has_edge(e)));
    for (v, &delta) in change.iter().enumerate() {
        let id = NodeId::from(v);
        assert_eq!(rows[v], graph.neighbors(id));
        let expected = seed(v)
            + if workers == 0 {
                0.0
            } else if operation.is_insertion() {
                delta
            } else {
                -delta
            };
        let actual = scores.score_for_node(id);
        assert!(
            (expected - actual).abs() < 1e-8,
            "vertex {v}, got {actual}, expected {expected}"
        );
    }
}

#[test]
fn block_weights_split_crossing_pairs_between_equally_short_routes() {
    // The groups at 0 and 3 include two leaves and a three-vertex tail,
    // respectively. Each of the twelve pairs formerly split evenly via
    // 1 and 2. Neither interior vertex is an active source.
    let links = [
        (0, 1),
        (0, 2),
        (1, 3),
        (2, 3),
        (0, 4),
        (0, 5),
        (3, 6),
        (6, 7),
        (7, 8),
        (9, 10),
    ];
    let expected = [0., -6., -6., 0., 0., 0., 0., 0., 0., 0., 0., 0.];
    for workers in [0, 1, 2, 4] {
        for op in [Operation::Insertion, Operation::Deletion] {
            let edge = Edge::new_with_ids(0, 3);
            for e in [edge, edge.reversed()] {
                check(&links, e, &expected, workers, op);
            }
        }
    }
}

#[test]
fn block_closing_a_path_excludes_constant_attachment_contributions() {
    // Adding 0-2 bypasses 1 for both choices on the left and three on
    // the right. The attached leaf 5 at 1 makes no additional change.
    let links = [(0, 1), (1, 2), (0, 3), (2, 4), (1, 5), (4, 6)];
    let delta = [0., -6., 0., 0., 0., 0., 0.];
    for op in [Operation::Insertion, Operation::Deletion] {
        check(&links, Edge::new_with_ids(2, 0), &delta, 1, op);
    }
}

#[test]
fn block_shortcut_survives_overflow_in_only_one_topology() {
    // Single endpoints, 1025 layers of two vertices, fully joined
    // consecutive layers. There are 2^1025 endpoint paths before the edit.
    // The shortcut makes an odd cycle of layers, with no half-way ties.
    const RANKS: usize = 1027;
    let sink = 2 * (RANKS - 2) + 1;
    let layer = |i| {
        if i == 0 {
            0..1
        } else if i == RANKS - 1 {
            sink..sink + 1
        } else {
            2 * i - 1..2 * i + 1
        }
    };
    let mut links = Vec::new();
    for i in 1..RANKS {
        for u in layer(i - 1) {
            for v in layer(i) {
                links.push((u, v));
            }
        }
    }
    // Count changed paths by interval, independently of any BFS. A pair
    // taking the shortcut loses the inner ranks and gains the outer ones.
    // Same-rank ties are unchanged.
    let mut diff = vec![0i64; RANKS + 1];
    for i in 0..RANKS {
        for j in i + RANKS / 2 + 1..RANKS {
            let pairs = (layer(i).len() * layer(j).len()) as i64;
            diff[0] += pairs;
            diff[i] -= pairs;
            diff[i + 1] -= pairs;
            diff[j] += pairs;
            diff[j + 1] += pairs;
            diff[RANKS] -= pairs;
        }
    }
    let mut expected = vec![0.0; sink + 1];
    let mut total = 0;
    for (i, &d) in diff[..RANKS].iter().enumerate() {
        total += d;
        expected[layer(i)].fill(total as f64 / layer(i).len() as f64);
    }
    let edge = Edge::new_with_ids(0, sink);
    check(&links, edge, &expected, 1, Operation::Insertion);
    check(&links, edge.reversed(), &expected, 3, Operation::Deletion);
}
