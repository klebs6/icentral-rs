use icentral_3p::{delegate, paste};
use icentral_edge::Edge;
use icentral_errors::BetweennessCentralityError;
use icentral_graph_interface::delegate_to_graphhash;
use icentral_nodeid::NodeId;

#[derive(Default)]
struct GraphFixture {
    edge: Option<Edge>,
    source: Option<NodeId>,
}

impl GraphFixture {
    fn insert_edge(&mut self, edge: &Edge) -> Result<(), BetweennessCentralityError> {
        if self.edge.is_some() {
            return Err(BetweennessCentralityError::DuplicateEdgeInsertion { edge: *edge });
        }
        self.edge = Some(*edge);
        Ok(())
    }

    fn remove_edge(&mut self, edge: &Edge) -> Result<(), BetweennessCentralityError> {
        if self.edge != Some(*edge) {
            return Err(BetweennessCentralityError::no_key(edge.src.val()));
        }
        self.edge = None;
        Ok(())
    }

    fn init_dbg_iteration(&mut self, source: NodeId) {
        self.source = Some(source);
    }

    fn dbg_iteration_step(
        &mut self,
        nodes: &mut Vec<NodeId>,
    ) -> Result<(), BetweennessCentralityError> {
        nodes.extend(self.source);
        Ok(())
    }

    fn parents_for_node(&self, node: NodeId) -> Vec<NodeId> {
        match (self.edge, self.source) {
            (Some(edge), Some(src)) if edge.src == src && edge.dst == node => vec![src],
            (Some(edge), Some(src)) if edge.dst == src && edge.src == node => vec![src],
            _ => Vec::new(),
        }
    }

    fn mapped_nodes(&self) -> Vec<NodeId> {
        self.edge
            .map_or_else(Vec::new, |edge| vec![edge.src, edge.dst])
    }

    fn num_nodes(&self) -> usize {
        2 * self.num_edges()
    }

    fn num_edges(&self) -> usize {
        usize::from(self.edge.is_some())
    }

    fn find_pruning_counts_exp(
        &mut self,
        src: NodeId,
        dst: NodeId,
    ) -> Result<(i32, i32, i32), BetweennessCentralityError> {
        let nodes = self.mapped_nodes();
        for node in [src, dst] {
            if !nodes.contains(&node) {
                return Err(BetweennessCentralityError::no_key(node.val()));
            }
        }
        Ok((0, 0, 2))
    }

    fn sigma_value_for_node(&self, node: NodeId) -> f64 {
        if self.source == Some(node) || !self.parents_for_node(node).is_empty() {
            1.0
        } else {
            0.0
        }
    }

    fn pair_dependency_for_node(&self, node: NodeId) -> f64 {
        if self.source == Some(node) && self.mapped_nodes().contains(&node) {
            1.0
        } else {
            0.0
        }
    }

    fn has_edge(&self, edge: &Edge) -> bool {
        self.edge == Some(*edge)
    }
}

#[derive(Default)]
struct Wrapper {
    graph: GraphFixture,
}

impl Wrapper {
    delegate_to_graphhash!(graph);
}

#[test]
fn delegates_graph_mutations_queries_and_errors() {
    let mut wrapper = Wrapper::default();
    let edge = Edge::new_with_ids(5, 8);
    wrapper.graph_insert_edge(&edge).unwrap();
    assert_eq!(wrapper.graph_num_nodes(), 2);
    assert_eq!(wrapper.graph_num_edges(), 1);
    assert_eq!(wrapper.graph_mapped_nodes(), [edge.src, edge.dst]);
    assert!(wrapper.graph_has_edge(&edge));
    assert!(matches!(
        wrapper.graph_insert_edge(&edge),
        Err(BetweennessCentralityError::DuplicateEdgeInsertion { edge: attempted }) if attempted == edge
    ));

    let mut popped = Vec::new();
    wrapper.graph_init_dbg_iteration(edge.src);
    wrapper.graph_dbg_iteration_step(&mut popped).unwrap();
    assert_eq!(popped, [edge.src]);

    wrapper.graph_remove_edge(&edge).unwrap();
    assert!(!wrapper.graph_has_edge(&edge));
    assert!(wrapper.graph_remove_edge(&edge).is_err());
}

#[test]
fn delegates_traversal_state_and_pruning_errors() {
    let mut wrapper = Wrapper::default();
    let edge = Edge::new_with_ids(5, 8);
    wrapper.graph_insert_edge(&edge).unwrap();
    for (src, dst) in [(edge.src, edge.dst), (edge.dst, edge.src)] {
        wrapper.graph_init_dbg_iteration(src);
        assert!(wrapper.graph_parents_for_node(src).is_empty());
        assert_eq!(wrapper.graph_parents_for_node(dst), [src]);
        assert_eq!(wrapper.graph_sigma_value_for_node(dst), 1.0);
        assert_eq!(wrapper.graph_pair_dependency_for_node(src), 1.0);
        assert_eq!(wrapper.graph_pair_dependency_for_node(dst), 0.0);
        assert_eq!(wrapper.graph_find_pruning_counts_exp(src, dst).unwrap(), (0, 0, 2));
    }
    assert!(matches!(
        wrapper.graph_find_pruning_counts_exp(NodeId::from(13), NodeId::from(17)),
        Err(BetweennessCentralityError::NoKey { key: 13 })
    ));
}
