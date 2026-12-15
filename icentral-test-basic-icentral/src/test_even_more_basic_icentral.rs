// ---------------- [ File: icentral-test-basic-icentral/src/test_even_more_basic_icentral.rs ]
crate::ix!();

#[test]
fn deleting_an_edge_of_a_cycle_preserves_half_unit_dependencies(
) -> Result<(), icentral_errors::BetweennessCentralityError> {
    use icentral_alg::icentral;
    use icentral_component::Component;
    use icentral_edge::Edge;
    use icentral_edges::InsertEdge;
    use icentral_graph::Graph;
    use icentral_graph_hash::GraphHash;
    use icentral_nodeid::NodeId;
    use icentral_operation::Operation;
    use icentral_scores::BetweennessScores;
    use renew_traits::CreateNamedEmpty;
    use std::sync::{Arc, Mutex};

    let mut graph = Graph::<GraphHash>::empty("four-vertex cycle");
    for (u, v) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
        graph.insert_edge(&Edge::new_with_ids(u, v))?;
    }
    let component = Component::new_from_graph_ref(&graph, "whole graph");
    let mut delta = BetweennessScores::new(4, "deletion deltas");
    icentral(
        1,
        &mut delta,
        Arc::new(Mutex::new(component)),
        Edge::new_with_ids(0, 3),
        Some(Operation::Deletion),
    )?;

    let actual = [0, 1, 2, 3].map(|i| delta.score_for_node(NodeId::from(i)));
    assert_eq!(actual, [-0.5, 1.5, 1.5, -0.5]);
    Ok(())
}
