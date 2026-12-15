// ---------------- [ File: icentral-graph/src/create_and_push_new_muc.rs ]
crate::ix!();

impl<GH> CreateAndPushNewMuc for Graph<GH> 

where GH
: ExtendWith<GH,Error=BetweennessCentralityError> 
+ GetConnectedComponentSizes 
+ GetEdges
+ GetNeighborsForNode
+ GetNodeIdRange
+ HasMapForNode
+ InsertEdge
+ CreateNamedEmpty
+ InsertNode
+ MappedNodes
+ NumEdges
+ NumNodes
{
    type Error = BetweennessCentralityError;

    fn create_and_push_new_muc(
        &mut self, 
        shortest_path: &Vec<NodeId>,
        edge:          &Edge, 
        src_muc_id:    MinimumUnionCycleId,
        dst_muc_id:    MinimumUnionCycleId)
    -> Result<MinimumUnionCycleId,Self::Error>
    {
        let mut new_muc = MinimumUnionCycle::<GH>::default();
        new_muc.set_id(self.mucs.len());

        let membership = |node: NodeId| {
            self.nodes_to_mucs.get(node)
                .ok_or_else(|| BetweennessCentralityError::no_key(node.val()))
        };
        if membership(edge.src)? != src_muc_id || membership(edge.dst)? != dst_muc_id {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: format!("MUC IDs do not match the endpoints of {edge:?}"),
            });
        }

        let mut merged_ids = Vec::new();
        let mut visited = HashSet::new();
        let ids = [Ok(dst_muc_id), Ok(src_muc_id)].into_iter()
            .chain(shortest_path.iter().copied().map(membership));
        for id in ids {
            let id = id?;
            if visited.insert(id) {
                let existing = self.mucs.get(id.val())
                    .filter(|muc| muc.is_valid())
                    .ok_or_else(|| BetweennessCentralityError::no_key(id.val()))?;
                new_muc.extend_with(existing)?;
                merged_ids.push(id);
            }
        }
        new_muc.insert_edge(edge)?;

        let id = new_muc.id();
        for node in new_muc.mapped_nodes() {
            self.nodes_to_mucs.set_mucid_for_node(node, id);
        }
        for merged in merged_ids {
            self.mucs[merged.val()].invalidate();
        }
        self.mucs.push(new_muc);

        Ok(id)
    }
}
