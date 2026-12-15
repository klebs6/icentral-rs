use icentral_nodeid::NodeId;
use icentral_subgraph_map::SubGraphMap;
use std::sync::Arc;

#[test]
fn subgraph_associations_share_allocation_and_can_be_cleared_independently() {
    let a = NodeId::from(22);
    let b = NodeId::from(48);
    let graph = Arc::new(vec![a, b]);
    let mut map = SubGraphMap::empty_mapped("subgraphs");
    map.set_subgraph_map_for_node(a, graph.clone());
    map.set_subgraph_map_for_node(b, graph.clone());

    let retrieved = map.subgraph_for_node(a);
    assert!(Arc::ptr_eq(&retrieved, &graph));
    assert!(Arc::ptr_eq(&retrieved, &map.subgraph_for_node(b)));
    assert_eq!(map.iter().into_iter().count(), 2);

    map.clear();
    assert!(!map.has_mapping_for_node(a));
    assert!(!map.has_mapping_for_node(b));
    assert_eq!(retrieved.as_slice(), &[a, b]);
}
