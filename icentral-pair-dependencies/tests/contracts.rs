use icentral_nodeid::NodeId;
use icentral_pair_dependencies::{PairDependencies, PairDependencyForNode};

#[test]
fn brandes_dependency_splits_across_equal_predecessors() {
    let a = NodeId::from(0);
    let b = NodeId::from(1);
    let target = NodeId::from(2);
    let mut dependencies = PairDependencies::new(3, "equal predecessors");
    dependencies.increment_pair_dependency_for_node(target, 3.0);
    for predecessor in [a, b] {
        dependencies.update(predecessor, target, 0.5);
        assert_eq!(dependencies.pair_dependency_for_node(predecessor), 2.0);
    }
    assert_eq!(dependencies.pair_dependency_for_node(target), 3.0);
    dependencies.update(a, b, 1.0);
    assert_eq!(dependencies.pair_dependency_for_node(a), 5.0);
    dependencies.reinit(3);
    assert_eq!(dependencies.pair_dependency_for_node(a), 0.0);
}
