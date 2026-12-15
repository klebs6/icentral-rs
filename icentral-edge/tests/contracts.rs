use icentral_edge::Edge;
use icentral_nodeid::NodeId;

#[test]
fn reversal_keeps_the_same_undirected_connection() {
    let a = NodeId::from(2);
    let b = NodeId::from(4);
    let edge = Edge::new(a, b);
    assert!(edge.connects_nodes(a, b));
    assert!(edge.connects_nodes(b, a));
    assert!(!edge.connects_nodes(a, a));
    assert_eq!(edge.reversed(), Edge::new(b, a));
    assert_eq!(edge.reversed().reversed(), edge);
}

#[test]
fn random_endpoint_ids_stay_in_the_requested_range() {
    for cap in [1, 2, 17] {
        for _ in 0..64 {
            let edge = Edge::random(cap);
            assert!(edge.src.val() < cap);
            assert!(edge.dst.val() < cap);
        }
    }
}
