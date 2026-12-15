use icentral_component::Component;
use icentral_nodeid::NodeId;
use icentral_sigmas::GetSigmaValueForNode;
use icentral_workspace::ICentralWorkspace;

#[test]
fn correcting_bfs_order_handles_tied_distances_and_keeps_the_source_last_to_pop() {
    let [source, a, b, c] = [0, 1, 2, 3].map(NodeId::from);
    let mut workspace = ICentralWorkspace::new_init_all(4, "bfs workspace");
    for (node, distance) in [(source, 0.0), (c, 2.0), (b, 1.0), (a, 1.0)] {
        workspace.stack_push(node);
        workspace.set_distance_for_node(node, distance);
    }

    workspace.fix_order_of_workspace_stack();

    for expected in [c, a, b, source] {
        assert_eq!(workspace.stack_pop(), Some(expected));
    }
    assert_eq!(workspace.stack_pop(), None);
}

#[test]
fn reusing_workspace_clears_the_previous_source_and_resizes() {
    let [source, a, new] = [0, 1, 2].map(NodeId::from);
    let mut workspace = ICentralWorkspace::new_init_all(2, "bfs workspace");
    workspace.set_distance_zero(source);
    workspace.set_distance_one_step_away(a, source);
    workspace.sigma_set_node_to_one(source);
    workspace.add_parent(a, source);
    workspace.visit(a);
    workspace.stack_push(a);

    workspace.init_all(3);

    assert_eq!(workspace.stack_len(), 0);
    assert!(workspace.distance_is_infinite(source));
    assert!(workspace.distance_is_infinite(new));
    assert_eq!(workspace.sigma_value_for_node(source), 0.0);
    assert_eq!(workspace.num_parents_for_node(a), 0);
    assert!(workspace.unvisited(a));
}

#[test]
fn new_articulation_dependency_propagates_using_path_count_ratio() {
    let [source, parent, child] = [0, 1, 2].map(NodeId::from);
    let mut workspace = ICentralWorkspace::new_init_all(3, "reverse traversal");
    workspace.new_sigmas_set_sigma_value_for_node(parent, 2.0);
    workspace.new_sigmas_set_sigma_value_for_node(child, 8.0);
    workspace.new_capital_deltas_set_delta_value_for_node(parent, 3.0);
    workspace.new_capital_deltas_set_delta_value_for_node(child, 12.0);
    let mut component = Component::new_biconnected("component with external branch");

    workspace.maybe_update_new_capital_deltas(&component, source, parent, child);
    assert_eq!(
        workspace.new_capital_deltas_delta_value_for_node(parent),
        3.0
    );

    component.map_articulation_point(source, &vec![1]);
    workspace.maybe_update_new_capital_deltas(&component, source, parent, child);
    assert_eq!(
        workspace.new_capital_deltas_delta_value_for_node(parent),
        6.0
    );
}
