use icentral_component::CompType;
use icentral_edge::Edge;
use icentral_edges::{GetEdges, InsertEdge};
use icentral_graph::Graph;
use icentral_graph_hash::GraphHash;
use icentral_nodeid::NodeId;
use icentral_operation::Operation;
use icentral_operation_update::update_bc;
use icentral_scores::BetweennessScores;
use renew_traits::CreateNamedEmpty;

#[path = "../../icentral-alg/tests/support/connected.rs"]
mod oracle;

pub fn verify_case(n: usize, old: &[(usize, usize)], edited: (usize, usize), op: Operation) {
    let baseline = oracle::graph_scores(n, old);
    let expected_delta = oracle::bcc_expected_delta(n, old, edited, op);
    let expected: Vec<_> = baseline.iter().zip(expected_delta)
        .map(|(original, delta)| original + delta)
        .collect();
    for (src, dst) in [edited, (edited.1, edited.0)] {
        let mut graph = Graph::<GraphHash>::empty("wrapper graph");
        let mut scores = BetweennessScores::new(n, "wrapper scores");
        for (v, &score) in baseline.iter().enumerate() {
            let id = NodeId::from(v);
            graph.set_neighbors(id, Vec::new());
            scores.set_score_for_node(id, score);
        }
        for &(u, v) in old {
            graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
        }

        let adjacency_before: Vec<_> = (0..n).map(|v| graph.neighbors(NodeId::from(v))).collect();
        let edges_before = graph.edges().clone();
        update_bc(
            &mut scores,
            &mut graph,
            CompType::BiconnectedComponent,
            Edge::new_with_ids(src, dst),
            Some(1),
            Some(op),
        ).unwrap();
        let actual: Vec<_> = (0..n).map(|v| scores.score_for_node(NodeId::from(v))).collect();
        assert!(oracle::agrees(&actual, &expected),
            "{op:?} {src}-{dst} in {old:?}: got {actual:?}, expected {expected:?}");
        assert_eq!(graph.edges().len(), edges_before.len());
        for edge in edges_before.iter() {
            assert!(graph.edges().connects(edge.src, edge.dst),
                "score update lost graph edge {edge:?}");
        }
        for (v, neighbors) in adjacency_before.iter().enumerate() {
            assert_eq!(&graph.neighbors(NodeId::from(v)), neighbors);
        }
    }
}

pub fn verify_matrix() {
    let mut checked = 0;
    oracle::connected_edits(|n, old, edited, op| {
        verify_case(n, old, edited, op);
        checked += 1;
    });
    assert_eq!(checked, 6_454);
    println!("Production BCC wrapper, {checked} edits in both endpoint orientations: all matched");
}

#[cfg(not(test))]
fn main() {
    verify_matrix();
}
