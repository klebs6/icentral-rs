use icentral_mucid::{mucid, MinimumUnionCycleId};

#[test]
fn unassigned_cycle_id_orders_after_every_finite_id() {
    let first = mucid!(0);
    let last = MinimumUnionCycleId::from(usize::MAX - 1);
    let unassigned = MinimumUnionCycleId::default();

    assert_eq!(first.val(), 0);
    assert_eq!(unassigned, MinimumUnionCycleId::inf());
    assert!(first < last && last < unassigned);
}
