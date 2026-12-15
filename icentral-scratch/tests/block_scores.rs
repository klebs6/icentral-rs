use icentral_edge::Edge;
use icentral_edges::InsertEdge;
use icentral_graph_hash::GraphHash;
use icentral_nodeid::NodeId;
use icentral_scores::BetweennessScores;
use icentral_scratch::BiconnectedComponentsScratch;
use renew_traits::CreateNamedEmpty;

#[test]
fn scratch_scores_preserve_sparse_ids_and_count_external_branches() {
    let mut block = BiconnectedComponentsScratch::<GraphHash>::empty("block");
    for (a, b) in [(2, 5), (5, 9)] {
        block
            .bcc_subgraph_mut()
            .insert_edge(&Edge::new_with_ids(a, b))
            .unwrap();
    }
    block.bcc_fast_subgraph_reset_with_graphhash();
    let attachment = block.bcc_fast_subgraph_label_map_outin(NodeId::from(9));
    block.map_articulation_point(attachment, &vec![1, 1]);

    let mut scores = BetweennessScores::empty_mapped("scores");
    scores.set_score_for_node(NodeId::from(12), 8.0);
    block.compute_bc(&mut scores, None).unwrap();
    assert_eq!(
        [2, 5, 9, 12].map(|vertex| scores.score_for_node(NodeId::from(vertex))),
        [0.0, 3.0, 5.0, 8.0],
    );
}

#[test]
fn reverse_pass_splits_tied_paths_on_repeated_runs() {
    let mut block = BiconnectedComponentsScratch::<GraphHash>::empty("square");
    for (a, b) in [(2, 5), (5, 9), (9, 13), (13, 2)] {
        block
            .bcc_subgraph_mut()
            .insert_edge(&Edge::new_with_ids(a, b))
            .unwrap();
    }
    block.bcc_fast_subgraph_reset_with_graphhash();
    let mut scores = BetweennessScores::empty_mapped("scores");
    for _ in 0..2 {
        block.compute_bc(&mut scores, None).unwrap();
        assert_eq!(
            [2, 5, 9, 13].map(|vertex| scores.score_for_node(NodeId::from(vertex))),
            [0.5; 4],
        );
    }
}
