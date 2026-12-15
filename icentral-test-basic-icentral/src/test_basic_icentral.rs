// ---------------- [ File: icentral-test-basic-icentral/src/test_basic_icentral.rs ]
crate::ix!();

pub const USE_ERDOS: bool = false;

#[test]
fn inserting_a_triangle_edge_updates_only_the_middle_vertex(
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

    let mut graph = Graph::<GraphHash>::empty("four-vertex path");
    for (u, v) in [(0, 1), (1, 2), (2, 3)] {
        graph.insert_edge(&Edge::new_with_ids(u, v))?;
    }
    let component = Component::new_from_graph_ref(&graph, "whole graph");
    let mut delta = BetweennessScores::new(4, "insertion deltas");
    icentral(
        1,
        &mut delta,
        Arc::new(Mutex::new(component)),
        Edge::new_with_ids(0, 2),
        Some(Operation::Insertion),
    )?;

    let actual = [0, 1, 2, 3].map(|i| delta.score_for_node(NodeId::from(i)));
    assert_eq!(actual, [0.0, -2.0, 0.0, 0.0]);
    Ok(())
}
