// ---------------- [ File: icentral-graph/src/find_muc_subgraphs.rs ]
crate::ix!();

impl<GH> FindMucSubgraphs for Graph<GH> 

where GH
: GetConnectedComponentSizes
+ CreateNamedEmpty
+ ExtendWith<GH,Error=BetweennessCentralityError>
+ GetEdges
+ GetNeighborsForNode
+ GetNodeIdRange
+ GraphHashMucInterface
+ HasMapForNode
+ InsertEdge
+ InsertNode
+ MappedNodes
+ NumEdges
+ NumNodes

{

    /// Prepare external attachment graphs for scoring changes inside a MUC.
    fn find_muc_subgraphs(&mut self, muc_id: MinimumUnionCycleId)
        -> Result<(), BetweennessCentralityError>
    {
        // A singleton has no internal edge to update.
        if self.muc(muc_id).num_nodes() == 1 {
            return Ok(());
        }

        if !self.muc(muc_id).is_valid() {
            return Ok(());
        }

        let mut to_insert = vec![];

        let muc = self.muc(muc_id);

        for item in muc.vertex_map()?.iter() {
            to_insert.push(self.build_graphhash_mapping_for_conn_vertex(item, muc_id)?);
        }

        for (id,g) in to_insert.into_iter() {
            self.mucs[muc_id.val()].insert_subgraph(id,g);
        }

        Ok(())
    }
}
