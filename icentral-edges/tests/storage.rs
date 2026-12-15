use icentral_edge::Edge;
use icentral_edges::{Edges, HasEdge};
use icentral_nodeid::NodeId;

#[test]
fn directed_lookup_and_undirected_connection_queries_keep_their_roles() {
    let [a, b, c] = [0, 1, 2].map(NodeId::from);
    let forward = Edge::new(a, b);
    let reverse = forward.reversed();
    let incoming = Edge::new(c, a);
    let mut edges = Edges::new_from_vec(vec![forward, incoming], "directed edges");
    assert!(edges.has_edge(&forward));
    assert!(!edges.has_edge(&reverse));
    assert!(edges.connects(b, a));
    assert_eq!(edges.edges_from_node(a), [forward]);
    assert_eq!(edges.edges_to_node(a), [incoming]);

    edges.insert_edge(reverse);
    edges.unlink_all(a, b);
    assert!(!edges.connects(a, b));
    assert!(edges.has_edge(&incoming));
}

#[test]
fn extension_deduplicates_exact_edges_and_preserves_the_source() {
    let first = Edge::new_with_ids(0, 1);
    let second = Edge::new_with_ids(1, 2);
    let mut targets = Edges::new_from_vec(vec![first], "target");
    let additions = Edges::new_from_vec(vec![first, second], "additions");
    targets.extend(&additions);
    assert_eq!(targets.len(), 2);
    assert_eq!(additions.len(), 2);
    assert!(targets.has_edge(&second));
    targets.remove_edge(&second);
    assert!(additions.has_edge(&second));
}
