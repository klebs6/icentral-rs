use icentral_bc_mem::BcMemWorkspace;
use icentral_nodeid::NodeId;
use icentral_sigmas::{GetSigmaValueForNode, SigmaMap};
use named_item::Named;
use renew_traits::CreateNamedEmpty;

#[test]
fn level_stacks_pop_independently_of_other_levels_and_the_bfs_stack() {
    let a = NodeId::from(21);
    let b = NodeId::from(29);
    let c = NodeId::from(34);
    let mut memory = BcMemWorkspace::empty("cached workspace");
    assert_eq!(memory.name(), "cached workspace");
    memory.push_level(vec![a]);
    memory.level_vec_resize_default(3);
    memory.level_push(2, b);
    memory.level_push(2, c);
    memory.stack_buffer_mut().push(c);

    assert_eq!(memory.level_vec_len(), 3);
    assert_eq!(memory.level_pop(2), Some(c));
    assert_eq!(memory.level_pop(1), None);
    assert_eq!(memory.level_pop(0), Some(a));
    assert_eq!(memory.level_pop(2), Some(b));
    assert_eq!(memory.stack_buffer_mut().pop(), Some(c));
    assert_eq!(memory.level_pop(2), None);
}

#[test]
fn saving_sigmas_takes_a_snapshot() {
    let first = NodeId::from(0);
    let mut old = SigmaMap::new(1, "old path counts");
    old.set_node_to_one(first);
    let mut memory = BcMemWorkspace::empty("cached workspace");
    memory.set_new_sigmas_from(&old);
    old.increment_sigma_value_for_node(first, 2.0);

    assert_eq!(memory.new_sigmas_sigma_value_for_node(first), 1.0);
    memory.new_sigmas_increment_sigma_value_for_node(first, 4.0);
    assert_eq!(memory.new_sigmas_sigma_value_for_node(first), 5.0);
    assert_eq!(old.sigma_value_for_node(first), 3.0);
}
