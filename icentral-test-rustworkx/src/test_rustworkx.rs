// ---------------- [ File: icentral-test-rustworkx/src/test_rustworkx.rs ]
crate::ix!();

#[test]
fn unnormalized_brandes_matches_rustworkx_for_all_simple_graphs_through_five_vertices() {
    use icentral_brandes::brandes_betweenness_centrality;
    use icentral_edge::Edge;
    use icentral_edges::InsertEdge;
    use icentral_graph::Graph;
    use icentral_graph_hash::GraphHash;
    use icentral_nodeid::NodeId;
    use renew_traits::{CreateNamedEmpty, InitWithSize};
    use rustworkx_core::centrality::betweenness_centrality;
    use rustworkx_core::petgraph::graph::UnGraph;

    for vertex_count in 0..=5 {
        let pairs: Vec<_> = (0..vertex_count)
            .flat_map(|u| (u + 1..vertex_count).map(move |v| (u, v)))
            .collect();

        for mask in 0..1usize << pairs.len() {
            let mut oracle = UnGraph::<usize, ()>::default();
            let handles: Vec<_> = (0..vertex_count).map(|id| oracle.add_node(id)).collect();
            let mut graph = Graph::<GraphHash>::empty("exhaustive simple graph");
            graph.init_size(vertex_count);
            for (bit, &(u, v)) in pairs.iter().enumerate() {
                if mask & (1 << bit) != 0 {
                    oracle.add_edge(handles[u], handles[v], ());
                    graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
                }
            }

            let expected = betweenness_centrality(&oracle, false, false, 50);
            let scores = brandes_betweenness_centrality(&graph).unwrap();
            assert_eq!(scores.len(), expected.len());
            for (i, reference) in expected.into_iter().enumerate() {
                let actual = scores.score_for_node(NodeId::from(i));
                let reference = reference.unwrap();
                assert!(
                    (actual - reference).abs() < 1e-12,
                    "graph ({vertex_count}, {mask:#b}), vertex {i}: iCentral={actual}, rustworkx={reference}"
                );
            }
        }
    }
}
