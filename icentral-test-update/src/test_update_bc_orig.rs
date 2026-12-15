// ---------------- [ File: icentral-test-update/src/test_update_bc_orig.rs ]
crate::ix!();

#[test]
fn biconnected_update_writes_back_to_original_vertex_ids(
) -> Result<(), icentral_errors::BetweennessCentralityError> {
    use icentral_component::CompType;
    use icentral_edge::Edge;
    use icentral_edges::InsertEdge;
    use icentral_graph::Graph;
    use icentral_graph_hash::GraphHash;
    use icentral_nodeid::NodeId;
    use icentral_operation::Operation;
    use icentral_operation_update::update_bc;
    use icentral_scores::BetweennessScores;
    use renew_traits::CreateNamedEmpty;

    let mut graph = Graph::<GraphHash>::empty("path with two outside branches");
    let mut scores = BetweennessScores::new(5, "initial path scores");
    for (u, v) in [(0, 1), (1, 2), (2, 3), (3, 4)] {
        graph.insert_edge(&Edge::new_with_ids(u, v))?;
    }
    for (i, score) in [0.0, 3.0, 4.0, 3.0, 0.0].into_iter().enumerate() {
        scores.set_score_for_node(NodeId::from(i), score);
    }

    update_bc(
        &mut scores,
        &mut graph,
        CompType::BiconnectedComponent,
        Edge::new_with_ids(1, 3),
        Some(1),
        Some(Operation::Insertion),
    )?;

    assert_eq!(
        [0, 1, 2, 3, 4].map(|i| scores.score_for_node(NodeId::from(i))),
        [0.0, 3.0, 0.0, 3.0, 0.0]
    );
    Ok(())
}
