use icentral_errors::BetweennessCentralityError;
use icentral_graph_interface::ConnectNodeIds;
use icentral_mock::{paper_edges_for_dachshund, GraphMock};
use icentral_nodeid::NodeId;
use renew_traits::InitWithSize;
use std::collections::HashSet;

#[derive(Default)]
struct RecordedGraph {
    size: usize,
    edges: Vec<(usize, usize)>,
    reject: Option<(usize, usize)>,
}

impl InitWithSize for RecordedGraph {
    fn init_size(&mut self, num_nodes: usize) {
        self.size = num_nodes;
        self.edges.clear();
    }
}

impl ConnectNodeIds for RecordedGraph {
    fn connect_nodeids(
        &mut self,
        src: NodeId,
        dst: NodeId,
    ) -> Result<(), BetweennessCentralityError> {
        assert!(src.val() < self.size && dst.val() < self.size);
        let edge = (src.val(), dst.val());
        if self.reject == Some(edge) {
            return Err(BetweennessCentralityError::NoKey { key: dst.val() });
        }
        self.edges.push(edge);
        Ok(())
    }
}

#[test]
fn paper_fixture_matches_the_exported_edge_list() {
    let mut graph = RecordedGraph::default();
    GraphMock::PaperZero.fill(&mut graph).unwrap();
    assert_eq!(graph.size, 8);
    assert_eq!(graph.edges, paper_edges_for_dachshund());
}

#[test]
fn each_fixture_fills_its_own_graph_shape() {
    let mut graph = RecordedGraph::default();
    for (fixture, nodes, edges) in [
        (GraphMock::Basic, 20, 23),
        (GraphMock::Paper, 9, 9),
        (GraphMock::PaperZero, 8, 8),
    ] {
        fixture.fill(&mut graph).unwrap();
        let distinct: HashSet<_> = graph
            .edges
            .iter()
            .map(|&(a, b)| (a.min(b), a.max(b)))
            .collect();
        assert_eq!(graph.size, nodes);
        assert_eq!(graph.edges.len(), edges);
        assert_eq!(distinct.len(), edges);
    }
}

#[test]
fn fixture_stops_at_the_first_rejected_edge() {
    let mut graph = RecordedGraph {
        reject: Some((0, 3)),
        ..Default::default()
    };
    let result = GraphMock::PaperZero.fill(&mut graph);
    assert!(matches!(result, Err(BetweennessCentralityError::NoKey { key: 3 })));
    assert_eq!(graph.size, 8);
    assert_eq!(graph.edges, [(0, 1)]);
}
