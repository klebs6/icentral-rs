use icentral_edge::Edge;
use icentral_edges::InsertEdge;
use icentral_graph_hash::GraphHash;
use icentral_graph_interface::InsertNode;
use icentral_muc::MinimumUnionCycle;
use icentral_nodeid::NodeId;
use icentral_scores::BetweennessScores;
use renew_traits::CreateNamedEmpty;
use std::sync::Arc;

fn scores_for(scores: &BetweennessScores, nodes: [usize; 3]) -> [f64; 3] {
    nodes.map(|node| scores.score_for_node(NodeId::from(node)))
}

#[test]
fn sparse_muc_insertion_respects_external_attachment() {
    let mut internal = GraphHash::empty("internal path");
    internal.insert_edge(&Edge::new_with_ids(2, 5)).unwrap();
    internal.insert_edge(&Edge::new_with_ids(5, 9)).unwrap();

    let mut external = GraphHash::empty("external leaf");
    external.insert_node(NodeId::from(12));

    let mut muc = MinimumUnionCycle::default();
    muc.set_muc_subgraph(internal);
    muc.insert_conn_vertex(NodeId::from(9), NodeId::from(12))
        .unwrap();
    muc.insert_subgraph(NodeId::from(9), Arc::new(external));

    let connections = muc.connection_vertices().unwrap();
    assert_eq!(connections.len(), 1);
    assert_eq!(connections[0].id(), NodeId::from(9));
    assert_eq!(connections[0].attachment_size(), 1);

    let mut scores = BetweennessScores::empty_mapped("incremental");
    muc.compute_bc(&mut scores, None).unwrap();
    assert_eq!(scores_for(&scores, [2, 5, 9]), [0.0, 2.0, 2.0]);

    muc.insert_edge(&Edge::new_with_ids(2, 9)).unwrap();
    muc.compute_bc_inc(&mut scores, NodeId::from(2), NodeId::from(9), None)
        .unwrap();
    assert_eq!(scores_for(&scores, [2, 5, 9]), [0.0, 0.0, 2.0]);

    let mut recomputed = BetweennessScores::empty_mapped("recomputed");
    muc.compute_bc(&mut recomputed, None).unwrap();
    assert_eq!(
        scores_for(&scores, [2, 5, 9]),
        scores_for(&recomputed, [2, 5, 9])
    );
}
