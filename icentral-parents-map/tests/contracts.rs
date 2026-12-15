use icentral_nodeid::NodeId;
use icentral_parents_map::{
    AddParent, ClearNodeParents, HasParent, NumParentsForNode, ParentsForNode, ParentsMap,
    SetSingleParent,
};
use renew_traits::ReinitWithLen;

#[test]
fn equal_predecessors_are_distinct_and_a_shorter_route_replaces_them() {
    let a = NodeId::from(0);
    let b = NodeId::from(1);
    let target = NodeId::from(2);
    let mut parents = ParentsMap::new(3, "predecessor DAG");
    parents.add_parent(target, a);
    parents.add_parent(target, b);
    parents.add_parent(target, a);
    assert_eq!(parents.num_parents_for_node(target), 2);
    assert_eq!(parents.parents_for_node(target), [a, b]);
    assert!(!parents.has_parent(a, target));
    parents.set_single_parent(target, b);
    assert_eq!(parents.parents_for_node(target), [b]);
    parents.clear_node_parents(target);
    assert!(!parents.has_parent(target, b));
    parents.add_parent(target, a);
    parents.reinit(4);
    assert_eq!(parents.len(), 4);
    assert_eq!(parents.num_parents_for_node(target), 0);
}
