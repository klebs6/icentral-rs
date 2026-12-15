// ---------------- [ File: icentral-test-brandes/src/test_brandes.rs ]
crate::ix!();

/// Estimate a complete Brandes traversal from the sources that fit the limits.
/// Time is checked between source traversals.
pub fn exp_brandes_p<GH>(
    graph: &Graph<GH>,
    num_iter: Option<usize>,
    max_time: Option<Duration>,
) -> Result<Duration, BetweennessCentralityError>
where
    Graph<GH>: MappedNodes + GetLimitedNodeIdRange,
{
    if num_iter == Some(0) || max_time == Some(Duration::ZERO) || graph.num_nodes() == 0 {
        return Ok(Duration::ZERO);
    }

    let start = Instant::now();
    let mut scores = BetweennessScores::new_from_graph_ref(graph, "Brandes benchmark");
    let mut completed = 0;
    for source in graph.limited_nodeid_range(num_iter) {
        if max_time.is_some_and(|limit| start.elapsed() >= limit) {
            break;
        }
        brandes_iter_hash_out(graph, source, &mut scores)?;
        completed += 1;
    }
    if completed == 0 {
        return Ok(Duration::ZERO);
    }

    let elapsed = start.elapsed();
    let estimate = elapsed.mul_f64(graph.num_nodes() as f64 / completed as f64);
    info!("Brandes source traversals={completed}, elapsed={elapsed:?}, estimate={estimate:?}");
    Ok(estimate)
}

pub fn exp_brandes_p_all_iterations<GH>(
    graph: &Graph<GH>,
) -> Result<Duration, BetweennessCentralityError>
where
    Graph<GH>: MappedNodes + GetLimitedNodeIdRange + NumNodes,
{
    exp_brandes_p(graph, None, None)
}

pub fn exp_brandes_p_bounded_iterations<GH>(
    graph: &Graph<GH>,
    num_iter: usize,
) -> Result<Duration, BetweennessCentralityError>
where
    Graph<GH>: MappedNodes + GetLimitedNodeIdRange + NumNodes,
{
    exp_brandes_p(graph, Some(num_iter), None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use icentral_edge::Edge;
    use icentral_edges::InsertEdge;
    use icentral_graph_hash::GraphHash;
    use renew_traits::CreateNamedEmpty;

    fn cycle() -> Graph<GraphHash> {
        let mut graph = Graph::empty("four-cycle");
        for (u, v) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
        }
        graph
    }

    #[test]
    fn mapped_brandes_scores_split_tied_shortest_paths() {
        let scores = brandes_bc_hash_out(&cycle(), None).unwrap();
        let actual = [0, 1, 2, 3].map(|i| scores.score_for_node(NodeId::from(i)));
        assert_eq!(actual, [0.5; 4]);
    }

    #[test]
    fn benchmark_respects_zero_source_and_time_budgets() {
        let graph = cycle();
        assert_eq!(
            exp_brandes_p(&graph, Some(0), None).unwrap(),
            Duration::ZERO
        );
        assert_eq!(
            exp_brandes_p(&graph, None, Some(Duration::ZERO)).unwrap(),
            Duration::ZERO
        );
        assert_eq!(
            exp_brandes_p_all_iterations(&Graph::<GraphHash>::empty("empty")).unwrap(),
            Duration::ZERO
        );
    }
}
