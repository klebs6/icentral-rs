use icentral_edge::Edge;
use icentral_neighbors::{AddEdge, GetNeighborsForNode, NeighborsMap};
use icentral_nodeid::{HasMapForNode, NodeId};
use renew_traits::ReinitWithLen;

#[test]
fn reinitialization_removes_both_directions_and_replaces_sparse_keys() {
    for dst in [1, 711] {
        let mut map = NeighborsMap::new(2, "adjacency");
        let edge = Edge::new_with_ids(0, dst);
        map.add_edge(&edge);
        assert_eq!(map.neighbors(edge.src), [edge.dst]);
        assert_eq!(map.neighbors(edge.dst), [edge.src]);
        map.reinit(3);
        assert_eq!(map.len(), 3);
        assert!(!map.has_map_for_node(NodeId::from(711)));
        for i in 0..3 {
            assert!(map.neighbors(NodeId::from(i)).is_empty());
        }
    }
}
