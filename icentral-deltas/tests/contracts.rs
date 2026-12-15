use icentral_deltas::DeltaMap;
use icentral_nodeid::NodeId;

#[test]
fn weighted_updates_accumulate_and_can_be_reversed() {
    let a = NodeId::from(0);
    let b = NodeId::from(1);
    let mut deltas = DeltaMap::new(2, "deltas");
    deltas.set_one(a);
    deltas.set(b, 4.0);
    deltas.increment_delta(a, 0.5);
    deltas.update(a, b, 0.25);
    assert_eq!(deltas.get(a), 2.5);
    assert_eq!(deltas.get(b), 4.0);
    deltas.attenuate_delta(a, 2.5);
    assert_eq!(deltas.get(a), 0.0);
    deltas.fill_to_len(3, -2.0);
    assert_eq!(deltas.len(), 3);
    assert_eq!(deltas.get(NodeId::from(2)), -2.0);
    deltas.reinit(2);
    assert_eq!(deltas.get(b), 0.0);
}
