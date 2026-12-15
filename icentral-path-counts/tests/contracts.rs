use icentral_nodeid::NodeId;
use icentral_path_counts::{PathCountForNode, PathCounts};

#[test]
fn new_shortest_level_replaces_counts_and_equal_routes_add() {
    let a = NodeId::from(0);
    let b = NodeId::from(1);
    let c = NodeId::from(2);
    let mut paths = PathCounts::new(3, "shortest paths");
    paths.set_path_count_to_one(a);
    paths.set_path_count_for_node(b, 5);
    paths.update_path_counts(b, a);
    assert_eq!(paths.path_count_for_node(b), 1);
    paths.increment_path_count_for_node(c, 1);
    paths.increment_path_count_for_node_from(c, b);
    assert_eq!(paths.path_count_for_node(c), 2);
    assert_eq!(paths.path_count_ratio(b, c), 0.5);
    paths.reinit(3);
    assert_eq!(paths.path_count_for_node(c), 0);
}
