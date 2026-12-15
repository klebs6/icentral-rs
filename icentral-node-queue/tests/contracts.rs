use icentral_node_queue::NodeIdQueue;
use icentral_nodeid::NodeId;

#[test]
fn wide_frontier_keeps_fifo_order_after_interleaving() {
    let mut queue = NodeIdQueue::new(NodeId::zero(), "frontier");
    for node in 1..2048 {
        queue.enqueue(NodeId::from(node));
    }
    assert_eq!(queue.len(), 2048);
    for node in 0..1024 {
        assert_eq!(queue.peek(), Some(NodeId::from(node)));
        assert_eq!(queue.dequeue(), Some(NodeId::from(node)));
        queue.enqueue(NodeId::from(node + 2048));
    }
    for node in 1024..3072 {
        assert_eq!(queue.dequeue(), Some(NodeId::from(node)));
    }
    assert!(queue.is_empty());
    assert_eq!(queue.peek(), None);
    assert_eq!(queue.dequeue(), None);
    queue.enqueue(NodeId::from(47));
    assert_eq!(queue.dequeue(), Some(NodeId::from(47)));
}
