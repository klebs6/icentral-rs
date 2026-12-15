use icentral_nodeid::NodeId;
use icentral_sigmas::{GetSigmaValueForNode, SetSigmaValueForNode, SigmaMap};

#[test]
fn tied_routes_accumulate_and_weighted_updates_use_the_old_destination() {
    let a = NodeId::from(0);
    let b = NodeId::from(1);
    let mut sigmas = SigmaMap::new(2, "route weights");
    sigmas.set_node_to_one(a);
    sigmas.increment_sigma_value_for_node(b, 1.0);
    sigmas.increment_sigma_value_for_node(b, 1.0);
    assert_eq!(sigmas.ratio(a, b), 0.5);
    sigmas.update(a, b, 0.25);
    assert_eq!(sigmas.sigma_value_for_node(a), 1.5);
    assert_eq!(sigmas.sigma_value_for_node(b), 2.0);
    sigmas.set_sigma_value_for_node(b, 7.0);
    sigmas.reinit(3);
    assert_eq!(sigmas.len(), 3);
    assert_eq!(sigmas.sigma_value_for_node(b), 0.0);
}
