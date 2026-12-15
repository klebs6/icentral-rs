use icentral_nodeid::NodeId;
use icentral_subgraph_map::SubGraphMap;
use std::sync::Arc;

#[test]
fn replacing_and_clearing_release_the_maps_ownership() {
    let mut map = SubGraphMap::empty_mapped("blocks");
    let node = NodeId::from(90);
    let previous = Arc::new(vec![node]);
    let weak = Arc::downgrade(&previous);
    map.set_subgraph_map_for_node(node, previous);
    assert!(weak.upgrade().is_some());

    let block = Arc::new(vec![node, NodeId::from(14)]);
    map.set_subgraph_map_for_node(node, Arc::clone(&block));
    assert!(weak.upgrade().is_none());
    assert_eq!(Arc::strong_count(&block), 2);
    map.clear();
    assert_eq!(Arc::strong_count(&block), 1);
    assert!(!map.has_mapping_for_node(node));
}
