use icentral_edge::Edge;
use icentral_neighbors::{
    move_destination_edge_to_front, AddEdge, AddIsolatedNode, GetNeighborsForNode, NeighborsMap,
    RemoveNodeAndNeighbors, UnlinkEdge,
};
use icentral_nodeid::{GetNodeIdRange, HasMapForNode, NodeId, NumNodes};
use renew_traits::ExtendWith;

#[test]
fn vertex_removal_clears_inbound_references_without_relabeling() {
    let [first, middle, last] = [0, 1, 2].map(NodeId::from);
    let mut map = NeighborsMap::new(3, "path");
    map.add_edge(&Edge::new(first, middle));
    map.add_edge(&Edge::new(middle, last));
    map.add_isolated_node(last);
    assert_eq!(map.neighbors(last), [middle]);

    map.remove_node_and_neighbors(middle);
    assert!(!map.has_map_for_node(middle));
    assert!(map.has_map_for_node(last));
    assert!(map.neighbors(last).is_empty());
    assert!(map.neighbors(first).is_empty());
    map.unlink_edge(&Edge::new(last, middle));
    assert!(!map.has_map_for_node(middle));
}

#[test]
fn union_keeps_adjacency_at_overlapping_vertices() {
    let [left, center, right] = [0, 1, 7].map(NodeId::from);
    let mut left_half = NeighborsMap::new(2, "left");
    let mut right_half = NeighborsMap::new(0, "right");
    left_half.add_edge(&Edge::new(left, center));
    right_half.add_edge(&Edge::new(left, center));
    right_half.add_edge(&Edge::new(center, right));

    left_half.extend_with(&right_half).unwrap();
    assert_eq!(left_half.neighbors(center), [left, right]);
    assert_eq!(left_half.neighbors(left), [center]);
    assert_eq!(left_half.neighbors(right), [center]);
}

#[test]
fn moving_destination_to_front_leaves_other_entries_present() {
    let [a, b, c] = [0, 1, 2].map(NodeId::from);
    let mut neighbors = vec![a, b, c];
    move_destination_edge_to_front(&mut neighbors, c);
    assert_eq!(neighbors, [c, b, a]);
    move_destination_edge_to_front(&mut neighbors, NodeId::from(9));
    assert_eq!(neighbors, [c, b, a]);
}

#[test]
fn copying_a_sparse_graph_keeps_only_its_actual_keys() {
    struct SparseEdge;

    impl NumNodes for SparseEdge {
        fn num_nodes(&self) -> usize {
            2
        }
    }

    impl GetNodeIdRange for SparseEdge {
        fn nodeid_range(&self) -> Vec<NodeId> {
            vec![NodeId::from(4), NodeId::from(9)]
        }
    }

    impl GetNeighborsForNode for SparseEdge {
        fn neighbors(&self, node: NodeId) -> Vec<NodeId> {
            let neighbor = if node.val() == 4 { 9 } else { 4 };
            vec![NodeId::from(neighbor)]
        }
    }

    let map = NeighborsMap::new_from_graph_ref(&SparseEdge, "sparse edge");
    let mut ids = map.nodeid_range();
    ids.sort_unstable();
    assert_eq!(ids, [4, 9].map(NodeId::from));
    assert_eq!(map.neighbors(NodeId::from(4)), [NodeId::from(9)]);
}
