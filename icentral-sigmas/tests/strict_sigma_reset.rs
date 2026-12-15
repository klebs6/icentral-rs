use icentral_nodeid::NodeId;
use icentral_sigmas::{GetSigmaValueForNode, SigmaMap};

#[test]
fn reset_discards_accumulated_path_counts() {
    let mut map = SigmaMap::new(3, "paths");
    map.set_node_to_one(NodeId::from(1));
    map.increment_sigma_value_for_node(NodeId::from(1), 3.0);
    assert_eq!(map.sigma_value_for_node(NodeId::from(1)), 4.0);
    for len in [2, 2, 0, 5] {
        map.reinit(len);
        assert_eq!(map.len(), len);
        for i in 0..len {
            assert_eq!(map.sigma_value_for_node(NodeId::from(i)), 0.0);
        }
        map.fill(3.0);
    }
}
