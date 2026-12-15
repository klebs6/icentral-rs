use icentral_delta::BiconnectedComponentsDelta;
use icentral_edge::Edge;
use icentral_edges::InsertEdge;
use icentral_graph_hash::GraphHash;
use icentral_nodeid::NodeId;
use icentral_scores::BetweennessScores;
use renew_traits::CreateNamedEmpty;
use std::collections::VecDeque;

type Pair = (usize, usize);

// Enumerate complete shortest paths independently of the production parent
// maps, path counts and reverse traversal. Each orientation contributes half.
fn reference(n: usize, edges: &[Pair], source: usize) -> (Vec<usize>, Vec<f64>) {
    let mut distance = vec![usize::MAX; n];
    let mut paths = vec![vec![]; n];
    distance[source] = 0;
    let mut queue = VecDeque::from([vec![source]]);
    while let Some(path) = queue.pop_front() {
        let v = *path.last().unwrap();
        for &(a, b) in edges {
            let w = if v == a {
                b
            } else if v == b {
                a
            } else {
                continue;
            };
            if path.len() <= distance[w] {
                distance[w] = path.len();
                let mut extended = path.clone();
                extended.push(w);
                queue.push_back(extended);
            }
        }
        if v != source {
            paths[v].push(path);
        }
    }
    let mut scores = vec![0.0; n];
    for routes in paths {
        for path in &routes {
            for &v in &path[1..path.len() - 1] {
                scores[v] += 0.5 / routes.len() as f64;
            }
        }
    }
    (distance, scores)
}

#[test]
fn single_source_iterations_match_all_connected_five_vertex_insertions() {
    let nodes = [31, 7, 53, 2, 19].map(NodeId::from);
    let n = nodes.len();
    let pairs: Vec<_> = (0..n)
        .flat_map(|u| (u + 1..n).map(move |v| (u, v)))
        .collect();
    let mut checked = [0; 3];
    for mask in 0..1usize << pairs.len() {
        let mut edges: Vec<_> = pairs
            .iter()
            .enumerate()
            .filter_map(|(i, &pair)| (mask & (1 << i) != 0).then_some(pair))
            .collect();
        if reference(n, &edges, 0).0.contains(&usize::MAX) {
            continue;
        }

        // Reuse the fast graph across sources and edits, so stale scratch
        // state is observable. Only the inputs to iteration use local IDs.
        let mut block = BiconnectedComponentsDelta::<GraphHash>::empty("original");
        for &(u, v) in &edges {
            block
                .bcc_subgraph_mut()
                .insert_edge(&Edge::new(nodes[u], nodes[v]))
                .unwrap();
        }
        block.bcc_fast_subgraph_reset_with_graphhash();
        let local = nodes.map(|id| block.bcc_fast_subgraph_label_map_outin(id));
        for s in 0..n {
            let (dist, before) = reference(n, &edges, s);
            for &(a, b) in &pairs {
                if edges.contains(&(a, b)) {
                    continue;
                }
                edges.push((a, b));
                let (_, after) = reference(n, &edges, s);
                edges.pop();

                let mut scores = BetweennessScores::new_from_nodeids(nodes.to_vec(), "delta");
                block
                    .iteration(
                        local[s],
                        local[a],
                        local[b],
                        dist[a] as f64,
                        dist[b] as f64,
                        &mut scores,
                    )
                    .unwrap();
                for (v, &id) in nodes.iter().enumerate() {
                    let actual = scores.score_for_node(id);
                    let expected = after[v] - before[v];
                    assert!(
                        (actual - expected).abs() < 1e-12,
                        "graph {edges:?}, insert ({a}, {b}), source {s}, vertex {v}, \
                         got {actual}, expected {expected}"
                    );
                }
                checked[dist[a].abs_diff(dist[b]).min(2)] += 1;
            }
        }
    }
    assert_eq!(checked, [4380, 3360, 7960], "D0, D1, D2");
}

#[test]
fn shortcut_between_two_diamonds_matches_explicit_external_paths() {
    // Source 0 has two routes to 3. After 3--6, all four routes through
    // the second diamond must reach 10, including paths to external leaves.
    let mut edges = vec![
        (0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (4, 5), (5, 6),
        (6, 7), (6, 8), (7, 9), (8, 9), (9, 10),
    ];
    let mut block = BiconnectedComponentsDelta::<GraphHash>::empty("diamonds");
    for &(u, v) in &edges {
        block
            .bcc_subgraph_mut()
            .insert_edge(&Edge::new_with_ids(u, v))
            .unwrap();
    }
    block.bcc_fast_subgraph_reset_with_graphhash();
    let local = std::array::from_fn::<_, 11, _>(|v| {
        block.bcc_fast_subgraph_label_map_outin(NodeId::from(v))
    });
    block.map_delta_articulation_point(local[0], &vec![1, 1]);
    block.map_delta_articulation_point(local[10], &vec![1]);

    // The oracle includes the three leaves explicitly and scores each
    // orientation. Production represents the leaves by attachment sizes.
    edges.extend([(0, 11), (0, 12), (10, 13)]);
    let mut updated = edges.clone();
    updated.push((3, 6));
    let mut scores = BetweennessScores::new(11, "delta");
    let mut expected = [0.0; 11];
    for s in 0..14 {
        let (dist, before) = reference(14, &edges, s);
        let (_, after) = reference(14, &updated, s);
        for v in 0..11 {
            expected[v] += after[v] - before[v];
        }
        if s < local.len() {
            block
                .iteration(
                    local[s],
                    local[3],
                    local[6],
                    dist[3] as f64,
                    dist[6] as f64,
                    &mut scores,
                )
                .unwrap();
        }
    }
    for (v, delta) in expected.into_iter().enumerate() {
        let actual = scores.score_for_node(NodeId::from(v));
        assert!((actual - delta).abs() < 1e-12, "vertex {v}, got {actual}, expected {delta}");
    }
}
