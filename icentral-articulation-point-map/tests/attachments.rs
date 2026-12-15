use icentral_articulation_point_map::ArticulationPointMap;
use icentral_nodeid::NodeId;

#[test]
fn both_layouts_iterate_only_attached_vertices() {
    for mut map in [
        ArticulationPointMap::new(4, "dense"),
        ArticulationPointMap::empty_mapped("sparse"),
    ] {
        let first = NodeId::from(1);
        let last = NodeId::from(3);
        let unattached = NodeId::from(2);
        assert!(map.is_empty());
        map.map_articulation_point(first, &vec![2, 3]);
        map.map_articulation_point(last, &vec![4]);

        let mut entries: Vec<_> = map.iter().collect();
        entries.sort_unstable_by_key(|&(id, _)| id);
        assert_eq!(entries, [(first, &vec![2, 3]), (last, &vec![4])]);
        assert_eq!(map.len(), 2);
        assert!(map.has_both_articulation_points(first, last));
        assert!(map.has_either_articulation_point(first, unattached));
        assert!(!map.has_articulation_point(unattached));
        assert_eq!(
            map.subgraph_micentraltude_through_articulation_point(first),
            5.0
        );
        assert_eq!(
            map.subgraphs_product_through_articulation_points(first, last),
            20.0
        );
        assert_eq!(
            map.subgraphs_product_through_articulation_points(first, unattached),
            0.0
        );

        map.map_articulation_point(last, &Vec::new());
        assert_eq!(map.len(), 1);
        assert!(!map.has_articulation_point(last));
        map.reinit(2);
        assert!(map.is_empty());
        assert_eq!(map.iter().count(), 0);
    }
}
