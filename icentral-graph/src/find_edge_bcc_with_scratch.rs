// ---------------- [ File: icentral-graph/src/find_edge_bcc_with_scratch.rs ]
crate::ix!();

impl<GH> FindEdgeBccWithScratch<GH> for Graph<GH> 

where GH
: DebugIterationStep
+ FindPruningCounts
+ GetEdges
+ GetNeighborsForNode
+ GetNodeIdRange
+ GetSigmaValueForNode
+ HasEdge
+ InitDebugIteration
+ InsertEdge
+ MappedNodes
+ NumEdges
+ NumNodes
+ PairDependencyForNode
+ ParentsForNode
+ RemoveEdge
+ BccGraphHashInterface
{
    fn find_edge_bcc_with_scratch(
        &mut self,
        bcc: &mut BiconnectedComponentsScratch<GH>,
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
        bcc.set_articulation_point_map(local_attachments);
        Ok(())
    }

    fn find_edge_bcc_with_scratch_step(
        &mut self,
        vertex: NodeId,
        bcc: &mut BiconnectedComponentsScratch<GH>,
        _edge: &Edge,
    ) -> Result<(), BetweennessCentralityError> {
        let mut visited = bcc.bcc_subgraph().nodeid_range().into_iter().collect();
        let sizes = self.gather_bcc_attachment_sizes(vertex, &mut visited, &mut Vec::new());
        bcc.map_articulation_point(vertex, &sizes);
        Ok(())
    }
}
