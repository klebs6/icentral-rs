// ---------------- [ File: icentral-subgraph/src/accessors.rs ]
crate::ix!();

impl GetEdges for SubGraph {

    fn edges(&self) -> &Edges {
        &self.edges
    }
}

impl GetNodes for SubGraph {

    fn nodes(&self) -> &NeighborsMap {
        &self.nodes_map
    }
}

impl Named for SubGraph {

    fn name(&self) -> Cow<'_,str> {
        Cow::Borrowed(&self.name)
    }
}

impl MappedNodes for SubGraph {
    fn mapped_nodes(&self) -> Vec<NodeId> {
        self.nodes_map.mapped_nodes()
    }
}

impl GetNodeIdRange for SubGraph {
    fn nodeid_range(&self) -> Vec<NodeId> {
        self.nodes_map.nodeid_range()
    }
}

impl NumNodes for SubGraph {

    fn num_nodes(&self) -> usize {
        self.nodes_map.len()
    }
}

impl GetNeighborsForNode for SubGraph {

    fn neighbors(&self, node: NodeId) -> Neighbors {
        self.nodes_map.neighbors(node)
    }
}
