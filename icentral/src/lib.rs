// ---------------- [ File: icentral/src/lib.rs ]
//! Exact betweenness centrality and incremental updates for undirected graphs.

pub use icentral_brandes::BrandesGraph;
pub use icentral_component::CompType;
pub use icentral_edge::Edge;
pub use icentral_edges::{InsertEdge, RemoveEdge};
pub use icentral_errors::BetweennessCentralityError;
pub use icentral_fast_brandes::fast_brandes_bc;
pub use icentral_graph::Graph;
pub use icentral_graph_hash::GraphHash;
pub use icentral_nodeid::NodeId;
pub use icentral_operation::Operation;
pub use icentral_operation_update::update_bc;
pub use icentral_scores::BetweennessScores;
pub use renew_traits::{CreateNamedEmpty, InitWithSize};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_scores_follow_an_incremental_edit() {
        let mut graph = Graph::<GraphHash>::empty("path");
        graph.init_size(4);
        for (u, v) in [(0, 1), (1, 2), (2, 3)] {
            graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
        }
        let mut updated = fast_brandes_bc(&graph).unwrap();
        let edge = Edge::new_with_ids(0, 2);
        update_bc(
            &mut updated,
            &mut graph,
            CompType::BiconnectedComponent,
            edge,
            Some(2),
            None,
        )
        .unwrap();
        graph.insert_edge(&edge).unwrap();
        let recomputed = fast_brandes_bc(&graph).unwrap();
        for (node, expected) in [0.0, 0.0, 2.0, 0.0].into_iter().enumerate() {
            let node = NodeId::from(node);
            assert_eq!(updated.score_for_node(node), expected);
            assert_eq!(recomputed.score_for_node(node), expected);
        }
    }
}
