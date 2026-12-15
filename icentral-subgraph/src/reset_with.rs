// ---------------- [ File: icentral-subgraph/src/reset_with.rs ]
crate::ix!();

impl<G: NumNodes + GetNodeIdRange + GetNeighborsForNode + GetEdges> ResetWith<G> for SubGraph {
    fn reset_with(&mut self, graph: &G) {
        let labels = LabelMap::from_nodes(graph.nodeid_range(), &format!("{}.label_map", self.name));
        self.nodes_map.reinit(labels.len());
        for local in NodeIdRange::new(0, labels.len()) {
            let neighbors = graph.neighbors(labels.inout(local))
                .into_iter()
                .map(|neighbor| labels.outin(neighbor))
                .collect();
            self.nodes_map.set_neighbors(local, neighbors);
        }
        self.edges = Edges::new_remapped(&labels, graph, &format!("{}.edges", self.name));
        self.label_map = labels;
        self.reinit_maps();
        self.stack.clear();
        while self.queue.dequeue().is_some() {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SparseGraph(NeighborsMap, Edges);

    impl NumNodes for SparseGraph {
        fn num_nodes(&self) -> usize {
            self.0.len()
        }
    }

    impl GetNodeIdRange for SparseGraph {
        fn nodeid_range(&self) -> Vec<NodeId> {
            self.0.nodeid_range()
        }
    }

    impl GetNeighborsForNode for SparseGraph {
        fn neighbors(&self, node: NodeId) -> Vec<NodeId> {
            self.0.neighbors(node)
        }
    }

    impl GetEdges for SparseGraph {
        fn edges(&self) -> &Edges {
            &self.1
        }
    }

    #[test]
    fn reset_discards_traversal_state_and_keeps_sparse_labels_and_isolates() {
        let mut source = SparseGraph(NeighborsMap::empty_mapped("sparse source"), Edges::empty("source edges"));
        let [a, b, c] = [13, 29, 84].map(NodeId::from);
        source.0.set_neighbors(a, vec![b]);
        source.0.set_neighbors(b, vec![a]);
        source.0.set_neighbors(c, Vec::new());
        source.1.insert_edge(Edge::new(a, b));

        let mut subgraph = SubGraph::empty("reused subgraph");
        subgraph.reset_with(&source);
        let [local_a, local_b, local_c] = [0, 1, 2].map(NodeId::from);
        assert_eq!(subgraph.label_map_outin(a), local_a);
        assert_eq!(subgraph.label_map_inout(local_c), c);
        assert_eq!(subgraph.neighbors(local_a), vec![local_b]);
        assert!(subgraph.neighbors(local_c).is_empty());

        subgraph.queue.enqueue(local_a);
        subgraph.path_counts.set_path_count_for_node(local_a, 42);
        source.0.set_neighbors(a, Vec::new());
        source.0.set_neighbors(b, Vec::new());
        source.1.clear();
        subgraph.reset_with(&source);
        assert!(subgraph.queue.dequeue().is_none());
        assert_eq!(subgraph.path_counts.path_count_for_node(local_a), 0);
        assert!(subgraph.neighbors(local_a).is_empty());
        assert_eq!(subgraph.num_nodes(), 3);
    }
}
