// ---------------- [ File: icentral-match/src/match_dachshund.rs ]
crate::ix!();

use lib_dachshund::dachshund::simple_undirected_graph::SimpleUndirectedGraph;
use lib_dachshund::dachshund::graph_builder_base::GraphBuilderBase;
use lib_dachshund::dachshund::error::{CLQError, CLQResult};
use lib_dachshund::dachshund::simple_undirected_graph_builder::SimpleUndirectedGraphBuilder;
use lib_dachshund::dachshund::graph_base::GraphBase;
use lib_dachshund::dachshund::algorithms::betweenness::Betweenness;

pub fn graph_for_dachshund(adjacency_list: Vec<(usize, usize)>) -> CLQResult<SimpleUndirectedGraph> {
    let nodes = adjacency_list
        .into_iter()
        .map(|(left, right)| Ok((i64::try_from(left)?, i64::try_from(right)?)))
        .collect::<Result<Vec<_>, std::num::TryFromIntError>>()
        .map_err(|_| CLQError::from("node ID exceeds Dachshund's signed 64-bit range"))?;
    SimpleUndirectedGraphBuilder {}.from_vector(nodes)
}

pub fn golden_betweenness_scores_for_paper_via_dachshund()
{
    let adjacency_list = paper_edges_for_dachshund();

    let graph = graph_for_dachshund(adjacency_list).unwrap();

    let bet = graph.get_node_betweenness().unwrap();

    debug!("{}",   graph.nodes.len());
    debug!("{}",   graph.count_edges());
    debug!("{:?}", bet);
}

pub fn assert_dachshund_result_matches_betweenness_result(
    dachshund_bet: HashMap<lib_dachshund::NodeId,f64>, 
    scores:        BetweennessScores)
{
    assert_eq!(dachshund_bet.len(), scores.len(), "score count mismatch");
    for (node, dachshund_score) in &dachshund_bet {

        let node = nodeid![usize::try_from(node.value()).unwrap()];

        let betweenness_score = scores.score_for_node(node);

        debug!(
            "node={}, dachshund_score={}, betweenness_score={}", 
            node, 
            dachshund_score, 
            betweenness_score
        );

        assert!(
            (*dachshund_score - betweenness_score).abs() < 0.0001,
            "node {node}: Dachshund returned {dachshund_score}, iCentral returned {betweenness_score}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paper_fixture_matches_known_scores() {
        let graph = graph_for_dachshund(paper_edges_for_dachshund()).unwrap();
        let scores = graph.get_node_betweenness().unwrap();
        let expected = [1.5, 1.5, 12.5, 11.5, 0.0, 6.0, 0.0, 0.0];
        let mut reference = BetweennessScores::new(expected.len(), "paper");
        for (node, score) in expected.into_iter().enumerate() {
            reference.set_score_for_node(NodeId::from(node), score);
        }
        assert_dachshund_result_matches_betweenness_result(scores, reference);
    }

    #[test]
    fn preserves_sparse_labels_and_reversed_edge_endpoints() {
        let graph = graph_for_dachshund(vec![(20, 7), (34, 20)]).unwrap();
        let per_node = graph.get_node_betweenness().unwrap();
        let mut scores: Vec<_> = per_node
            .into_iter()
            .map(|(node, score)| (node.value(), score))
            .collect();
        scores.sort_unstable_by_key(|&(node, _)| node);
        assert_eq!(scores, [(7, 0.0), (20, 1.0), (34, 0.0)]);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn rejects_out_of_range_labels() {
        assert!(graph_for_dachshund(vec![(usize::MAX, 1)]).is_err());
    }
}
