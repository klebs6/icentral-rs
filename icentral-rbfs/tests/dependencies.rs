use icentral_bbfs::bbfs;
use icentral_component::Component;
use icentral_edge::Edge;
use icentral_edges::InsertEdge;
use icentral_graph_hash::GraphHash;
use icentral_nodeid::NodeId;
use icentral_rbfs::{rbfs, RbfsOperation};
use icentral_scores::BetweennessScores;
use icentral_workspace::ICentralWorkspace;
use renew_traits::CreateNamedEmpty;

#[test]
fn subtract_then_add_reuses_the_stack_and_cancels_the_contribution() {
    let mut graph = GraphHash::empty("path");
    graph.insert_edge(&Edge::new_with_ids(0, 1)).unwrap();
    graph.insert_edge(&Edge::new_with_ids(1, 2)).unwrap();
    let mut component = Component::new_from_graph_ref(&graph, "path");
    let mut workspace = ICentralWorkspace::new_init_all(3, "path traversal");
    let mut scores = BetweennessScores::new(3, "scores");
    let source = NodeId::zero();
    bbfs(None, &mut workspace, &component, source).unwrap();
    rbfs(&mut scores, &mut component, source, &mut workspace, Some(RbfsOperation::Subtraction)).unwrap();
    assert_eq!(scores.score_for_node(NodeId::from(1)), -0.5);
    assert_eq!(workspace.stack_len(), 3);
    rbfs(&mut scores, &mut component, source, &mut workspace, Some(RbfsOperation::Addition)).unwrap();
    assert_eq!([0, 1, 2].map(|i| scores.score_for_node(NodeId::from(i))), [0.0; 3]);
    assert_eq!(workspace.stack_len(), 0);
}

#[test]
fn dependency_only_pass_splits_equal_paths_without_changing_scores() {
    let mut graph = GraphHash::empty("diamond");
    for (u, v) in [(0, 1), (0, 2), (1, 3), (2, 3)] {
        graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
    }
    let component = Component::new_from_graph_ref(&graph, "diamond");
    let mut workspace = ICentralWorkspace::new_init_all(4, "diamond traversal");
    let mut scores = BetweennessScores::new(4, "scores");
    let nodes = [0, 1, 2, 3].map(NodeId::from);
    scores.increase_score_for_node(nodes[1], 7.0);
    bbfs(None, &mut workspace, &component, nodes[0]).unwrap();
    rbfs(&mut scores, &component, nodes[0], &mut workspace, None).unwrap();
    assert_eq!(
        nodes.map(|node| workspace.delta_value_for_node(node)),
        [3.0, 0.5, 0.5, 0.0]
    );
    assert_eq!(nodes.map(|node| scores.score_for_node(node)), [0.0, 7.0, 0.0, 0.0]);
    assert_eq!(workspace.stack_len(), 0);
}
