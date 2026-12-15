// ---------------- [ File: icentral-fast-brandes/src/fast_brandes.rs ]
crate::ix!();

/// Compute unordered-pair betweenness for an unweighted, undirected graph.
pub fn fast_brandes_bc<G>(graph: &G) -> Result<BetweennessScores, BetweennessCentralityError>
where
    G: CreateScoresVector + MappedNodes + GetNeighborsForNode,
{
    let topology = BrandesGraph::new(graph, graph.mapped_nodes())?;
    let mut scores = graph.create_scores_vector();
    if scores.len() != topology.nodes().len()
        || topology.nodes().iter().any(|&node| !scores.contains_node(node))
    {
        scores = BetweennessScores::new_from_nodeids(topology.nodes().to_vec(), "fast Brandes");
    }
    for (&node, score) in topology.nodes().iter().zip(topology.scores(1)?) {
        scores.set_score_for_node(node, score);
    }
    Ok(scores)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Path;

    impl MappedNodes for Path {
        fn mapped_nodes(&self) -> Vec<NodeId> {
            [100, 7, 42].map(NodeId::from).to_vec()
        }
    }

    impl GetNeighborsForNode for Path {
        fn neighbors(&self, node: NodeId) -> Neighbors {
            match node.val() {
                42 => [7, 100].map(NodeId::from).to_vec(),
                7 | 100 => vec![NodeId::from(42)],
                _ => Vec::new(),
            }
        }
    }

    impl CreateScoresVector for Path {
        fn create_scores_vector(&self) -> BetweennessScores {
            // A generic caller may provide a dense buffer for sparse IDs.
            BetweennessScores::new(3, "sparse path")
        }
    }

    #[test]
    fn sparse_path_retains_original_ids_and_counts_unordered_pairs() {
        let scores = fast_brandes_bc(&Path).unwrap();
        assert_eq!(scores.len(), 3);
        assert_eq!(scores.score_for_node(NodeId::from(42)), 1.0);
        assert_eq!(scores.score_for_node(NodeId::from(7)), 0.0);
        assert_eq!(scores.score_for_node(NodeId::from(100)), 0.0);
    }
}
