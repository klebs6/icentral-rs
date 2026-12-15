use icentral_all_pairs_shortest_path_counts::AllPairsShortestPathCounts;
use icentral_nodeid::NodeId;
use named_item::Named;

#[test]
fn square_table_tracks_counts_per_ordered_pair() {
    let [a, b, c] = [0, 1, 2].map(NodeId::from);
    let mut counts = AllPairsShortestPathCounts::new(3, "all pairs");
    assert_eq!(counts.name(), "all pairs");
    assert_eq!(counts.len(), 3);
    for source in [a, b, c] {
        for destination in [a, b, c] {
            assert_eq!(counts[(source, destination)], 0);
        }
    }

    counts[(a, b)] += 2;
    counts[(a, b)] += 3;
    counts[(c, b)] = 7;

    assert_eq!(counts[(a, b)], 5);
    assert_eq!(counts[(b, a)], 0);
    assert_eq!(counts[(b, b)], 0);
    assert_eq!(counts[(c, b)], 7);
    assert_eq!(AllPairsShortestPathCounts::new(0, "empty").len(), 0);
}
