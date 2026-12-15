// ---------------- [ File: icentral-graph/src/insert_edge.rs ]
crate::ix!();

impl<GH> InsertEdge for Graph<GH> {
    fn insert_edge(&mut self, edge: &Edge) -> Result<(), BetweennessCentralityError> {
        self.insert_edge_if_absent(edge);
        Ok(())
    }
}

impl<GH> Graph<GH> {
    pub(crate) fn insert_edge_if_absent(&mut self, edge: &Edge) {
        debug!("in {}, inserting edge {} into graph", self.name(), edge);

        let rev = edge.reversed();

        if self.edges.has_edge(edge) || self.edges.has_edge(&rev) {
            return;
        }

        self.edges.insert_edge(rev);

        self.nodes_map.add_edge(edge);
        self.bc_computed = false;
        self.muc_index_current = false;
    }
}
