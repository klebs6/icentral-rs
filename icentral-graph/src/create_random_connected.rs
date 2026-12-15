// ---------------- [ File: icentral-graph/src/create_random_connected.rs ]
crate::ix!();
use rand::Rng;

impl<GH> CreateRandomConnected for Graph<GH> {
    fn random_connected(n_vertices: usize, n_edges: usize) -> Self {
        let all_edges = n_vertices.checked_mul(n_vertices.saturating_sub(1))
            .expect("vertex count exceeds the representable edge count") / 2;
        let tree_edges = n_vertices.saturating_sub(1);
        assert!((tree_edges..=all_edges).contains(&n_edges),
            "{n_vertices} vertices cannot form a connected simple graph with {n_edges} edges");

        let mut graph = Graph::empty(&format!("random_graph_{n_vertices}_{n_edges}"));
        graph.init_size(n_vertices);
        let mut rng = rand::thread_rng();
        let mut order: Vec<_> = (0..n_vertices).collect();
        order.shuffle(&mut rng);

        let mut tree = HashSet::with_capacity(tree_edges);
        for index in 1..order.len() {
            let parent = rng.gen_range(0..index);
            let (u, v) = (order[parent], order[index]);
            tree.insert((u.min(v), u.max(v)));
            graph.insert_edge(&Edge::new_with_ids(u, v)).expect("generated tree edge");
        }

        let extra_edges = n_edges - tree_edges;
        let omitted_edges = all_edges - n_edges;
        let sample_size = extra_edges.min(omitted_edges);
        let mut sampled = HashSet::with_capacity(sample_size);
        while sampled.len() < sample_size {
            let (u, v) = (rng.gen_range(0..n_vertices), rng.gen_range(0..n_vertices));
            let pair = (u.min(v), u.max(v));
            if u != v && !tree.contains(&pair) {
                sampled.insert(pair);
            }
        }

        if extra_edges <= omitted_edges {
            for (u, v) in sampled {
                graph.insert_edge(&Edge::new_with_ids(u, v)).expect("generated non-tree edge");
            }
        } else {
            for u in 0..n_vertices {
                for v in (u + 1)..n_vertices {
                    if !tree.contains(&(u, v)) && !sampled.contains(&(u, v)) {
                        graph.insert_edge(&Edge::new_with_ids(u, v)).expect("generated non-tree edge");
                    }
                }
            }
        }
        graph
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generator_preserves_exact_cardinality_and_connectedness() {
        for (nodes, edges) in [(0, 0), (1, 0), (12, 11), (12, 26), (12, 65), (12, 66)] {
            let graph = Graph::<()>::random_connected(nodes, edges);
            assert_eq!(graph.num_nodes(), nodes);
            assert_eq!(graph.num_edges(), edges);
            assert!(graph.edges().iter().all(|edge| edge.src != edge.dst));
            if nodes > 0 {
                let mut pending = vec![NodeId::from(0)];
                let mut visited = HashSet::new();
                while let Some(node) = pending.pop() {
                    if visited.insert(node) {
                        pending.extend(graph.nodes_map.neighbors(node));
                    }
                }
                assert_eq!(visited.len(), nodes);
            }
        }
    }
}
