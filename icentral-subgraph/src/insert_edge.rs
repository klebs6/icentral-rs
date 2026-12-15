// ---------------- [ File: icentral-subgraph/src/insert_edge.rs ]
crate::ix!();

impl InsertEdge for SubGraph {

    fn insert_edge(&mut self, edge: &Edge) 
    -> Result<(),BetweennessCentralityError> 
    {
        self.insert_edge_between_nodes(edge.src, edge.dst)
    }
}

impl InsertEdgeBetweenNodes for SubGraph {

    fn insert_edge_between_nodes(&mut self, 
        src: NodeId,
        dst: NodeId) 
    -> Result<(),BetweennessCentralityError> 
    {
        if !self.edges.connects(src,dst)
        {
            self.edges.insert_edge(Edge::new(src, dst));

            self.nodes_map.add_neighbor(src,dst);
            self.nodes_map.add_neighbor(dst,src);
        }

        Ok(())
    }
}
