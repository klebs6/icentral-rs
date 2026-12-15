// ---------------- [ File: icentral-graph/src/init_with_size.rs ]
crate::ix!();
   
impl<GH> InitWithSize for Graph<GH> {

    fn init_size(&mut self, num_nodes: usize)  {
        
        info!("in {}, init_size: {}", self.name(), num_nodes);

        self.nodes_map = NeighborsMap::new(num_nodes, &format!("{}.nodes_map", self.name()));

        self.edges.clear();
        self.mucs.clear();
        *self.mcb.get_mut().unwrap_or_else(|error| error.into_inner()) = MinimumCycleBasis::empty();
        self.nodes_to_mucs = MucIdMap::empty_indexed(&format!("{}.nodes_to_mucs", self.name()));
        self.nodes_to_mucs.reinit(num_nodes);

        let name = format!("{}.visit_markers", self.name());
        self.reset_traversal_state(VisitMarkers::new(num_nodes, &name));
    }
}
