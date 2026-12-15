use icentral_nodeid::NodeId;
use icentral_predecessor_map::PredecessorMap;

#[test]
fn dfs_tree_predecessors_clear_between_searches() {
    let root = NodeId::zero();
    let child = NodeId::from(1);
    let leaf = NodeId::from(2);
    let mut tree = PredecessorMap::new(3, "dfs");
    tree.set_predecessor_for_node(child, root);
    tree.set_predecessor_for_node(leaf, child);
    assert!(tree.is_tree_root(root));
    assert!(tree.has_predecessor(leaf));
    assert_eq!(
        tree.predecessor_for_node(tree.predecessor_for_node(leaf)),
        root
    );
    tree.reinit(2);
    assert_eq!(tree.len(), 2);
    assert!(tree.is_tree_root(child));
    assert_eq!(tree.predecessor_for_node(child), NodeId::bad());
}
