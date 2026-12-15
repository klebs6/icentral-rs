// ---------------- [ File: icentral-graph/src/find_muc_mcb.rs ]
crate::ix!();

impl<GH> FindMucMcb<GH> for Graph<GH> 
where GH
: GetEdges
+ CreateNamedEmpty
+ Debug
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
    fn find_muc_mcb(&mut self) 
    -> Result<(),BetweennessCentralityError>
    {
        self.reset_muc_index();
        self.mcb_find();
        let cycles = self.mcb.read().unwrap_or_else(|error| error.into_inner()).cycles().clone();
        let mcb_cycle_vec_len = cycles.len();

        let visit_markers_name = name![self.name(), "find_muc_mcb::visit_markers"];

        let mut visit_markers = VisitMarkers::new(mcb_cycle_vec_len,visit_markers_name);

        let cycle_graph_name = name![
            self.name(), 
            "find_muc_mcb::cycle_graph"
        ];

        let cycle_graph = GH::new_from_cycle_vec(
            &cycles,
            cycle_graph_name
        );

        debug!("{:?}", cycle_graph);

        for idx in NodeIdRange::new(0,mcb_cycle_vec_len) {

            if visit_markers.unvisited(idx) {

                self.find_muc_mcb_for_cycle(
                    idx,
                    &cycle_graph,
                    &mut visit_markers
                )?;
            }
        }

        self.create_single_vertex_mucs();

        self.find_conn_verts()?;

        self.try_find_all_muc_subgraphs()?;

        self.muc_index_current = true;
        Ok(())
    }

    fn find_muc_mcb_for_cycle(
        &mut self, 
        src:           NodeId, 
        cycle_graph:   &GH, 
        visit_markers: &mut VisitMarkers) 
    -> Result<(),BetweennessCentralityError>
    {
        let mut muc = MinimumUnionCycle::<GH>::default();
        muc.set_id(self.mucs.len());

        let basis = self.mcb.read().unwrap_or_else(|error| error.into_inner());
        let mut discovered = HashSet::from([src]);
        let queue_name = name![self.name(),"find_muc_mcb_for_cycle::queue"];
        let mut queue = NodeIdQueue::new(src, queue_name);

        while let Some(node) = queue.dequeue() {
            let cycle = basis.cycles().get(node.val())
                .ok_or_else(|| BetweennessCentralityError::no_key(node.val()))?;
            for edge in cycle.edges() {
                muc.insert_edge(edge)?;
            }
            for neighbor in cycle_graph.neighbors(node) {
                if neighbor.val() >= basis.num_cycles() {
                    return Err(BetweennessCentralityError::no_key(neighbor.val()));
                }
                if visit_markers.unvisited(neighbor) && discovered.insert(neighbor) {
                    queue.enqueue(neighbor);
                }
            }
        }

        for node in muc.mapped_nodes() {
            self.nodes_to_mucs.set_mucid_for_node(node, muc.id());
        }
        for cycle_id in discovered {
            visit_markers.visit(cycle_id);
        }
        self.mucs.push(muc);

        Ok(())
    }
}
