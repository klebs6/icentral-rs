// ---------------- [ File: icentral-graph/src/subtract_edge.rs ]
crate::ix!();

impl<GH> SubtractEdge for Graph<GH> 
where GH
: GetConnectedComponentSizes
+ ExtendWith<GH>
+ GetEdges
+ GetNeighborsForNode
+ GetNodeIdRange
+ HasMapForNode
+ InsertEdge
+ InsertNode
+ MappedNodes
+ NumEdges
+ NumNodes
{
    fn simple_subtract_edge_and_update_mucs(&mut self, edge: &Edge) 
    {
        register_conn_edge(&self.nodes_to_mucs, &mut self.mucs, edge);
    }

    fn maybe_simple_subtract_edge_and_update_mucs(
        &mut self, 
        edge:          &Edge,
        all_muc_edges: &Edges) 
    {
        let edge_r = edge.reversed();

        if !all_muc_edges.has_edge(&edge)
        && !all_muc_edges.has_edge(&edge_r)
        {
            self.simple_subtract_edge_and_update_mucs(edge);
        }
    }

    fn do_simple_subtraction_of_edges_and_update_mucs(
        &mut self, 
        all_muc_edges: &Edges) 
    {
        for edge in self.edges.iter() {
            if !all_muc_edges.connects(edge.src, edge.dst) {
                register_conn_edge(&self.nodes_to_mucs, &mut self.mucs, edge);
            }
        }
    }
}

fn register_conn_edge<GH>(
    membership: &MucIdMap,
    mucs: &mut [MinimumUnionCycle<GH>],
    bridge: &Edge,
)
where
    GH: GetConnectedComponentSizes
        + ExtendWith<GH>
        + GetEdges
        + GetNeighborsForNode
        + GetNodeIdRange
        + HasMapForNode
        + InsertEdge
        + InsertNode
        + MappedNodes
        + NumEdges
        + NumNodes,
{
    for (node, outside) in [(bridge.src, bridge.dst), (bridge.dst, bridge.src)] {
        let id = membership.mucid_for_node(node);
        if let Err(error) = mucs[id.val()].insert_conn_vertex(node, outside) {
            error!("could not register MUC connection at {node:?}: {error:?}");
        }
    }
}
