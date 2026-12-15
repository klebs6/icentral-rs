// ---------------- [ File: icentral-graph/src/merge_muc_cycle.rs ]
crate::ix!();

impl<GH> MergeMucCycle<GH> for Graph<GH> 

where GH
: GetConnectedComponentSizes
+ CreateNamedEmpty
+ ExtendWith<GH, Error = BetweennessCentralityError>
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
    /**
      | add all the edges in cycle to muc
      |
      */
    fn merge_muc_cycle(
        &mut self, 
        muc:   &mut MinimumUnionCycle<GH>,
        cycle: &Cycle)  {
        
        if let Err(error) = muc.try_insert_cycle(cycle) {
            error!("could not merge a cycle into MUC {}: {error:?}", muc.id());
            return;
        }
        for edge in cycle.edges() {
            self.nodes_to_mucs.set_mucid_for_node(edge.src, muc.id());
            self.nodes_to_mucs.set_mucid_for_node(edge.dst, muc.id());
        }
    }
}
