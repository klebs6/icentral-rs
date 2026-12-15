// ---------------- [ File: icentral-test-update/src/test_update_bc_mem.rs ]
crate::ix!();

#[test]
fn cached_traversal_keeps_scores_current_across_insertions(
) -> Result<(), icentral_errors::BetweennessCentralityError> {
    use icentral_bc_mem::BcMemWorkspace;
    use icentral_calculate_bc_mem::update_bc_mem;
    use icentral_component::Component;
    use icentral_edge::Edge;
    use icentral_edges::InsertEdge;
    use icentral_graph::Graph;
    use icentral_graph_hash::GraphHash;
    use icentral_nodeid::NodeId;
    use icentral_scores::BetweennessScores;
    use icentral_workspace_map::WorkspaceMap;
    use renew_traits::CreateNamedEmpty;

    let mut graph = Graph::<GraphHash>::empty("four-vertex path");
    for (u, v) in [(0, 1), (1, 2), (2, 3)] {
        graph.insert_edge(&Edge::new_with_ids(u, v))?;
    }
    let mut scores = BetweennessScores::new(4, "initial path scores");
    for i in [1, 2] {
        scores.set_score_for_node(NodeId::from(i), 2.0);
    }

    let component = Component::new_from_graph_ref(&graph, "initial graph");
    let mut workspaces = WorkspaceMap::new(4, "per-source state");
    workspaces.bbfs(None, &component);
    let mut workspace = BcMemWorkspace::empty("incremental state");
    for ((u, v), expected) in [
        ((0, 2), [0.0, 0.0, 2.0, 0.0]),
        ((0, 3), [0.5, 0.0, 0.5, 0.0]),
    ] {
        let edge = Edge::new_with_ids(u, v);
        update_bc_mem(&mut workspace, &mut scores, &graph, edge, &mut workspaces)?;
        graph.insert_edge(&edge)?;
        assert_eq!(
            [0, 1, 2, 3].map(|i| scores.score_for_node(NodeId::from(i))),
            expected
        );
    }
    Ok(())
}
