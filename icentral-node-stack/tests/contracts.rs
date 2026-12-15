use icentral_node_stack::{NodeAtIndex, NodeIdStack, Pop, Push, SetNodeAtIndex};
use icentral_nodeid::NodeId;
use renew_traits::Clear;

#[test]
fn traversal_frames_can_be_read_replaced_and_popped() {
    let mut stack = NodeIdStack::new(NodeId::from(0), "frames");
    stack.push(NodeId::from(2));
    stack.push(NodeId::from(4));
    assert_eq!(stack.node_at_index(1), NodeId::from(2));
    stack.set_node_at_index(1, NodeId::from(3));
    assert_eq!(stack.len(), 3);
    for node in [4, 3, 0] {
        assert_eq!(stack.pop(), Some(NodeId::from(node)));
    }
    assert_eq!(stack.pop(), None);
    stack.push(NodeId::from(9));
    stack.clear();
    assert_eq!(stack.pop(), None);
}
