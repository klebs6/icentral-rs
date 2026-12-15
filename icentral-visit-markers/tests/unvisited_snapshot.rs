use icentral_nodeid::NodeId;
use icentral_visit_markers::VisitMarkers;

fn check_subsets(mut markers: VisitMarkers, ids: [NodeId; 4]) {
    for mask in 0u8..16 {
        let mut expected = Vec::new();
        for (bit, node) in ids.into_iter().enumerate() {
            let visited = mask & (1 << bit) != 0;
            markers.set_visited(node, visited);
            if !visited {
                expected.push(node);
            }
        }
        // Mapped iteration order is unspecified. Sorting preserves duplicate counts.
        let mut actual = markers.iter_unvisited();
        actual.sort_unstable();
        expected.sort_unstable();
        assert_eq!(actual, expected, "visited mask {mask:04b}");
    }
}

#[test]
fn indexed_reset_and_all_subsets() {
    let mut markers = VisitMarkers::new_with_single_node_visited(2, NodeId::from(0), "dense");
    markers.reinit(0);
    assert!(markers.iter_unvisited().is_empty());
    markers.reinit(4);
    let ids = [0, 1, 2, 3].map(NodeId::from);
    assert_eq!(markers.iter_unvisited(), ids);
    check_subsets(markers, ids);
}

#[test]
fn sparse_ids_survive_all_subsets() {
    let ids = [91, 7, 500, 23].map(NodeId::from);
    let markers = VisitMarkers::new_from_nodes(ids.to_vec(), "sparse");
    check_subsets(markers, ids);
}
