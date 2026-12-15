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

#[test]
fn a_missing_score_outside_the_edited_block_is_rejected_in_both_modes() {
    use icentral_component::CompType;
    use icentral_edge::Edge;
    use icentral_edges::{GetEdges, InsertEdge};
    use icentral_errors::BCError;
    use icentral_graph::Graph;
    use icentral_graph_hash::GraphHash;
    use icentral_nodeid::NodeId;
    use icentral_operation_update::update_bc;
    use icentral_scores::BetweennessScores;
    use renew_traits::CreateNamedEmpty;

    let ids = [0, 1, 2, 3].map(NodeId::from);
    let keys = [0, 1, 2, 4].map(NodeId::from);
    let edit = Edge::new_with_ids(0, 2);
    for op in [Operation::Insertion, Operation::Deletion] {
        let mut graph = Graph::<GraphHash>::empty("triangle with a tail");
        for v in 0..3 {
            graph.insert_edge(&Edge::new_with_ids(v, v + 1)).unwrap();
        }
        if op.is_deletion() {
            graph.insert_edge(&edit).unwrap();
        }
        let before = ids.map(|id| graph.neighbors(id));
        let edges = graph.edges().clone();
        let mut scores = BetweennessScores::new_from_nodeids(keys.to_vec(), "wrong tail ID");
        for id in keys {
            scores.set_score_for_node(id, 10.0 + id.val() as f64);
        }
        for mode in [CompType::Graph, CompType::BiconnectedComponent] {
            let result = update_bc(&mut scores, &mut graph, mode, edit, Some(1), Some(op));
            assert!(matches!(result, Err(BCError::NoKey { key: 3 })));
            assert_eq!(scores.len(), 4);
            assert!(!scores.contains_node(ids[3]));
            assert_eq!(keys.map(|id| scores.score_for_node(id)), [10.0, 11.0, 12.0, 14.0]);
            assert_eq!(ids.map(|id| graph.neighbors(id)), before);
            assert_eq!(graph.edges().len(), edges.len());
            assert!(edges.iter().all(|edge| graph.edges().connects(edge.src, edge.dst)));
        }
    }
}
