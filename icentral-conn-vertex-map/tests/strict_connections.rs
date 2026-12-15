use icentral_conn_vertex_map::ConnVertexMap;
use icentral_nodeid::NodeId;

#[test]
fn clear_drops_sparse_connections_and_allows_reuse() {
    let mut map = ConnVertexMap::empty_mapped("attachments");
    let [a, b] = [711, 51].map(NodeId::from);
    map.set_vertex_map_for_node(a, vec![b]);
    let original = map.clone();
    map.clear();
    assert!(!map.has_mapping_for_node(a));
    map.set_vertex_map_for_node(b, vec![a]);
    assert_eq!(map.vertices_for_node(b), &[a]);
    assert_eq!(map.iter().count(), 1);
    assert_eq!(original.vertices_for_node(a), &[b]);
    assert!(!original.has_mapping_for_node(b));
}
