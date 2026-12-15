use icentral_nodeid::{nodeid, NodeId, NodeIdRange};

#[test]
fn node_identity_and_sentinel_are_distinct() {
    assert_eq!(NodeId::zero(), nodeid![0]);
    assert_eq!(NodeId::default(), NodeId::bad());
    assert_eq!(NodeId::bad().val(), usize::MAX);
    assert_ne!(NodeId::zero(), NodeId::bad());
}

#[test]
fn ranges_are_half_open_and_iterate_from_both_ends() {
    let range = NodeIdRange::new(7, 4);
    assert_eq!(range.range(), nodeid![7]..nodeid![11]);
    let mut ids = range.into_iter();
    assert_eq!(ids.len(), 4);
    assert_eq!(ids.next(), Some(nodeid![7]));
    assert_eq!(ids.next_back(), Some(nodeid![10]));
    assert_eq!(ids.collect::<Vec<_>>(), [nodeid![8], nodeid![9]]);
    assert_eq!(NodeIdRange::new(17, 0).into_iter().next(), None);
}
