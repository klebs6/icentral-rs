// ---------------- [ File: icentral-graph/src/remove_edge.rs ]
crate::ix!();

impl<GH> RemoveEdge for Graph<GH> {
    fn remove_edge(&mut self, edge: &Edge) -> Result<(), BetweennessCentralityError> {
        debug!("in {}, removing edge {}", self.name(), edge);

        let rev = edge.reversed();
        if !self.edges.has_edge(edge) && !self.edges.has_edge(&rev) {
            return Ok(());
        }

        self.edges.remove_edge(&edge);
        self.edges.remove_edge(&rev);

        debug!("src nbrs {:#?}", self.nodes_map.neighbors(edge.src));
        debug!("dst nbrs {:#?}", self.nodes_map.neighbors(edge.dst));

        self.nodes_map.unlink_edge(edge);
        self.bc_computed = false;
        self.muc_index_current = false;

        Ok(())
    }
}
