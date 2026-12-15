#[path = "../examples/bcc_wrapper_probe.rs"]
mod probe;

use icentral_operation::Operation;

#[test]
fn production_wrapper_matches_all_small_connected_edits() {
    probe::verify_matrix();
}

#[test]
fn bridge_edits_preserve_whole_graph_scores() {
    probe::verify_case(4, &[(0, 1), (2, 3)], (1, 2), Operation::Insertion);
    probe::verify_case(4, &[(0, 1), (1, 2), (2, 3)], (1, 2), Operation::Deletion);
}

#[test]
fn invalid_edits_leave_scores_and_topology_intact() {
    use icentral_component::CompType;
    use icentral_edge::Edge;
    use icentral_edges::{GetEdges, InsertEdge};
    use icentral_graph::Graph;
    use icentral_graph_hash::GraphHash;
    use icentral_nodeid::NodeId;
    use icentral_operation_update::update_bc;
    use icentral_scores::BetweennessScores;
    use renew_traits::CreateNamedEmpty;

    let mut graph = Graph::<GraphHash>::empty("invalid edits");
    for id in [0, 1, 2].map(NodeId::from) {
        graph.set_neighbors(id, Vec::new());
    }
    graph.insert_edge(&Edge::new_with_ids(0, 1)).unwrap();
    graph.insert_edge(&Edge::new_with_ids(1, 2)).unwrap();
    let mut scores = BetweennessScores::new_from_nodeids([0, 1, 3].map(NodeId::from).to_vec(), "mismatched IDs");
    let one = NodeId::from(1);
    scores.set_score_for_node(one, 1.0);

    for (u, v, op) in [(0, 2, Operation::Insertion), (1, 0, Operation::Insertion),
        (0, 2, Operation::Deletion), (0, 4, Operation::Insertion), (0, 0, Operation::Insertion)] {
        let result = update_bc(&mut scores, &mut graph, CompType::BiconnectedComponent,
            Edge::new_with_ids(u, v), Some(1), Some(op));
        assert!(result.is_err(), "{op:?} {u}-{v} must fail");
        assert_eq!(graph.edges().len(), 2);
        assert!(graph.edges().connects(NodeId::from(0), one));
        assert!(graph.edges().connects(one, NodeId::from(2)));
        assert_eq!(scores.score_for_node(one), 1.0);
    }
}
