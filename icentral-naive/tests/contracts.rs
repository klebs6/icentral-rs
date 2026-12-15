use icentral_graph::Graph;
use icentral_graph_hash::GraphHash;
use icentral_graph_interface::ConnectNodeIds;
use icentral_naive::naive_betweenness_centrality;
use icentral_nodeid::NodeId;
use renew_traits::{CreateNamedEmpty, InitWithSize};
use std::sync::{Arc, Mutex};

fn scores(n: usize, edges: &[(usize, usize)]) -> Vec<f64> {
    let mut graph = Graph::<GraphHash>::empty("test graph");
    graph.init_size(n);
    for &(src, dst) in edges {
        graph
            .connect_nodeids(NodeId::from(src), NodeId::from(dst))
            .unwrap();
    }
    let scores = naive_betweenness_centrality(Arc::new(Mutex::new(graph))).unwrap();
    (0..n)
        .map(|index| scores.score_for_node(NodeId::from(index)))
        .collect()
}

#[test]
fn splits_credit_evenly_among_tied_shortest_paths() {
    assert_eq!(
        scores(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]),
        [0.5, 0.5, 0.5, 0.5]
    );
    assert_eq!(
        scores(5, &[(0, 1), (0, 2), (0, 3), (0, 4)]),
        [6.0, 0.0, 0.0, 0.0, 0.0]
    );
}

#[test]
fn disconnected_pairs_contribute_no_score() {
    assert_eq!(
        scores(7, &[(0, 1), (1, 2), (3, 4), (3, 5)]),
        [0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0]
    );
    assert_eq!(scores(4, &[]), [0.0; 4]);
    assert!(scores(0, &[]).is_empty());
}

#[test]
fn self_loops_leave_shortest_path_counts_unchanged() {
    assert_eq!(
        scores(4, &[(0, 0), (0, 1), (1, 1), (1, 2), (2, 3)]),
        [0.0, 2.0, 2.0, 0.0]
    );
}

#[test]
fn results_are_keyed_by_original_sparse_node_ids() {
    let mut graph = Graph::<GraphHash>::empty("sparse path");
    for (src, dst) in [(20, 400), (400, 900)] {
        graph
            .connect_nodeids(NodeId::from(src), NodeId::from(dst))
            .unwrap();
    }
    let scores = naive_betweenness_centrality(Arc::new(Mutex::new(graph))).unwrap();
    assert_eq!(scores.score_for_node(NodeId::from(20)), 0.0);
    assert_eq!(scores.score_for_node(NodeId::from(400)), 1.0);
    assert_eq!(scores.score_for_node(NodeId::from(900)), 0.0);
}

fn enumerated_scores(n: usize, edges: &[(usize, usize)]) -> Vec<f64> {
    use std::collections::VecDeque;

    let mut adjacency = vec![Vec::new(); n];
    for &(src, dst) in edges {
        adjacency[src].push(dst);
        adjacency[dst].push(src);
    }

    let mut scores = vec![0.0; n];
    for src in 0..n {
        for dst in src + 1..n {
            let mut shortest: Vec<Vec<usize>> = Vec::new();
            let mut queue = VecDeque::from([vec![src]]);
            while let Some(path) = queue.pop_front() {
                let vertex = *path.last().unwrap();
                if shortest
                    .first()
                    .is_some_and(|first| path.len() > first.len())
                {
                    break;
                }
                if vertex == dst {
                    shortest.push(path);
                    continue;
                }
                for &neighbor in &adjacency[vertex] {
                    if !path.contains(&neighbor) {
                        let mut next = path.clone();
                        next.push(neighbor);
                        queue.push_back(next);
                    }
                }
            }

            for path in &shortest {
                for &interior in &path[1..path.len() - 1] {
                    scores[interior] += 1.0 / shortest.len() as f64;
                }
            }
        }
    }
    scores
}

#[test]
fn shortest_path_multiplicity_can_exceed_machine_words() {
    // There are 2^66 shortest paths between the two singleton ends. Every
    // pair of consecutive layers is complete bipartite.
    let mut layers = vec![vec![0]];
    for i in 0..66 {
        layers.push(vec![2 * i + 1, 2 * i + 2]);
    }
    layers.push(vec![133]);
    let mut edges = Vec::new();
    for pair in layers.windows(2) {
        for &a in &pair[0] {
            for &b in &pair[1] {
                edges.push((a, b));
            }
        }
    }
    let actual = scores(134, &edges);
    for (i, layer) in layers.iter().enumerate() {
        // Paths crossing this layer split credit evenly. Two endpoints in
        // one adjacent layer can also use any neighbor as a middle vertex.
        let left: usize = layers[..i].iter().map(Vec::len).sum();
        let right: usize = layers[i + 1..].iter().map(Vec::len).sum();
        let mut expected = (left * right) as f64 / layer.len() as f64;
        for j in 1..layers.len() - 1 {
            if j.abs_diff(i) == 1 {
                expected += 1.0 / (layers[j - 1].len() + layers[j + 1].len()) as f64;
            }
        }
        for &v in layer {
            assert!((actual[v] - expected).abs() < 1e-9, "vertex {v}: {} vs {expected}", actual[v]);
        }
    }
}

#[test]
fn matches_explicit_shortest_route_enumeration_on_every_five_vertex_graph() {
    let n = 5;
    let possible_edges: Vec<_> = (0..n)
        .flat_map(|src| (src + 1..n).map(move |dst| (src, dst)))
        .collect();
    for mask in 0..(1 << possible_edges.len()) {
        let edges: Vec<_> = possible_edges
            .iter()
            .enumerate()
            .filter_map(|(index, &edge)| ((mask & (1 << index)) != 0).then_some(edge))
            .collect();
        let actual = scores(n, &edges);
        let expected = enumerated_scores(n, &edges);
        for (vertex, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
            assert!(
                (actual - expected).abs() < 1e-12,
                "edges {edges:?}, vertex {vertex}: got {actual}, expected {expected}"
            );
        }
    }
}
