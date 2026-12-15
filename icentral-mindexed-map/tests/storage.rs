use icentral_mindexed_map::MaybeIndexedMap;
use icentral_nodeid::{GetLimitedNodeIdRange, GetNodeIdRange, NodeId};

#[test]
fn refill_replaces_sparse_and_dense_entries_with_the_requested_keys() {
    let mut dense = MaybeIndexedMap::new(5, 42);
    let mut sparse = MaybeIndexedMap::empty_mapped();
    sparse.set(NodeId::from(8), 7);

    for map in [&mut dense, &mut sparse] {
        map.refill(3, 15);
        let mut entries: Vec<_> = map.iter().map(|(id, &value)| (id.val(), value)).collect();
        entries.sort_unstable();
        assert_eq!(entries, [(0, 15), (1, 15), (2, 15)]);
        let all_keys = map.nodeid_range();
        assert_eq!(map.limited_nodeid_range(Some(2)), all_keys[..2]);
        assert!(map.limited_nodeid_range(Some(0)).is_empty());
        assert_eq!(map.limited_nodeid_range(Some(8)), all_keys);
        assert_eq!(map.limited_nodeid_range(None), all_keys);
        map.refill(0, 0);
        assert!(map.is_empty());
    }
}

#[test]
fn removal_and_sparse_insertion_keep_existing_node_ids() {
    let mut map = MaybeIndexedMap::new(4, 1);
    map.set(NodeId::from(3), 7);
    map.remove(NodeId::from(1));
    map.insert(NodeId::from(9), 4);

    assert_eq!(map.get(NodeId::from(1)), None);
    assert_eq!(map.get(NodeId::from(3)), Some(&7));
    assert_eq!(map.get(NodeId::from(9)), Some(&4));
    assert_eq!(map.len(), 4);
}

#[test]
fn extension_overwrites_equal_keys_and_keeps_unrelated_keys() {
    let mut dense = MaybeIndexedMap::new(3, 2);
    let mut sparse = MaybeIndexedMap::empty_mapped();
    sparse.set(NodeId::from(1), 5);
    sparse.set(NodeId::from(6), 9);

    dense.extend(&sparse);
    assert_eq!(dense.get(NodeId::from(0)), Some(&2));
    assert_eq!(dense.get(NodeId::from(1)), Some(&5));
    assert_eq!(dense.get(NodeId::from(6)), Some(&9));

    sparse.extend(&MaybeIndexedMap::new(2, 4));
    assert_eq!(sparse.get(NodeId::from(0)), Some(&4));
    assert_eq!(sparse.get(NodeId::from(1)), Some(&4));
    assert_eq!(sparse.get(NodeId::from(6)), Some(&9));
}

#[test]
fn range_borrows_are_checked_and_supported_by_dense_storage() {
    let first = NodeId::from(1);
    let end = NodeId::from(3);
    let mut map = MaybeIndexedMap::new(3, 2);
    assert_eq!(map.get_range(first..end), Some([2, 2].as_slice()));
    map.get_range_mut(first..end).unwrap().fill(4);
    assert_eq!(&map[first..end], &[4, 4]);
    assert_eq!(map.get_range(end..first), None);

    map.insert(NodeId::from(9), 1);
    assert_eq!(map.get_range(first..end), None);
    assert_eq!(map.get_range_mut(first..end), None);
}
