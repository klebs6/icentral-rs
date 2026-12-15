use icentral_all_pairs_distance::AllPairsDistances;
use icentral_distances::DistanceMap;
use icentral_nodeid::NodeId;
use named_item::Named;

#[test]
fn square_table_has_independent_rows_and_columns() {
    let [a, b, c] = [0, 1, 2].map(NodeId::from);
    let unvisited = DistanceMap::new(1, "sentinel").distance(a);
    let mut distances = AllPairsDistances::new(3, "all pairs");
    assert_eq!(distances.name(), "all pairs");
    assert_eq!(distances.len(), 3);
    for source in [a, b, c] {
        for destination in [a, b, c] {
            assert_eq!(distances[(source, destination)], unvisited);
        }
    }

    distances[(a, b)] = 1.0;
    distances[(c, c)] = 0.0;

    assert_eq!(distances[(a, b)], 1.0);
    assert_eq!(distances[(b, a)], unvisited);
    assert_eq!(distances[(b, b)], unvisited);
    assert_eq!(distances[(c, c)], 0.0);
    assert_eq!(AllPairsDistances::new(0, "empty").len(), 0);
}
