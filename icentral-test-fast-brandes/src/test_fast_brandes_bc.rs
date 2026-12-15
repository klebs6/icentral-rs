// ---------------- [ File: icentral-test-fast-brandes/src/test_fast_brandes_bc.rs ]
crate::ix!();

#[test]
fn fast_brandes_splits_cycle_ties_and_includes_isolated_vertices(
) -> Result<(), icentral_errors::BetweennessCentralityError> {
    use icentral_edge::Edge;
    use icentral_edges::InsertEdge;
    use icentral_fast_brandes::fast_brandes_bc;
    use icentral_graph::Graph;
    use icentral_graph_hash::GraphHash;
    use icentral_nodeid::NodeId;
    use renew_traits::CreateNamedEmpty;

    let mut graph = Graph::<GraphHash>::empty("cycle and isolate");
    for (u, v) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
        graph.insert_edge(&Edge::new_with_ids(u, v))?;
    }
    graph.set_neighbors(NodeId::from(4), vec![]);
    let scores = fast_brandes_bc(&graph)?;

    let actual = [0, 1, 2, 3, 4].map(|i| scores.score_for_node(NodeId::from(i)));
    assert_eq!(actual, [0.5, 0.5, 0.5, 0.5, 0.0]);
    Ok(())
}
