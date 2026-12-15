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

    struct Rows(&'static [(usize, &'static [usize])]);

    impl MappedNodes for Rows {
        fn mapped_nodes(&self) -> Vec<NodeId> {
            self.0.iter().map(|&(id, _)| NodeId::from(id)).collect()
        }
    }

    impl GetNeighborsForNode for Rows {
        fn neighbors(&self, node: NodeId) -> Neighbors {
            let &(_, row) = self
                .0
                .iter()
                .find(|&&(id, _)| id == node.val())
                .unwrap();
            row.iter().copied().map(NodeId::from).collect()
        }
    }

    fn assert_scores(scores: &BetweennessScores, expected: &[(usize, f64)]) {
        assert_eq!(scores.len(), expected.len());
        for &(id, value) in expected {
            let node = NodeId::from(id);
            assert!(scores.contains_node(node), "missing node {id}");
            assert_eq!(scores.score_for_node(node), value, "node {id}");
        }
    }

    #[test]
    fn shuffled_sparse_components_replace_dense_scores_and_switch_back() {
        // Two paths (93--7--4096--1--80 and 800--44--102) plus an isolate.
        // Each internal vertex separates left_count * right_count pairs.
        let graph = Rows(&[
            (44, &[800, 102]),
            (93, &[7]),
            (99, &[]),
            (1, &[4096, 80]),
            (800, &[44]),
            (4096, &[7, 1]),
            (80, &[1]),
            (102, &[44]),
            (7, &[93, 4096]),
        ]);
        let mut scores = BetweennessScores::new(4, "previous dense scores");
        scores.set_score_for_node(NodeId::from(1), 99.0);
        parallel_brandes(&graph, &mut scores).unwrap();
        assert_scores(
            &scores,
            &[
                (93, 0.0),
                (7, 3.0),
                (4096, 4.0),
                (1, 3.0),
                (80, 0.0),
                (800, 0.0),
                (44, 1.0),
                (102, 0.0),
                (99, 0.0),
            ],
        );

        parallel_brandes(&Cycle, &mut scores).unwrap();
        assert_scores(&scores, &[(0, 0.5), (1, 0.5), (2, 0.5), (3, 0.5)]);
    }

    #[test]
    fn unknown_neighbor_preserves_existing_sparse_scores() {
        let graph = Rows(&[(70, &[5, 901]), (5, &[70])]);
        let mut scores = BetweennessScores::empty_mapped("previous sparse scores");
        scores.set_score_for_node(NodeId::from(5), 12.0);
        scores.set_score_for_node(NodeId::from(200), 1.5);
        assert!(matches!(
            parallel_brandes(&graph, &mut scores),
            Err(BCError::NoKey { key: 901 })
        ));
        assert_scores(&scores, &[(5, 12.0), (200, 1.5)]);
    }
}
