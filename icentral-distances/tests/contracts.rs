use icentral_distances::DistanceMap;
use icentral_nodeid::NodeId;

#[test]
fn unreachable_vertices_are_outside_the_one_step_relation() {
    let a = NodeId::from(0);
    let b = NodeId::from(1);
    let c = NodeId::from(2);
    let mut map = DistanceMap::new(3, "distances");
    assert!(map.is_infinite(a));
    assert!(!map.is_one_step_away(b, a));
    map.set_zero_distance(a);
    map.set_one_step_away(b, a);
    map.set_one_step_away(c, b);
    assert!(map.is_one_step_away(b, a));
    assert!(map.is_one_step_away(c, b));
    assert!(map.is_farther_than_one_away(c, a));
    assert!(map.v_closer_than_u(a, c));
    assert!(!map.is_one_step_away(a, b));
    map.reinit(2);
    assert_eq!(map.len(), 2);
    assert!(map.is_infinite(a));
    assert!(map.is_infinite(b));
}

#[test]
fn sparse_distances_keep_the_supplied_ids() {
    let a = NodeId::from(71);
    let b = NodeId::from(300);
    let mut map = DistanceMap::new_from_nodes(vec![a, b], "sparse");
    assert!(map.is_infinite(a) && map.is_infinite(b));
    map.set_zero_distance(b);
    map.set_one_step_away(a, b);
    assert_eq!(map.distance(a), 1.0);
    assert_eq!(map.distance(b), 0.0);
}
