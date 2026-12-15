// ---------------- [ File: icentral-parallel-brandes/src/parallel_brandes.rs ]
crate::ix!();

/// Compute unordered-pair betweenness, using the available local workers.
pub fn parallel_brandes<G>(
    graph: &G,
    scores: &mut BetweennessScores,
) -> Result<(), BetweennessCentralityError>
where
    G: MappedNodes + GetNeighborsForNode,
{
    let topology = BrandesGraph::new(graph, graph.mapped_nodes())?;
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let values = topology.scores(workers)?;
    if topology
        .nodes()
        .iter()
        .enumerate()
        .all(|(i, node)| node.val() == i)
    {
        scores.clear();
        scores.reinit(values.len());
    } else {
        *scores =
            BetweennessScores::new_from_nodeids(topology.nodes().to_vec(), "parallel Brandes");
    }
    for (&node, score) in topology.nodes().iter().zip(values) {
        scores.set_score_for_node(node, score);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Cycle;

    impl MappedNodes for Cycle {
        fn mapped_nodes(&self) -> Vec<NodeId> {
            (0..4).map(NodeId::from).collect()
        }
    }

    impl GetNeighborsForNode for Cycle {
        fn neighbors(&self, node: NodeId) -> Neighbors {
            [(node.val() + 1) % 4, (node.val() + 3) % 4]
                .map(NodeId::from)
                .to_vec()
        }
    }

    #[test]
    fn replaces_existing_scores_and_splits_equal_routes() {
        let mut scores = BetweennessScores::new(7, "old scores");
        scores.set_score_for_node(NodeId::zero(), 9.0);
        parallel_brandes(&Cycle, &mut scores).unwrap();
        assert_eq!(scores.len(), 4);
        for node in Cycle.mapped_nodes() {
            assert_eq!(scores.score_for_node(node), 0.5);
        }
    }
}
