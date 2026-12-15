use icentral_edge::Edge;
use icentral_nodeid::NodeId;

#[test]
fn reversal_preserves_incidence_including_self_loops() {
    let ids = [0, 8, 17].map(NodeId::from);
    for src in ids {
        for dst in ids {
            let edge = Edge::new_with_ids(src.val(), dst.val());
            assert_eq!(edge.reversed(), Edge::new(dst, src));
            for a in ids {
                for b in ids {
                    let same_endpoints = [src.min(dst), src.max(dst)] == [a.min(b), a.max(b)];
                    assert_eq!(edge.connects_nodes(a, b), same_endpoints);
                    assert_eq!(edge.reversed().connects_nodes(a, b), same_endpoints);
                }
            }
        }
    }
}
