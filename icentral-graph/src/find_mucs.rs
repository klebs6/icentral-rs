// ---------------- [ File: icentral-graph/src/find_mucs.rs ]
crate::ix!();

impl<GH> FindMucs for Graph<GH> 

where GH
: GetEdges
+ CreateNamedEmpty
+ Debug
+ BccGraphHashInterface
+ ExtendWith<GH,Error=BetweennessCentralityError>
+ FindConnectedComponents<GH,Error=BetweennessCentralityError>
+ GetConnectedComponentSizes
+ GetNeighborsForNode
+ GetNodeIdRange
+ HasMapForNode
+ InsertEdge
+ InsertNode
+ MappedNodes
+ NewFromCycleVec
+ NewFromGraphRef<Self>
+ NumEdges
+ NumNodes
+ RemoveBridges
{
    /// 1. find bridges
    ///
    /// 2. delete bridges
    ///
    /// 3. find connected components of size >=3
    /// (these are MinimumUnionCycles)
    ///
    fn find_mucs_fast(&mut self) 
    -> Result<(),BetweennessCentralityError> 
    {
        self.reset_muc_index();
        let bridge_vec = icentral_bridge_edges::find_bridge_edges_from_roots(self, self.nodeid_range());

        let mut gh: GH = GH::new_from_graph_ref(&*self, name![self.name(),"find_mucs_fast::gh"]);

        gh.remove_bridges(bridge_vec);

        let conn_comp_vec: Vec<GH> = gh.find_conn_comp()?;

        self.construct_mucs(conn_comp_vec);

        self.construct_single_node_mucs();

        self.find_conn_verts()?;

        self.try_find_all_muc_subgraphs()?;

        self.muc_index_current = true;

        Ok(())
    }

    fn find_mucs(&mut self)  {
        
        //find_muc_mcb();
        if let Err(error) = self.find_mucs_fast() {
            error!("could not construct minimum-union cycles: {error:?}");
        }
    }
}

impl<GH> Graph<GH> {
    pub(crate) fn reset_muc_index(&mut self) {
        self.muc_index_current = false;
        self.mucs.clear();
        self.nodes_to_mucs = MucIdMap::empty_mapped("minimum union cycle membership");
        for node in self.nodeid_range() {
            self.nodes_to_mucs.set_mucid_for_node(node, MinimumUnionCycleId::inf());
        }
    }
}
