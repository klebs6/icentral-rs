use icentral_conn_vertex_map::ConnVertexMap;
use icentral_nodeid::NodeId;

#[test]
fn sparse_connections_support_missing_mutation_and_clear() {
    let attachment = NodeId::from(14);
    let a = NodeId::from(101);
    let b = NodeId::from(999);
    let mut map = ConnVertexMap::empty_mapped("connection vertices");

    assert_eq!(map.vertices_for_node_mut(attachment), None);
    map.set_vertex_map_for_node(attachment, vec![a]);
    map.vertices_for_node_mut(attachment).unwrap().push(b);

    assert_eq!(map.vertices_for_node(attachment), &[a, b]);
    assert_eq!(map.iter().into_iter().count(), 1);
    map.clear();
    assert!(!map.has_mapping_for_node(attachment));
    assert_eq!(map.vertices_for_node_mut(attachment), None);
}
