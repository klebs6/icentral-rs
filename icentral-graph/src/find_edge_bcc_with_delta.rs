// ---------------- [ File: icentral-graph/src/find_edge_bcc_with_delta.rs ]
crate::ix!();

impl<GH> FindEdgeBccWithDelta<GH> for Graph<GH> 

where GH
: ResetWith<GH>
+ RemoveEdge
+ FindSingleSourceShortestPaths
+ MappedNodes
+ NumNodes
+ GetNodeIdRange
+ GetNeighborsForNode
+ ParentsForNode
+ InitDebugIteration
+ DebugIterationStep
+ NumEdges
+ FindPruningCounts
+ HasEdge
+ GetEdges
+ InsertEdge
+ PathCountForNode
+ PairDependencyForNode
+ SetPairDependencyForNode
+ SetSigmaValueForNode
+ GetSigmaValueForNode
+ BccGraphHashInterface
{
    fn find_edge_bcc_with_delta(
        &mut self,
        bcc: &mut BiconnectedComponentsDelta<GH>,
        edge: &Edge,
    ) -> Result<(), BetweennessCentralityError> {
        let mut block = GH::empty("edge biconnected component");
        self.find_edge_bcc_subgraph(&mut block, edge)?;
        let attachments = self.bcc_attachments(&block.nodeid_range());
        *bcc.bcc_subgraph_mut() = block;
        bcc.bcc_fast_subgraph_reset_with_graphhash();

        let mut local_attachments = ArticulationPointMap::empty_mapped("block articulation points");
        for (vertex, sizes) in attachments {
            let local = bcc.bcc_fast_subgraph_label_map_outin(vertex);
            local_attachments.map_articulation_point(local, &sizes);
        }
        bcc.set_delta_articulation_point_map(local_attachments);
        Ok(())
    }

    fn find_edge_bcc_with_delta_step(
        &mut self,
        vertex: NodeId,
        bcc: &mut BiconnectedComponentsDelta<GH>,
        _edge: &Edge,
    ) -> Result<(), BetweennessCentralityError> {
        let mut visited = bcc.bcc_subgraph().nodeid_range().into_iter().collect();
        let sizes = self.gather_bcc_attachment_sizes(vertex, &mut visited, &mut Vec::new());
        bcc.map_delta_articulation_point(vertex, &sizes);
        Ok(())
    }
}
