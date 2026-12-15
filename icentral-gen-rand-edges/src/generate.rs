// ---------------- [ File: icentral-gen-rand-edges/src/generate.rs ]
crate::ix!();

fn ordered_edge(a: NodeId, b: NodeId) -> Edge {
    Edge::new(a.min(b), a.max(b))
}

fn unavailable_insertion_edges(requested: usize) -> BetweennessCentralityError {
    BetweennessCentralityError::DataMismatch {
        msg: format!("fewer than {requested} distinct insertion edges are available"),
    }
}

/// Sample distinct nonedges in a graph whose vertex IDs run from zero to
/// `num_nodes() - 1`. Report exhaustion if the requested sample is too large.
pub fn gen_rand_edges<G: NumNodes + HasEdge>(
    rng: &mut WyRand,
    num_edges: usize,
    graph: &G,
) -> Result<Vec<Edge>, BetweennessCentralityError> {
    sample_missing_edges(rng, num_edges, graph, graph.num_nodes(), NodeId::from)
}

/// Sample distinct nonedges among the supplied vertex IDs.
pub fn gen_rand_edges_for_nodes<G: HasEdge>(
    rng: &mut WyRand,
    num_edges: usize,
    graph: &G,
    nodes: &[NodeId],
) -> Result<Vec<Edge>, BetweennessCentralityError> {
    let mut nodes = nodes.to_vec();
    nodes.sort_unstable();
    nodes.dedup();
    sample_missing_edges(rng, num_edges, graph, nodes.len(), |i| nodes[i])
}

fn sample_missing_edges<G: HasEdge>(
    rng: &mut WyRand,
    num_edges: usize,
    graph: &G,
    num_nodes: usize,
    node: impl Fn(usize) -> NodeId,
) -> Result<Vec<Edge>, BetweennessCentralityError> {
    if num_edges == 0 {
        return Ok(Vec::new());
    }

    let num_pairs = num_nodes as u128 * num_nodes.saturating_sub(1) as u128 / 2;
    if num_edges as u128 > num_pairs {
        return Err(unavailable_insertion_edges(num_edges));
    }

    let mut selected = HashSet::new();
    let mut result = Vec::new();
    let missing = |edge: &Edge| !graph.has_edge(edge) && !graph.has_edge(&edge.reversed());

    // Rejection sampling avoids enumerating the vertex pairs on sparse graphs.
    // A finite retry budget switches dense graphs to sampling from the remainder.
    let mut misses = 0;
    while result.len() < num_edges && misses < 32 {
        let a = rng.generate_range(0..num_nodes);
        let b = rng.generate_range(0..num_nodes - 1);
        let b = if b >= a { b + 1 } else { b };
        let edge = ordered_edge(node(a), node(b));
        if missing(&edge) && selected.insert(edge) {
            result.push(edge);
            misses = 0;
        } else {
            misses += 1;
        }
    }

    let remaining = num_edges - result.len();
    if remaining == 0 {
        return Ok(result);
    }

    let mut reservoir = Vec::new();
    let mut candidates = 0;
    for i in 0..num_nodes {
        for j in i + 1..num_nodes {
            let edge = ordered_edge(node(i), node(j));
            if missing(&edge) && !selected.contains(&edge) {
                candidates += 1;
                if reservoir.len() < remaining {
                    reservoir.push(edge);
                } else {
                    let slot = rng.generate_range(0..candidates);
                    if slot < remaining {
                        reservoir[slot] = edge;
                    }
                }
            }
        }
    }
    if reservoir.len() < remaining {
        return Err(unavailable_insertion_edges(num_edges));
    }
    rng.shuffle(&mut reservoir);
    result.extend(reservoir);
    Ok(result)
}

/// Sample distinct nonbridge deletions. Exhausting the candidate set returns
/// all available edges.
pub fn gen_rand_edges_deletions<
    G: FindBridgeEdges + NumEdges + GetEdges,
    GH: BccGraphHashInterface,
>(
    num_edges: usize,
    graph: &mut G,
) -> Vec<Edge> {
    gen_rand_edges_deletions_with_rng::<G, GH>(&mut WyRand::default(), num_edges, graph)
}

/// Use the caller's RNG so independent workers can reproduce the same sample.
pub fn gen_rand_edges_deletions_with_rng<
    G: FindBridgeEdges + NumEdges + GetEdges,
    GH: BccGraphHashInterface,
>(
    rng: &mut WyRand,
    num_edges: usize,
    graph: &mut G,
) -> Vec<Edge> {
    if num_edges == 0 {
        return Vec::new();
    }

    let bridges: HashSet<_> = graph
        .find_bridge_edges::<GH>()
        .into_iter()
        .map(|edge| ordered_edge(edge.src, edge.dst))
        .collect();

    let mut candidates: Vec<_> = graph
        .edges()
        .iter()
        .filter(|edge| edge.src != edge.dst)
        .map(|edge| ordered_edge(edge.src, edge.dst))
        .filter(|edge| !bridges.contains(edge))
        .collect();
    candidates.sort_unstable();
    candidates.dedup();
    rng.shuffle(&mut candidates);
    candidates.truncate(num_edges);
    candidates
}

#[cfg(test)]
mod tests {
    use super::*;
    use icentral_graph::Graph;
    use icentral_graph_hash::GraphHash;
    use icentral_graph_interface::InsertNode;
    use renew_traits::CreateNamedEmpty;

    #[test]
    fn insertion_samples_canonical_distinct_nonedges_and_reports_exhaustion() {
        let mut graph = GraphHash::empty("three-vertex graph");
        for index in 0..3 {
            graph.insert_node(NodeId::from(index));
        }
        graph.insert_edge(&Edge::new_with_ids(1, 0)).unwrap();
        let mut rng = WyRand::new_seed(42);
        let mut sampled = gen_rand_edges(&mut rng, 2, &graph).unwrap();
        sampled.sort_unstable();
        assert_eq!(
            sampled,
            [Edge::new_with_ids(0, 2), Edge::new_with_ids(1, 2)]
        );
        assert!(gen_rand_edges(&mut rng, 3, &graph).is_err());
        let empty = GraphHash::empty("empty");
        assert!(gen_rand_edges(&mut rng, 0, &empty).unwrap().is_empty());
        assert!(gen_rand_edges(&mut rng, 1, &empty).is_err());
    }

    #[test]
    fn explicit_vertex_ids_include_sparse_nodes_without_duplicates() {
        let mut graph = GraphHash::empty("sparse ids");
        graph.insert_edge(&Edge::new_with_ids(30, 10)).unwrap();
        let mut rng = WyRand::new_seed(17);
        let nodes = [30, 10, 20, 20].map(NodeId::from);
        let mut sampled = gen_rand_edges_for_nodes(&mut rng, 2, &graph, &nodes).unwrap();
        sampled.sort_unstable();
        assert_eq!(
            sampled,
            [Edge::new_with_ids(10, 20), Edge::new_with_ids(20, 30)]
        );
    }

    #[test]
    fn deletion_sampling_leaves_bridges_and_terminates_when_exhausted() {
        let mut graph = Graph::<GraphHash>::empty("triangle with one bridge");
        for (u, v) in [(0, 1), (1, 2), (2, 0), (2, 3)] {
            graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
        }
        let mut sampled = gen_rand_edges_deletions::<_, GraphHash>(8, &mut graph);
        sampled.sort_unstable();
        assert_eq!(
            sampled,
            [
                Edge::new_with_ids(0, 1),
                Edge::new_with_ids(0, 2),
                Edge::new_with_ids(1, 2)
            ]
        );
        let mut tree = Graph::<GraphHash>::empty("path");
        tree.insert_edge(&Edge::new_with_ids(0, 1)).unwrap();
        tree.insert_edge(&Edge::new_with_ids(1, 2)).unwrap();
        assert!(gen_rand_edges_deletions::<_, GraphHash>(1, &mut tree).is_empty());
    }
}
