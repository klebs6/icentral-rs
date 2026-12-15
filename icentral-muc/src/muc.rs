// ---------------- [ File: icentral-muc/src/muc.rs ]
crate::ix!();

pub trait NodeIdToMucId {

    fn nodeid_to_mucid(&self, idx: NodeId) -> MinimumUnionCycleId;
}

#[derive(Debug)]
pub struct ConnectionVertexDescriptor {
    id:                 NodeId,
    subgraph_micentraltude: usize,
}

impl ConnectionVertexDescriptor {
    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn attachment_size(&self) -> usize {
        self.subgraph_micentraltude
    }
}

/// A cycle component and its attached subgraphs used for centrality scoring.
pub struct MinimumUnionCycle<GH> {
    
    conn_vertex_map:     Arc<Mutex<ConnVertexMap>>,
    subgraph_map:        SubGraphMap<GH>,
    muc_subgraph:        GH,
    id:                  MinimumUnionCycleId,

    /**
      | flag to tell if the muc was deleted or
      | not
      |
      */
    valid:               bool,


    /**
      | these are used to facilitate fast computation
      | where iterations are done in a fast graph,
      | not hash based one
      |
      */
    muc_fast_subgraph:   SubGraph,

    tmp_conn_vertex_map: ConnVertexMap,
    tmp_subgraph_map:    SubGraphMap<GH>,
    print_nodes:         AtomicBool,
}

impl<GH: SetPrintNodes + Debug> fmt::Debug for MinimumUnionCycle<GH> 
where GH: ExtendWith<GH> 
        + GetConnectedComponentSizes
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
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        let binding = f.debug_struct("MinimumUnionCycle");

        let mut builder = binding;

        if !self.valid {

            builder.field("invalid_muc", &true);

        } else {

            builder.field("connection_vertices", &self.connection_vertices());
            builder.field("bridges",             &self.bridges());

            self.muc_subgraph.set_print_nodes(self.get_print_nodes());

            builder.field("subgraph",            &self.muc_subgraph);
        }

        builder.finish()
    }
}
    
impl<GH: CreateNamedEmpty> Default for MinimumUnionCycle<GH> {

    fn default() -> Self {
        Self {
            conn_vertex_map: arcmut![ConnVertexMap::empty_mapped("muc connections")],
            subgraph_map: SubGraphMap::empty_mapped("muc attachments"),
            muc_subgraph: GH::empty("muc graph"),
            id: MinimumUnionCycleId::inf(),
            valid: true,
            muc_fast_subgraph: SubGraph::empty("muc dense graph"),
            tmp_conn_vertex_map: ConnVertexMap::empty_mapped("muc local connections"),
            tmp_subgraph_map: SubGraphMap::empty_mapped("muc local attachments"),
            print_nodes: AtomicBool::new(false),
        }
    }
}

impl<GH> Named for MinimumUnionCycle<GH> {

    fn name(&self) -> Cow<'_,str> {
        Cow::Owned(format!("muc_with_id{}", self.id))
    }
}

impl<GH> GetPrintNodes for MinimumUnionCycle<GH> 
where GH: GraphHashMucInterface
{
    fn get_print_nodes(&self) -> bool 
    {
        self.print_nodes.load(atomic::Ordering::SeqCst)
    }
}

impl<GH> SetPrintNodes for MinimumUnionCycle<GH> 
where GH: GraphHashMucInterface
{
    fn set_print_nodes(&self, val: bool) 
    {
        debug!("in muc with id={}, toggling print functionality for nodes, {}", self.id, val);

        self.print_nodes.store(val, atomic::Ordering::SeqCst);
    }
}

impl<GH> NumNodes for MinimumUnionCycle<GH> 
where GH: GraphHashMucInterface
{
    delegate!{
        to self.muc_subgraph {
            fn num_nodes(&self) -> usize;
        }
    }
}

impl<GH> NumEdges for MinimumUnionCycle<GH> 
where GH: GraphHashMucInterface
{
    delegate!{
        to self.muc_subgraph {
            fn num_edges(&self) -> usize;
        }
    }
}

impl<GH> InsertNode for MinimumUnionCycle<GH> 
where GH: GraphHashMucInterface
{
    delegate!{
        to self.muc_subgraph {
            fn insert_node(&mut self, n: NodeId);
        }
    }
}

impl<GH> InsertEdge for MinimumUnionCycle<GH> 
where GH: GraphHashMucInterface
{
    delegate!{
        to self.muc_subgraph {
            fn insert_edge(&mut self, edge: &Edge)
                -> Result<(),BetweennessCentralityError>;
        }
    }
}

impl<GH> HasMapForNode for MinimumUnionCycle<GH> 
where GH: GraphHashMucInterface
{
    delegate!{
        to self.muc_subgraph {
            fn has_map_for_node(&self, n: NodeId) -> bool;
        }
    }
}

impl<GH> GetEdges for MinimumUnionCycle<GH> 
where GH: GraphHashMucInterface
{
    delegate!{
        to self.muc_subgraph {
            fn edges(&self) -> &Edges;
        }
    }
}

impl<GH> MappedNodes for MinimumUnionCycle<GH> 
where GH: GraphHashMucInterface
{
    delegate!{
        to self.muc_subgraph {
            fn mapped_nodes(&self) -> Vec<NodeId>;
        }
    }
}

impl<GH> ExtendWith<MinimumUnionCycle<GH>> for MinimumUnionCycle<GH> 
where GH: GetConnectedComponentSizes 
        + ExtendWith<GH, Error=BetweennessCentralityError> 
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
    type Error = BetweennessCentralityError;

    /// muc1 = muc1 U muc2
    ///
    /// 1. copy the graph of muc2 into muc1
    ///
    /// 2. for each bridge edge, if the other end
    ///    becomes in the graph, add the edge
    ///
    fn extend_with(&mut self, other: &MinimumUnionCycle<GH>)
        -> Result<(),Self::Error>
    {
        debug!("extending muc with id={}, via muc with id={}", self.id, other.id);

        debug!("copying graph of muc2 into muc1");

        self.muc_subgraph.extend_with(
            &other.muc_subgraph
        )?;

        debug!("for each bridge edge, if the other end becomes in the graph, add the edge");

        let mut to_insert = vec![];

        {
            let conn_vertex_map = other.conn_vertex_map.lock()?;
            for (conn_vert,v) in conn_vertex_map.iter() {

                for i in 0..v.len() {

                    if self.muc_subgraph.has_map_for_node(v[i]) {

                        to_insert.push((conn_vert,v[i]));
                    }
                }
            }
        }

        for (src,dst) in to_insert.iter() {
            self.muc_subgraph.insert_edge(&Edge::new(*src, *dst))?;
        }

        Ok(())
    }
}

impl<GH> IsValid for MinimumUnionCycle<GH> 
{
    fn is_valid(&self) -> bool 
    {
        self.valid
    }
}
    
impl<GH> MinimumUnionCycle<GH> 
where GH: GetConnectedComponentSizes 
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
    pub fn vertex_map(&self) -> LockResult<MutexGuard<'_,ConnVertexMap>> {
        self.conn_vertex_map.lock()
    }

    pub fn set_muc_subgraph(&mut self, gh: GH) 
    {
        debug!("in muc with id={}, setting muc_subgraph", self.id);

        self.muc_subgraph = gh;
    }

    /// Add a complete cycle before replacing the internal topology.
    pub fn try_insert_cycle(&mut self, cycle: &Cycle) -> Result<(), BetweennessCentralityError>
    where
        GH: CreateNamedEmpty + ExtendWith<GH, Error = BetweennessCentralityError>,
    {
        let mut graph = GH::empty("merged MUC");
        graph.extend_with(&self.muc_subgraph)?;
        for edge in cycle.edges() {
            graph.insert_edge(edge)?;
        }
        self.muc_subgraph = graph;
        Ok(())
    }

    pub fn insert_subgraph(&mut self, idx: NodeId, g: Arc<GH>) 
    {
        debug!("in muc with id={}, inserting subgraph at index={}", self.id, idx);

        self.subgraph_map.set_subgraph_map_for_node(idx,g);
    }

    pub fn clear_conn_vertex_map(&mut self) 
    {
        debug!("in muc with id={}, clearing conn_vertex_map", self.id);

        self.conn_vertex_map.lock().unwrap().clear();
    }

    pub fn id(&self) -> MinimumUnionCycleId 
    {
        self.id
    }

    pub fn set_id(&mut self, new: usize) 
    {
        debug!("setting muc id -- old={}, new={}", self.id, new);

        self.id = mucid![new];
    }

    pub fn clear_subgraph_map(&mut self) 
    {
        debug!("in muc with id={}, clearing subgraph_map", self.id);

        self.subgraph_map.clear();
    }

    pub fn invalidate(&mut self) 
    {
        debug!("invalidating muc, id={}", self.id);

        self.valid = false;
    }

    pub fn connection_vertices(&self)
    -> Result<Vec<ConnectionVertexDescriptor>,BetweennessCentralityError> 
    {
        debug!("in muc with id={}, scanning conn_vertex_map for connection_vertices", self.id); 

        let mut result = vec![];

        {
            let conn_vertex_map = self.conn_vertex_map.lock()?;
            for (id, _) in conn_vertex_map.iter() {

                result.push(ConnectionVertexDescriptor {
                    id,
                    subgraph_micentraltude: self.subgraph_map.subgraph_for_node(id).num_nodes(),
                });
            }
        }

        Ok(result)
    }

    pub fn bridges(&self) 
    -> Result<Vec<Edge>,BetweennessCentralityError> 
    {
        debug!("in muc with id={}, scanning conn_vertex_map for bridges", self.id); 

        let mut res = vec![];

        {
            let conn_vertex_map = self.conn_vertex_map.lock()?;
            for (id1,ids) in conn_vertex_map.iter() {

                for id2 in ids.iter() {

                    res.push(Edge::new(id1,*id2));
                }
            }
        }

        Ok(res)
    }

    /**
      | make sure the node with @id exists in
      | the muc! this function will blindly
      | insert it
      |
      */
    pub fn insert_conn_vertex(&mut self, 
        id:  NodeId,
        nbr: NodeId) 
    -> Result<(),BetweennessCentralityError> 
    {
        warn!("make sure the node with id={} exists in the muc with id={}! this function will blindly insert it!", id, self.id);

        {
            let mut conn_vertex_map = self.conn_vertex_map.lock()?;
            if let Some(v) = conn_vertex_map.vertices_for_node_mut(id) {

                v.push(nbr);

            } else {

                let mut vec: Vec<NodeId> = vec![];

                vec.push(nbr);

                conn_vertex_map.set_vertex_map_for_node(id,vec);
            }
        }

        Ok(())
    }

    pub fn compute_bc_initialize(&mut self) 
    {
        debug!("muc with id={}, initializing betweenness centrality computation", self.id);

        self.muc_fast_subgraph.reset_with(&self.muc_subgraph);

        self.tmp_conn_vertex_map.clear();

        self.tmp_subgraph_map.clear();
    }
    
    pub fn compute_bc_initialize_tmp_conn_vertex_map(&mut self) 
    -> Result<(),BetweennessCentralityError> 
    {
        {
            let conn_vertex_map = self.conn_vertex_map.lock()?;
            for (k,v) in conn_vertex_map.iter() {

                let new_v: NodeId = self.muc_fast_subgraph.label_map_outin(k);

                self.tmp_conn_vertex_map.set_vertex_map_for_node(new_v,v.to_vec());
            }
        }

        Ok(())
    }

    pub fn compute_bc_initialize_tmp_subgraph_map(&mut self) 
    -> Result<(),BetweennessCentralityError> 
    {
        for (k,v) in self.subgraph_map.iter() {

            let new_v: NodeId = self.muc_fast_subgraph.label_map_outin(k);

            self.tmp_subgraph_map.set_subgraph_map_for_node(new_v,v.clone());
        }

        Ok(())
    }

    pub fn initialize_scores_for_muc_subgraph(&self, scores: &mut BetweennessScores) 
    {
        for node in self.muc_subgraph.mapped_nodes() {
            scores.set_score_for_node(node, 0.0);
        }
    }

    pub fn adjust_max_iter(&self, max_iter: Option<usize>) -> usize {

        let max_iter = match max_iter {
            Some(max_iter) => {
                min(
                    max_iter,
                    self.muc_fast_subgraph.num_nodes()
                )
            }
            None => self.muc_fast_subgraph.num_nodes(),
        };

        max_iter
    }

    pub fn initialize_bfs_for_node_in_the_muc(&mut self, source: NodeId)
    {
        self.muc_fast_subgraph.reinit_maps();

        self.muc_fast_subgraph.increment_path_count_for_node(source,1);

        self.muc_fast_subgraph.set_distance_for_node(source, 0.0);

        self.muc_fast_subgraph.enqueue(source);
    }

    pub fn build_stack_for_bfs(&mut self) -> NodeIdStack {

        let stack_name = name![self.name(), "build_stack_for_bfs::stack"];

        let mut stack = NodeIdStack::empty(stack_name);

        while let Some(v_i) = self.muc_fast_subgraph.dequeue() {

            stack.push(v_i);

            let nbrs = self.muc_fast_subgraph.neighbors(v_i);

            for &v_n in nbrs.iter() {

                if self.muc_fast_subgraph.distance_is_infinite(v_n) {

                    self.muc_fast_subgraph.enqueue(v_n);

                    self.muc_fast_subgraph.set_distance_one_step_away(
                        v_n, 
                        v_i,
                    );
                }

                if self.muc_fast_subgraph.distance_is_one_step_away(v_n, v_i) {

                    self.muc_fast_subgraph.increment_path_count_for_node(
                        v_n,
                        self.muc_fast_subgraph.path_count_for_node(v_i)
                    );

                    self.muc_fast_subgraph.add_parent(v_n, v_i);
                }
            }
        }

        stack
    }

    pub fn bfs_process_stack_item(
        &mut self, 
        v_n:    NodeId, 
        source: NodeId, 
        scores: &mut BetweennessScores)
    {
        let outside_source = self.attachment_size(source);
        self.accumulate_dependency(v_n, source, outside_source, scores);
    }

    fn accumulate_dependency(
        &mut self,
        v_n: NodeId,
        source: NodeId,
        outside_source: f64,
        scores: &mut BetweennessScores,
    ) {
        let original = self.muc_fast_subgraph.label_map_inout(v_n);
        if outside_source != 0.0 && source != v_n {
            let c_t = outside_source * self.attachment_size(v_n);
            self.muc_fast_subgraph.increment_sigma_value_for_node(v_n, c_t);
            scores.increase_score_for_node(original, c_t);
        }

        let delta = self.muc_fast_subgraph.pair_dependency_for_node(v_n);
        let outside_delta = self.muc_fast_subgraph.sigma_value_for_node(v_n);
        for v_p in self.muc_fast_subgraph.parents_for_node(v_n) {

            let sp_sn = self.muc_fast_subgraph.path_count_ratio(v_p, v_n);

            self.muc_fast_subgraph.increment_pair_dependency_for_node(
                v_p, 
                sp_sn * (1.0 + delta)
            );

            if outside_source != 0.0 {

                self.muc_fast_subgraph.increment_sigma_value_for_node(
                    v_p, 
                    outside_delta * sp_sn
                );

                let new_v_p: NodeId = self.muc_fast_subgraph.label_map_inout(v_p);

                scores.increase_score_for_node(new_v_p, outside_delta * sp_sn);
            }
        }

        if source != v_n {
            scores.increase_score_for_node(original, delta * (1.0 + 2.0 * outside_source));
        } else if outside_source != 0.0 {
            scores.increase_score_for_node(original, delta * 2.0 * outside_source);
        }
    }

    fn attachment_size(&self, node: NodeId) -> f64 {
        if self.tmp_subgraph_map.has_mapping_for_node(node) {
            self.tmp_subgraph_map.subgraph_for_node(node).num_nodes() as f64
        } else {
            0.0
        }
    }

    pub fn do_bfs_for_node_in_the_muc(
        &mut self, 
        source: NodeId, 
        scores: &mut BetweennessScores)
    {
        self.initialize_bfs_for_node_in_the_muc(source);

        let mut stack = self.build_stack_for_bfs();
        let outside_source = self.attachment_size(source);

        while let Some(v_n) = stack.pop() {
            self.accumulate_dependency(v_n, source, outside_source, scores);
        }
    }

    pub fn do_bf_searches_from_the_nodes_in_the_muc(
        &mut self, 
        max_iter: usize, 
        scores:   &mut BetweennessScores)
    {
        for source in NodeIdRange::new(0,max_iter) {
            self.do_bfs_for_node_in_the_muc(source,scores);
        }
    }

    pub fn update_scores_after_bfs(&self, scores: &mut BetweennessScores) 
        -> Result<(),BetweennessCentralityError> 
    {
        for (k,v) in self.tmp_subgraph_map.iter() {

            let size_vec = v.conn_comp_sizes()?;

            if size_vec.len() > 1 {

                let mut seen = 0.0;
                let mut cross_branch_pairs = 0.0;
                for size in size_vec {
                    let size = size as f64;
                    cross_branch_pairs += seen * size;
                    seen += size;
                }
                let original = self.muc_fast_subgraph.label_map_inout(k);
                scores.increase_score_for_node(original, 2.0 * cross_branch_pairs);
            }
        }

        scores.halve();

        Ok(())
    }

    pub fn compute_bc(&mut self, 
        scores:   &mut BetweennessScores,
        max_iter: Option<usize>) 
    -> Result<(),BetweennessCentralityError> 
    {
        debug!("computing betweenness centrality for muc with id={}", self.id);

        // scores will have for each vertex in the
        // muc it's betweenness centrality init bc
        // of all nodes to zero
        //
        if !self.valid {
            scores.clear();
            return Ok(());
        }

        self.compute_bc_initialize();

        self.compute_bc_initialize_tmp_conn_vertex_map()?;

        self.compute_bc_initialize_tmp_subgraph_map()?;

        let mut result = BetweennessScores::new_from_graph_ref(&self.muc_subgraph, "muc scores");
        let max_iter = self.adjust_max_iter(max_iter);
        self.do_bf_searches_from_the_nodes_in_the_muc(max_iter, &mut result);
        self.update_scores_after_bfs(&mut result)?;
        *scores = result;
        Ok(())
    }

    /// Apply the exact centrality delta for an edge already present in the MUC.
    ///
    /// The pre-insertion and post-insertion passes are restricted to sources
    /// whose distances to the edited endpoints differ before insertion.
    pub fn compute_bc_inc(
        &mut self,
        scores: &mut BetweennessScores,
        src: NodeId,
        dst: NodeId,
        max_iter: Option<usize>,
    ) -> Result<(), BetweennessCentralityError> {
        if !self.valid {
            return Ok(());
        }

        for endpoint in [src, dst] {
            if !self.muc_subgraph.has_map_for_node(endpoint) {
                return Err(BetweennessCentralityError::no_key(endpoint.val()));
            }
        }
        self.compute_bc_initialize();
        self.compute_bc_initialize_tmp_conn_vertex_map()?;
        self.compute_bc_initialize_tmp_subgraph_map()?;

        let local_src = self.muc_fast_subgraph.label_map_outin(src);
        let local_dst = self.muc_fast_subgraph.label_map_outin(dst);
        if !self.muc_fast_subgraph.connects(local_src, local_dst) {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: format!("inserted edge {src:?}–{dst:?} is missing from MUC {}", self.id),
            });
        }
        let limit = self.adjust_max_iter(max_iter);
        let mut before = BetweennessScores::new_from_graph_ref(&self.muc_subgraph, "old MUC scores");
        let mut after = BetweennessScores::new_from_graph_ref(&self.muc_subgraph, "new MUC scores");

        self.muc_fast_subgraph.remove_edge_between_nodes(local_src, local_dst)?;
        let sources = (|| {
            let src_distances = self.muc_fast_subgraph.find_single_source_shortest_paths(local_src)?;
            let dst_distances = self.muc_fast_subgraph.find_single_source_shortest_paths(local_dst)?;
            let sources: Vec<_> = NodeIdRange::new(0, limit)
                .into_iter()
                .filter(|&source| src_distances.distance(source) != dst_distances.distance(source))
                .collect();
            for &source in &sources {
                self.do_bfs_for_node_in_the_muc(source, &mut before);
            }
            Ok::<_, BetweennessCentralityError>(sources)
        })();
        self.muc_fast_subgraph.insert_edge_between_nodes(local_src, local_dst)?;
        let sources = sources?;

        for source in sources {
            self.do_bfs_for_node_in_the_muc(source, &mut after);
        }
        for vertex in self.muc_subgraph.mapped_nodes() {
            let delta = (after.score_for_node(vertex) - before.score_for_node(vertex)) / 2.0;
            scores.increase_score_for_node(vertex, delta);
        }
        Ok(())
    }

    pub fn iteration(&mut self, 
        source:      NodeId,
        mut src:    NodeId,
        mut dst:    NodeId,
        mut src_distance:  f64,
        mut dst_distance:  f64,
        scores: &mut BetweennessScores)  
    {
        make_sure_src_is_the_closer_to_source_node(
            &mut src, 
            &mut dst, 
            &mut src_distance, 
            &mut dst_distance
        );

        if src_distance == dst_distance {
            return;
        }
        let result = if dst_distance - src_distance == 1.0 {
            self.iteration_1(source, src, dst, src_distance, dst_distance, scores)
        } else {
            self.iteration_2(source, src, dst, src_distance, dst_distance, scores)
        };

        if let Err(error) = result {
            error!("could not update MUC {} scores for source {source}: {error:?}", self.id);
        }
    }

    pub fn iteration_1_process(&mut self, 
        v_n:    NodeId,
        source: NodeId,
        src:    NodeId,
        dst:    NodeId,
        src_distance:  f64,
        dst_distance:  f64,
        scores: &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError> 
    {
        if dst_distance - src_distance != 1.0 {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: format!("expected consecutive BFS layers for {src} and {dst}"),
            });
        }

        let attachment_count = if self.tmp_conn_vertex_map.has_mapping_for_node(source) {
            if !self.tmp_subgraph_map.has_mapping_for_node(source) {
                return Err(BetweennessCentralityError::no_key(source.val()));
            }
            Some(i32::try_from(self.tmp_subgraph_map.subgraph_for_node(source).num_nodes())?)
        } else {
            None
        };

        self.muc_fast_subgraph.maybe_update_all_sigmas_and_do_new(
            v_n,
            source,
            &self.tmp_subgraph_map,
            &self.tmp_conn_vertex_map,
        )?;

        self.muc_fast_subgraph.muc_update(
            v_n,
            source,
            &self.tmp_conn_vertex_map, 
            scores
        );

        // IMP: this is the only change that
        // happens to
        // self.muc_fast_subgraph.parents,
        // @src should be added as parent for
        // dst
        //
        if v_n == dst {

            let v_p: NodeId = src;

            let new_sp_sn = self.muc_fast_subgraph.new_path_counts_path_count_ratio(
                v_p, 
                v_n
            );

            self.muc_fast_subgraph.new_pair_dependencies_increment_pair_dependency_for_node(
                v_p,
                new_sp_sn * (1.0 + self.muc_fast_subgraph.new_pair_dependencies_pair_dependency_for_node(v_n))
            );

            if self.tmp_conn_vertex_map.has_mapping_for_node(source) {

                self.muc_fast_subgraph.new_sigmas_increment_sigma_value_for_node(
                    v_p,
                    self.muc_fast_subgraph.new_sigmas_sigma_value_for_node(v_n) * new_sp_sn
                );

                let new_v_p: NodeId = self.muc_fast_subgraph.label_map_inout(v_p);

                scores.set_score_for_node(
                    new_v_p, 
                    scores.score_for_node(new_v_p) + self.muc_fast_subgraph.new_sigmas_sigma_value_for_node(v_n) * new_sp_sn / 2.0
                );
            }
        }

        if source != v_n {

            let new_v_n: NodeId = self.muc_fast_subgraph.label_map_inout(v_n);

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) - self.muc_fast_subgraph.pair_dependency_for_node(v_n) / 2.0
            );

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) + self.muc_fast_subgraph.new_pair_dependencies_pair_dependency_for_node(v_n) / 2.0
            );
        }

        if let Some(vg_s) = attachment_count {
            let new_v_n: NodeId = self.muc_fast_subgraph.label_map_inout(v_n);

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) - self.muc_fast_subgraph.pair_dependency_for_node(v_n) * vg_s as f64
            );

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) + self.muc_fast_subgraph.new_pair_dependencies_pair_dependency_for_node(v_n) * vg_s as f64
            );
        }

        Ok(())
    }
    
    // |src_distance-dst_distance| = 1 (the easy case) 
    //
    pub fn iteration_1(&mut self, 
        source:      NodeId,
        src:    NodeId,
        dst:    NodeId,
        src_distance:  f64,
        dst_distance:  f64,
        scores: &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError> 
    {
        let (src, dst, src_distance, dst_distance) = if src_distance <= dst_distance {
            (src, dst, src_distance, dst_distance)
        } else {
            (dst, src, dst_distance, src_distance)
        };
        let mut stack: Stack<NodeId> = default!();

        self.muc_fast_subgraph.init_iteration1(source);

        self.muc_fast_subgraph.iteration1_fill_stack(
            &mut stack, 
            src, 
            dst
        )?;

        let mut updated_scores = scores.clone();
        while let Some(v_n) = stack.pop() {

            self.iteration_1_process(
                v_n,
                source,
                src,
                dst,
                src_distance,
                dst_distance,
                &mut updated_scores
            )?;
        }

        *scores = updated_scores;
        Ok(())
    }
    
    // |src_distance-dst_distance| >= 2 (the difficult case)
    //
    pub fn iteration_2(&mut self, 
        source:   NodeId,
        src:      NodeId,
        dst:      NodeId,
        src_distance:    f64,
        dst_distance:    f64,
        scores:   &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError> 
    {
        self.muc_fast_subgraph.iteration_2(
            &self.tmp_subgraph_map, 
            &self.tmp_conn_vertex_map, 
            source, 
            src, 
            dst, 
            src_distance, 
            dst_distance, 
            scores
        )
    }
}
