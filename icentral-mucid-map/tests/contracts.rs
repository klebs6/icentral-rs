use icentral_mindexed_map::{CreateEmptyIndexed, CreateEmptyMapped};
use icentral_mucid::{MinimumUnionCycleId, MucIdForNode, SetMucIdForNode};
use icentral_mucid_map::MucIdMap;
use icentral_nodeid::NodeId;
use renew_traits::{FillWith, ReinitWithLen};

#[test]
fn indexed_map_resets_each_assignment_to_unassigned() {
    let a = NodeId::from(0);
    let b = NodeId::from(1);
    let c = NodeId::from(2);
    let first = MinimumUnionCycleId::from(8);
    let second = MinimumUnionCycleId::from(9);
    let mut cycles = MucIdMap::empty_indexed("cycles");
    cycles.reinit(2);
    assert_eq!(cycles.mucid_for_node(b), MinimumUnionCycleId::inf());

    cycles.fill(first);
    cycles.set_mucid_for_node(b, second);
    assert_eq!(cycles.mucid_for_node(a), first);
    assert_eq!(cycles.mucid_for_node(b), second);

    cycles.reinit(3);
    assert_eq!(cycles.len(), 3);
    for source in [a, b, c] {
        assert_eq!(cycles.mucid_for_node(source), MinimumUnionCycleId::inf());
    }
}

#[test]
fn sparse_cycle_map_iterates_original_ids_and_assignments() {
    let node = NodeId::from(42);
    let cycle = MinimumUnionCycleId::from(13);
    let mut cycles = MucIdMap::empty_mapped("cycles");

    cycles.set_mucid_for_node(node, cycle);

    assert_eq!(cycles.mucid_for_node(node), cycle);
    assert_eq!(
        cycles.iter().into_iter().collect::<Vec<_>>(),
        vec![(node, &cycle)]
    );
}
