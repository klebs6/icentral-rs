use icentral_bridge_edges::FindBridgeEdges;
use icentral_edge::Edge;
use icentral_edges::InsertEdge;
use icentral_graph::Graph;
use icentral_graph_hash::GraphHash;
use renew_traits::{CreateNamedEmpty, InitWithSize};

fn components(node_count: usize, edges: &[(usize, usize)]) -> usize {
    let mut seen = vec![false; node_count];
    let mut components = 0;
    for root in 0..node_count {
        if seen[root] {
            continue;
        }
        components += 1;
        let mut to_visit = vec![root];
        seen[root] = true;
        while let Some(node) = to_visit.pop() {
            for &(left, right) in edges {
                let other = if node == left {
                    right
                } else if node == right {
                    left
                } else {
                    continue;
                };
                if !seen[other] {
                    seen[other] = true;
                    to_visit.push(other);
                }
            }
        }
    }
    components
}

#[test]
fn bridge_edges_match_edge_removal_on_every_five_vertex_graph() {
    const N: usize = 5;
    let candidates: Vec<_> = (0..N)
        .flat_map(|a| (a + 1..N).map(move |b| (a, b)))
        .collect();
    for mask in 0..(1 << candidates.len()) {
        let edges: Vec<_> = candidates
            .iter()
            .enumerate()
            .filter_map(|(i, &edge)| (mask & (1 << i) != 0).then_some(edge))
            .collect();
        let mut graph = Graph::<GraphHash>::empty("bridge oracle");
        graph.init_size(N);
        for &(a, b) in &edges {
            graph.insert_edge(&Edge::new_with_ids(b, a)).unwrap();
        }
        let baseline = components(N, &edges);
        let expected: Vec<_> = edges
            .iter()
            .filter(|&&edge| {
                let remaining: Vec<_> = edges
                    .iter()
                    .copied()
                    .filter(|&other| other != edge)
                    .collect();
                components(N, &remaining) > baseline
            })
            .copied()
            .collect();
        let mut actual: Vec<_> = graph
            .find_bridge_edges::<GraphHash>()
            .into_iter()
            .map(|edge| {
                let a = edge.src.val();
                let b = edge.dst.val();
                (a.min(b), a.max(b))
            })
            .collect();
        actual.sort_unstable();
        assert_eq!(actual, expected, "edge mask {mask}");
    }
}

#[test]
fn explicit_sparse_roots_find_bridges_in_disconnected_components() {
    use icentral_bridge_edges::find_bridge_edges_from_roots;
    use icentral_nodeid::NodeId;

    let mut graph = GraphHash::empty("sparse detached components");
    for (a, b) in [(70, 30), (30, 25), (40, 18), (50, 40), (18, 50)] {
        graph.insert_edge(&Edge::new_with_ids(a, b)).unwrap();
    }

    let mut actual: Vec<_> = find_bridge_edges_from_roots(&graph, graph.nodeid_range())
        .into_iter()
        .map(|edge| {
            let a = edge.src.val();
            let b = edge.dst.val();
            (a.min(b), a.max(b))
        })
        .collect();
    actual.sort_unstable();
    assert_eq!(actual, [(25, 30), (30, 70)]);

    assert!(find_bridge_edges_from_roots(&graph, [NodeId::from(18usize)]).is_empty());
}
