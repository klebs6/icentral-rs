use icentral_bbfs::bbfs;
use icentral_component::Component;
use icentral_edge::Edge;
use icentral_edges::InsertEdge;
use icentral_graph_hash::GraphHash;
use icentral_nodeid::NodeId;
use icentral_partial_bbfs::{partial_bbfs_addition, partial_bbfs_deletion};
use icentral_workspace::ICentralWorkspace;
use renew_traits::CreateNamedEmpty;

fn component(edges: &[(usize, usize)]) -> Component {
    let mut graph = GraphHash::empty("two pairs");
    for &(u, v) in edges {
        graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
    }
    Component::new_from_graph_ref(&graph, "reachability fixture")
}

#[test]
fn bridge_changes_the_reachable_reverse_order_in_both_directions() {
    let edge = Edge::new_with_ids(1, 2);
    let source = NodeId::zero();
    let mut old = component(&[(0, 1), (2, 3)]);
    let mut workspace = ICentralWorkspace::new_init_all(4, "old traversal");
    bbfs(None, &mut workspace, &old, source).unwrap();
    assert_eq!(workspace.stack_len(), 2);
    partial_bbfs_addition(&mut workspace, &mut old, source, edge).unwrap();
    assert_eq!(workspace.stack_len(), 4);
    for i in 0..4 {
        assert_eq!(workspace.stack_node_at_index(i), NodeId::from(i));
    }
    assert_eq!(workspace.distance(NodeId::from(3)), 3.0);

    let path = component(&[(0, 1), (1, 2), (2, 3)]);
    partial_bbfs_deletion(&mut workspace, &path, source, &edge).unwrap();
    assert_eq!(workspace.stack_len(), 2);
    assert!(workspace.distance_is_infinite(NodeId::from(3)));
}

#[test]
fn insertion_requires_a_snapshot_for_the_requested_source() {
    let old = component(&[(0, 1), (1, 2)]);
    let mut workspace = ICentralWorkspace::new_init_all(3, "old traversal");
    let [source, other, target] = [0, 1, 2].map(NodeId::from);
    let edge = Edge::new(target, source);
    assert!(partial_bbfs_addition(&mut workspace, &old, source, edge).is_err());
    bbfs(None, &mut workspace, &old, source).unwrap();
    assert!(partial_bbfs_addition(&mut workspace, &old, other, edge).is_err());
    assert_eq!(workspace.distance(target), 2.0);
    assert_eq!(workspace.parents_for_node(target), vec![other]);
    partial_bbfs_addition(&mut workspace, &old, source, edge).unwrap();
    assert_eq!(workspace.distance(target), 1.0);
    assert_eq!(workspace.parents_for_node(target), vec![source]);
}
