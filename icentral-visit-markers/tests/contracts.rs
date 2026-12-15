use icentral_nodeid::NodeId;
use icentral_visit_markers::VisitMarkers;

#[test]
fn visited_vertices_can_be_reset_and_enumerated() {
    let a = NodeId::from(0);
    let b = NodeId::from(1);
    let c = NodeId::from(2);
    let mut markers = VisitMarkers::new_with_single_node_visited(3, b, "search");
    assert!(markers.visited(b));
    assert_eq!(markers.iter_unvisited(), [a, c]);
    markers.visit(a);
    markers.unvisit(b);
    assert_eq!(markers.iter_unvisited(), [b, c]);
    markers.reinit(2);
    assert_eq!(markers.iter_unvisited(), [a, b]);
}

#[test]
fn sparse_visits_do_not_rename_nodes() {
    let a = NodeId::from(19);
    let b = NodeId::from(810);
    let mut markers = VisitMarkers::new_from_nodes(vec![a, b], "sparse");
    markers.visit(a);
    assert_eq!(markers.iter_unvisited(), [b]);
    markers.fill(true);
    assert!(markers.iter_unvisited().is_empty());
}
