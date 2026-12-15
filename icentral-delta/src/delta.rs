// ---------------- [ File: icentral-delta/src/delta.rs ]
crate::ix!();

use icentral_bbfs::bbfs;
use icentral_component::Component;
use icentral_partial_bbfs::partial_bbfs_addition;
use icentral_rbfs::{rbfs, RbfsOperation};
use icentral_workspace::ICentralWorkspace;
use std::time::Instant;

pub trait FindEdgeBccWithDelta<GH> {

    fn find_edge_bcc_with_delta_step(&mut self, 
        v:    NodeId,
        bcc:  &mut BiconnectedComponentsDelta<GH>,
        edge: &Edge)
    -> Result<(),BetweennessCentralityError>;

    fn find_edge_bcc_with_delta(&mut self, 
        bcc:  &mut BiconnectedComponentsDelta<GH>,
        edge: &Edge)
    -> Result<(),BetweennessCentralityError>;
}

pub struct BiconnectedComponentsDelta<GH> {
    delta_articulation_point_map: ArticulationPointMap,
    bcc_subgraph:                 GH,
    bcc_fast_subgraph:            SubGraph,
}

impl<GH> CreateNamedEmpty for BiconnectedComponentsDelta<GH> 
where GH: CreateNamedEmpty
{
    fn empty(name: &str) -> Self {

        let bcc_fast_subgraph_name            = name![name, "bcc_fast_subgraph"];
        let bcc_subgraph_name                 = name![name, "bcc_subgraph"];
        let delta_articulation_point_map_name = name![name, "delta_articulation_point_map"];

        Self {
            delta_articulation_point_map: ArticulationPointMap::empty_mapped(delta_articulation_point_map_name),
            bcc_subgraph:                 GH::empty(bcc_subgraph_name),
            bcc_fast_subgraph:            SubGraph::empty(bcc_fast_subgraph_name),
        }
    }
}

impl<GH> fmt::Debug for BiconnectedComponentsDelta<GH> 
where GH: GetPrintNodes + SetPrintNodes + Debug
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        let old = self.bcc_subgraph.get_print_nodes();

        self.bcc_subgraph.set_print_nodes(false);

        let res = f.debug_struct("BiconnectedComponentsDelta")
            .field("bcc_subgraph",                 &self.bcc_subgraph)
            .field("delta_articulation_point_map", &self.delta_articulation_point_map)
            .finish();

        self.bcc_subgraph.set_print_nodes(old);

        res
    }
}

//-------------------------------------------[icentral/src/bcc_delta.cc]

impl<GH> BiconnectedComponentsDelta<GH> 
where GH: ResetWith<GH> 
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
        + RemoveEdge 
        + PathCountForNode 
        + PairDependencyForNode 
        + SetPairDependencyForNode 
        + SetSigmaValueForNode 
        + GetSigmaValueForNode
{
    delegate_to_subgraph!{bcc_fast_subgraph}

    delegate_to_graphhash!{bcc_subgraph}

    delegate_to_articulation_point_map!{delta}

    pub fn bcc_fast_subgraph_reset_with_graphhash(&mut self) {
        self.bcc_fast_subgraph.reset_with(&mut self.bcc_subgraph);
    }

    pub fn set_delta_articulation_point_map(
        &mut self, 
        other: ArticulationPointMap) 
    {
        self.delta_articulation_point_map = other;
    }

    pub fn bcc_subgraph(&self) -> &GH {
        &self.bcc_subgraph
    }

    pub fn bcc_subgraph_mut(&mut self) -> &mut GH {
        &mut self.bcc_subgraph
    }
    
    /// Apply the score delta for an edge in the prepared post-insertion block.
    pub fn compute_bc(
        &mut self,
        scores: &mut BetweennessScores,
        src: NodeId,
        dst: NodeId,
    ) -> Result<(), BetweennessCentralityError> {
        self.compute_bc_maxiter_exp(
            scores,
            src,
            dst,
            &mut BiconnectedComponentsStat::default(),
            None,
            None,
        )
    }

    /// Apply the source subtotal within the supplied per-class budgets in seconds.
    pub fn compute_bc_exp(
        &mut self,
        scores: &mut BetweennessScores,
        src: NodeId,
        dst: NodeId,
        bcc_stat: &mut BiconnectedComponentsStat,
        max_iter_d1: Option<usize>,
        max_iter_d2: Option<usize>,
    ) -> Result<(), BetweennessCentralityError> {
        let budgets = [None, max_iter_d1, max_iter_d2]
            .map(|limit| limit.map(|secs| Duration::from_secs(secs as u64)));
        self.apply_insertion(scores, Edge::new(src, dst), bcc_stat, [None; 3], budgets)
    }

    fn apply_insertion(
        &mut self,
        scores: &mut BetweennessScores,
        edge: Edge,
        bcc_stat: &mut BiconnectedComponentsStat,
        limits: [Option<usize>; 3],
        budgets: [Option<Duration>; 3],
    ) -> Result<(), BetweennessCentralityError> {
        if !self.bcc_subgraph.has_edge(&edge) && !self.bcc_subgraph.has_edge(&edge.reversed()) {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: format!("inserted edge {edge:?} is missing from the block"),
            });
        }
        self.bcc_fast_subgraph_reset_with_graphhash();

        // The block remains the post-insertion graph. The workspace computes
        // the new DAG through a virtual edge on the pre-insertion snapshot.
        self.bcc_subgraph.remove_edge(&edge)?;
        let mut component = Component::new_biconnected("incremental block");
        component.reset_subgraph_with(&mut self.bcc_subgraph);
        self.bcc_subgraph.insert_edge(&edge)?;

        for (local, sizes) in self.delta_articulation_point_map.iter() {
            let original = self.bcc_fast_subgraph.label_map_inout(local);
            component.map_articulation_point(component.label_map_outin(original), sizes);
        }
        let edge = Edge::new(component.label_map_outin(edge.src), component.label_map_outin(edge.dst));
        let start = Instant::now();
        let (src_distances, dst_distances) = component.create_distance_maps(&edge)?;
        bcc_stat.single_source_shortest_paths_tm = start.elapsed();

        let n = component.num_nodes();
        let mut amounts = BetweennessScores::new(n, "incremental block delta");
        let mut workspace = ICentralWorkspace::new_init_all(n, "incremental block traversal");
        let mut counts = [0; 3];
        let mut elapsed = [Duration::ZERO; 3];
        for source in NodeIdRange::new(0, n) {
            let distance_a = src_distances.distance(source);
            let distance_b = dst_distances.distance(source);
            let class = if distance_a == distance_b {
                0
            } else if (distance_a - distance_b).abs() == 1.0 {
                1
            } else {
                2
            };
            if class == 0 {
                counts[0] += 1;
                continue;
            }
            if limits[class].is_some_and(|max| counts[class] as usize >= max)
                || budgets[class].is_some_and(|budget| elapsed[class] >= budget)
            {
                continue;
            }
            let start = Instant::now();
            workspace.init_all(n);
            bbfs(None, &mut workspace, &component, source)?;
            rbfs(&mut amounts, &component, source, &mut workspace, Some(RbfsOperation::Subtraction))?;
            partial_bbfs_addition(&mut workspace, &component, source, edge)?;
            rbfs(&mut amounts, &component, source, &mut workspace, Some(RbfsOperation::Addition))?;
            elapsed[class] += start.elapsed();
            counts[class] += 1;
        }
        for local in NodeIdRange::new(0, n) {
            scores.increase_score_for_node(component.label_map_inout(local), amounts.score_for_node(local));
        }
        bcc_stat.update(&counts.to_vec(), &elapsed.to_vec());
        Ok(())
    }

    pub fn do_d1_iter(&mut self, 
        scores:        &mut BetweennessScores,
        max_iter_d1:   Option<usize>,
        d1_s_vec:      &Vec<NodeId>,
        cnt_arr:       &mut Vec<i32>,
        tot_arr:       &mut Vec<Duration>,
        src:           NodeId, 
        dst:           NodeId, 
        src_distances: &DistanceMap, 
        dst_distances: &DistanceMap)
    -> Result<(), BetweennessCentralityError>
    {
        let mut tm: Timer = Timer::default();

        let d1_num_iter: usize = min(
            max_iter_d1.unwrap_or(usize::MAX),
            d1_s_vec.len()
        );

        for i in 0..d1_num_iter {

            let s: NodeId = d1_s_vec[i];

            tm.start();

            self.iteration(
                s, 
                src, 
                dst, 
                src_distances.try_distance(s).ok_or_else(|| BCError::no_key(s.val()))?,
                dst_distances.try_distance(s).ok_or_else(|| BCError::no_key(s.val()))?,
                scores
            )?;

            tm.stop();

            cnt_arr[1] += 1;

            tot_arr[1] += tm.interval();
        }
        Ok(())
    }

    pub fn do_d2_iter(&mut self, 
        scores:      &mut BetweennessScores,
        max_iter_d2: Option<usize>,
        d2_s_vec:    &Vec<NodeId>,
        cnt_arr:     &mut Vec<i32>,
        tot_arr:     &mut Vec<Duration>,
        src:         NodeId, 
        dst:         NodeId, 
        src_distances:   &DistanceMap, 
        dst_distances:   &DistanceMap)
    -> Result<(), BetweennessCentralityError>
    {
        let mut tm: Timer = Timer::default();

        let d2_num_iter: usize = min(
            max_iter_d2.unwrap_or(usize::MAX),
            d2_s_vec.len()
        );

        for i in 0..d2_num_iter {

            let s: NodeId = d2_s_vec[i];

            tm.start();

            self.iteration(
                s, 
                src, 
                dst, 
                src_distances.try_distance(s).ok_or_else(|| BCError::no_key(s.val()))?,
                dst_distances.try_distance(s).ok_or_else(|| BCError::no_key(s.val()))?,
                scores
            )?;

            tm.stop();

            cnt_arr[2] += 1;

            tot_arr[2] += tm.interval();
        }
        Ok(())
    }
    
    /// Classification does no scoring work. Keep the elapsed-time argument for
    /// callers sharing the iteration counters, and leave their totals untouched.
    pub fn build_arrays(
        &self, 
        src_distances: &DistanceMap,
        dst_distances: &DistanceMap,
        d1_s_vec:  &mut Vec<NodeId>,
        d2_s_vec:  &mut Vec<NodeId>,
        cnt_arr:   &mut Vec<i32>,
        _:         &mut Vec<Duration>)
    {
        for i in 0..self.bcc_fast_subgraph.num_nodes() {

            let s = NodeId::from(i);

            let diff: f64 = src_distances.distance(s) - dst_distances.distance(s);

            let abs_diff: f64 = diff.abs();

            match abs_diff {
                0.0  => {
                    cnt_arr[0] += 1;
                },

                1.0  => {
                    d1_s_vec.push(s);
                },

                _  => {
                    d2_s_vec.push(s);
                },
            }
        }
    }

    /// Apply the score subtotal from up to the requested number of sources per class.
    pub fn compute_bc_maxiter_exp(
        &mut self,
        scores: &mut BetweennessScores,
        src: NodeId,
        dst: NodeId,
        bcc_stat: &mut BiconnectedComponentsStat,
        max_iter_d1: Option<usize>,
        max_iter_d2: Option<usize>,
    ) -> Result<(), BetweennessCentralityError> {
        self.apply_insertion(
            scores,
            Edge::new(src, dst),
            bcc_stat,
            [None, max_iter_d1, max_iter_d2],
            [None; 3],
        )
    }

    pub fn iteration(&mut self, 
        source:    NodeId,
        mut src:   NodeId,
        mut dst:   NodeId,
        mut src_distance: f64,
        mut dst_distance: f64,
        scores:    &mut BetweennessScores)
    -> Result<(), BetweennessCentralityError>
    {
        make_sure_src_is_the_closer_to_source_node(
            &mut src, 
            &mut dst, 
            &mut src_distance, 
            &mut dst_distance
        );

        match dst_distance - src_distance {
            0.0 => self.validate_iteration_nodes(source, src, dst),
            1.0 => self.iteration_1(source, src, dst, scores),
            _ => self.iteration_2(source, src, dst, scores),
        }
    }

    fn validate_iteration_nodes(
        &self,
        source: NodeId,
        src: NodeId,
        dst: NodeId,
    ) -> Result<(), BetweennessCentralityError> {
        for node in [source, src, dst] {
            if node.val() >= self.bcc_fast_subgraph.num_nodes() {
                return Err(BCError::no_key(node.val()));
            }
        }
        Ok(())
    }

    pub fn compute_path_cnt_ratio(&self, 
        v_p: NodeId, 
        v_n: NodeId) -> f64 
    {
        let p_paths = self.bcc_subgraph.path_count_for_node(v_p) as f64;
        let n_paths = self.bcc_subgraph.path_count_for_node(v_n) as f64;

        p_paths / n_paths
    }

    pub fn sigmas_insert_balanced(
        &mut self, 
        v_p:   NodeId, 
        v_n:   NodeId, 
        sp_sn: f64)
    {
        self.bcc_subgraph.set_sigma_value_for_node(
            v_p, 
            {
                let t0 = self.bcc_subgraph.sigma_value_for_node(v_p);
                let t1 = self.bcc_subgraph.sigma_value_for_node(v_n);
                t0 +  t1 * sp_sn
            }
        );
    }

    pub fn sigmas_insert_from_articulation_point_map(
        &mut self,
        source: NodeId,
        v_n:    NodeId)
    {
        let c_t: f64 = self.subgraphs_product_through_delta_articulation_points(source, v_n);

        self.bcc_subgraph.set_sigma_value_for_node(
            v_n, 
            {
                let t0 = self.bcc_subgraph.sigma_value_for_node(v_n);
                t0 + c_t
            }
        );
    }

    pub fn insert_pairwise_balanced(
        &mut self, 
        v_p:   NodeId, 
        v_n:   NodeId, 
        sp_sn: f64)
    {
        let p_pair_dependencies = self.bcc_subgraph.pair_dependency_for_node(v_p);
        let n_pair_dependencies = self.bcc_subgraph.pair_dependency_for_node(v_n);

        let val = p_pair_dependencies + sp_sn * (1.0 + n_pair_dependencies);

        self.bcc_subgraph.set_pair_dependency_for_node(
            v_p, 
            val
        );
    }

    pub fn maybe_update_all_sigmas(
        &mut self, 
        source: NodeId, 
        v_n:    NodeId)

    -> Result<(),BetweennessCentralityError> 
    {
        if self.has_both_delta_articulation_points(source, v_n)
        && source != v_n 
        {
            let c_t: f64 = self.subgraphs_product_through_delta_articulation_points(source, v_n);

            self.bcc_fast_subgraph.increment_sigma_value_for_node(
                v_n, 
                c_t
            );

            self.bcc_fast_subgraph.new_sigmas_increment_sigma_value_for_node(
                v_n, 
                c_t
            );

            /*this guy must not change!*/

            // scores.score_for_node(&v_n) = scores.score_for_node(&v_n) - c_t;
            // scores.score_for_node(&v_n) = scores.score_for_node(&v_n) + c_t;
        }

        Ok(())
    }

    pub fn update_parent_maps(
        &mut self, 
        source: NodeId, 
        v_p:    NodeId, 
        v_n:    NodeId, 
        scores: &mut BetweennessScores) 
    {
        let sp_sn = self.bcc_fast_subgraph.path_count_ratio(v_p, v_n);

        self.bcc_fast_subgraph.set_pair_dependency_for_node(
            v_p, 
            {
                self.bcc_fast_subgraph.pair_dependency_for_node(v_p) 
                + sp_sn 
                * (1.0 + self.bcc_fast_subgraph.pair_dependency_for_node(v_n))
            }
        );

        let new_sp_sn = self.bcc_fast_subgraph.new_path_counts_path_count_ratio(v_p, v_n);

        self.bcc_fast_subgraph.new_pair_dependencies_set_pair_dependency_for_node(
            v_p, 
            {
                let pdp = self.bcc_fast_subgraph.new_pair_dependencies_pair_dependency_for_node(v_p);
                let pdn = self.bcc_fast_subgraph.new_pair_dependencies_pair_dependency_for_node(v_n);
                pdp + new_sp_sn * (1.0 + pdn)
            }
        );

        if self.has_delta_articulation_point(source) {

            self.bcc_fast_subgraph.increment_sigma_value_for_node(
                v_p, 
                self.bcc_fast_subgraph.sigma_value_for_node(v_n) * sp_sn
            );

            self.bcc_fast_subgraph.new_sigmas_increment_sigma_value_for_node(
                v_p, 
                self.bcc_fast_subgraph.new_sigmas_sigma_value_for_node(v_n) * new_sp_sn
            );

            let new_v_p: NodeId = self.bcc_fast_subgraph.label_map_inout(v_p);

            scores.set_score_for_node(
                new_v_p, 
                scores.score_for_node(new_v_p) - self.bcc_fast_subgraph.sigma_value_for_node(v_n) * sp_sn / 2.0
            );

            scores.set_score_for_node(
                new_v_p, 
                scores.score_for_node(new_v_p) + self.bcc_fast_subgraph.new_sigmas_sigma_value_for_node(v_n) * new_sp_sn / 2.0
            );
        }
    }

    pub fn maybe_update_maps(
        &mut self, 
        source: NodeId, 
        v_n:    NodeId, 
        src:    NodeId,
        dst:    NodeId,
        scores: &mut BetweennessScores)
    {
        // IMP: this is the only change that
        // happens to self.bcc_fast_subgraph.P, @src should be added
        // as parent for dst
        //
        if v_n == dst {

            let v_p: NodeId = src;

            let new_sp_sn: f64 = {
                self.bcc_fast_subgraph.new_path_counts_path_count_for_node(v_p) as f64 
                / self.bcc_fast_subgraph.new_path_counts_path_count_for_node(v_n) as f64
            };

            self.bcc_fast_subgraph.new_pair_dependencies_set_pair_dependency_for_node(
                v_p, 
                {
                    let pdp = self.bcc_fast_subgraph.new_pair_dependencies_pair_dependency_for_node(v_p);
                    let pdn = self.bcc_fast_subgraph.new_pair_dependencies_pair_dependency_for_node(v_n);
                    pdp + new_sp_sn * (1.0 + pdn)
                }
            );

            if self.delta_articulation_point_map.has_articulation_point(source) {

                self.bcc_fast_subgraph.new_sigmas_increment_sigma_value_for_node(
                    v_p, 
                    self.bcc_fast_subgraph.new_sigmas_sigma_value_for_node(v_n) * new_sp_sn
                );

                let new_v_p: NodeId = self.bcc_fast_subgraph.label_map_inout(v_p);

                scores.set_score_for_node(
                    new_v_p, 
                    scores.score_for_node(new_v_p) + self.bcc_fast_subgraph.new_sigmas_sigma_value_for_node(v_n) * new_sp_sn / 2.0
                );
            }
        }
    }

    pub fn update_scores(&self, 
        source: NodeId, 
        v_n:    NodeId, 
        scores: &mut BetweennessScores)
    {
        if source != v_n {

            let new_v_n: NodeId = self.bcc_fast_subgraph.label_map_inout(v_n);

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) - self.bcc_fast_subgraph.pair_dependency_for_node(v_n) / 2.0
            );

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) + self.bcc_fast_subgraph.new_pair_dependencies_pair_dependency_for_node(v_n) / 2.0
            );
        }

        if self.has_delta_articulation_point(source) {

            let vg_s: f64 = self.subgraph_micentraltude_through_delta_articulation_point(source);

            let new_v_n: NodeId = self.bcc_fast_subgraph.label_map_inout(v_n);

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) - self.bcc_fast_subgraph.pair_dependency_for_node(v_n) * vg_s
            );

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) + self.bcc_fast_subgraph.new_pair_dependencies_pair_dependency_for_node(v_n) * vg_s
            );
        }
    }
    
    /**
      | src_distance-dst_distance| = 1 (the easy case)
      |
      */
    pub fn iteration_1(&mut self, 
        source: NodeId,
        src:    NodeId,
        dst:    NodeId,
        scores: &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError> 
    {
        self.validate_iteration_nodes(source, src, dst)?;
        let mut stack: Stack<NodeId> = default!();

        self.bcc_fast_subgraph.init_iteration1(source);

        self.bcc_fast_subgraph.iteration1_build_stack(src,dst,&mut stack)?;

        while let Some(v_n) = stack.pop() {

            self.maybe_update_all_sigmas(source,v_n)?;

            let parents = self.bcc_fast_subgraph.parents_for_node(v_n);

            for &v_p in parents.iter() {

                self.update_parent_maps(
                    source, 
                    v_p, 
                    v_n, 
                    scores
                );
            }

            self.maybe_update_maps(
                source, 
                v_n, 
                src, 
                dst, 
                scores
            );

            self.update_scores(source, v_n, scores);
        }

        Ok(())
    }

    pub fn iteration2_init_fast_subgraph(
        &mut self, 
        source: NodeId)
    {
        self.bcc_fast_subgraph.init_iteration2(source);
    }

    pub fn iteration2_build_stack(&mut self, s: NodeId) 
    -> Result<Vec<NodeId>,BetweennessCentralityError>
    {
        let mut stack: Vec<NodeId> = vec![];

        self.bcc_fast_subgraph.iteration2_build_stack(s,&mut stack)?;

        Ok(stack)
    }

    pub fn update_all_sigmas(
        &mut self, 
        s:   NodeId, 
        v_n: NodeId) 
    {
        if self.has_delta_articulation_point(s)
        && self.has_delta_articulation_point(v_n)
        {
            // && s != v_n)
            let c_t: f64 = self.subgraphs_product_through_delta_articulation_points(s, v_n);

            self.bcc_fast_subgraph.increment_sigma_value_for_node(v_n, c_t);

            /*this guy must not change!*/

            // scores.score_for_node(&v_n) = scores.score_for_node(&v_n) - c_t;
        }
    }

    /// Both reverse passes use the current fast graph. Scores are finalized
    /// once per vertex by update_scores2/3, never once per incoming edge.
    pub fn update_parent_maps2(
        &mut self,
        source: NodeId,
        v_p: NodeId,
        v_n: NodeId,
        _: &mut BetweennessScores,
    ) {
        let ratio = self.bcc_fast_subgraph.path_count_ratio(v_p, v_n);
        let dependency = self.bcc_fast_subgraph.pair_dependency_for_node(v_n);
        self.bcc_fast_subgraph
            .increment_pair_dependency_for_node(v_p, ratio * (1.0 + dependency));
        if self.has_delta_articulation_point(source) {
            let sigma = self.bcc_fast_subgraph.sigma_value_for_node(v_n);
            self.bcc_fast_subgraph.increment_sigma_value_for_node(v_p, sigma * ratio);
        }
    }

    pub fn iteration2_step2(
        &mut self, 
        source: NodeId, 
        stack:  &Vec<NodeId>,
        scores: &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError>
    {
        for &v_n in stack.iter().rev() {
            self.update_all_sigmas(source,v_n);

            let parents = self.bcc_fast_subgraph.parents_for_node(v_n);

            for &v_p in parents.iter() {

                self.update_parent_maps2(
                    source, 
                    v_p, 
                    v_n, 
                    scores
                );
            }

            self.update_scores2(source, v_n, scores)
        }

        Ok(())
    }

    pub fn update_scores2(
        &self, 
        source: NodeId, 
        v_n:    NodeId, 
        scores: &mut BetweennessScores)
    {
        if source != v_n {

            let new_v_n: NodeId = self.bcc_fast_subgraph.label_map_inout(v_n);

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) - self.bcc_fast_subgraph.pair_dependency_for_node(v_n) / 2.0
            );
        }

        if self.has_delta_articulation_point(source) {

            let vg_s: f64 = self.subgraph_micentraltude_through_delta_articulation_point(source);

            let new_v_n: NodeId = self.bcc_fast_subgraph.label_map_inout(v_n);

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) - self.bcc_fast_subgraph.pair_dependency_for_node(v_n) * vg_s
            );

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) - self.bcc_fast_subgraph.sigma_value_for_node(v_n) / 2.0
            );
        }
    }

    pub fn compute_new_path_counts_and_paths(&mut self, src: NodeId, dst:NodeId)
    {
        self.bcc_fast_subgraph.compute_new_path_counts_and_paths(src, dst);
    }

    pub fn update_fast_subgraph(&mut self, src: NodeId, dst: NodeId)
    {
        self.bcc_fast_subgraph.update(src,dst);
    }

    pub fn iteration2_adjust_stack(&self, stack: &mut Vec<NodeId>)
    {
        self.bcc_fast_subgraph.adjust_stack(stack);
    }

    pub fn iteration2_resize_pair_dependencies_and_sigma(&mut self) {

        let nodes_map_len = self.bcc_fast_subgraph.num_nodes();

        self.bcc_fast_subgraph.reinit_pair_dependencies(nodes_map_len);
        self.bcc_fast_subgraph.reinit_sigmas(nodes_map_len);
    }

    pub fn maybe_update_all_sigmas2(
        &mut self, 
        source: NodeId, 
        v_n:    NodeId)

    -> Result<(),BetweennessCentralityError> 
    {
        if self.has_both_delta_articulation_points(source,v_n)
        {
            // && s != v_n) 

            let c_t: f64 = self.subgraphs_product_through_delta_articulation_points(source, v_n);

            self.bcc_fast_subgraph.increment_sigma_value_for_node(v_n, c_t);

            /*this guy must not change!*/

            // scores.score_for_node(&v_n) = scores.score_for_node(&v_n) + c_t;
        }

        Ok(())
    }

    pub fn update_parent_maps3(
        &mut self, 
        source: NodeId, 
        v_p:    NodeId, 
        v_n:    NodeId, 
        scores: &mut BetweennessScores)
    {
        self.update_parent_maps2(source, v_p, v_n, scores);
    }

    pub fn update_scores3(
        &self, 
        source: NodeId, 
        v_n:    NodeId, 
        scores: &mut BetweennessScores)
    {
        if source != v_n {

            let new_v_n: NodeId = self.bcc_fast_subgraph.label_map_inout(v_n);

            let new_val = scores.score_for_node(new_v_n) + self.bcc_fast_subgraph.pair_dependency_for_node(v_n) / 2.0;

            scores.set_score_for_node(
                new_v_n, 
                new_val
            );
        }

        if self.has_delta_articulation_point(source) {

            let vg_s: f64 = self.subgraph_micentraltude_through_delta_articulation_point(source);

            let new_v_n: NodeId = self.bcc_fast_subgraph.label_map_inout(v_n);

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) + self.bcc_fast_subgraph.pair_dependency_for_node(v_n) * vg_s as f64
            );

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) + self.bcc_fast_subgraph.sigma_value_for_node(v_n) / 2.0
            );
        }
    }

    pub fn iteration2_rbfs_to_add_the_new_pair_dependencies(
        &mut self,
        stack:  &Vec<NodeId>,
        source: NodeId,
        scores: &mut BetweennessScores)
    -> Result<(), BetweennessCentralityError>
    {
        // RBFS to add the new pair dependencies
        for &v_n in stack.iter().rev() {
            self.maybe_update_all_sigmas2(source, v_n)?;

            let parents = self.bcc_fast_subgraph.parents_for_node(v_n);
            for &v_p in parents.iter() {
                self.update_parent_maps3(source, v_p, v_n, scores);
            }

            self.update_scores3(source, v_n, scores);
        }
        Ok(())
    }

    // |src_distance-dst_distance| >= 2 (the difficult case)
    //
    pub fn iteration_2(&mut self, 
        s:      NodeId,
        src:    NodeId,
        dst:    NodeId,
        scores: &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError> 
    {
        self.validate_iteration_nodes(s, src, dst)?;
        self.iteration2_init_fast_subgraph(s);

        let mut stack: Vec<NodeId> = self.iteration2_build_stack(s)?;

        self.iteration2_step2(s,&stack, scores)?;

        self.compute_new_path_counts_and_paths(src,dst);

        self.update_fast_subgraph(src,dst);

        self.bcc_fast_subgraph.iteration2_step3()?;

        self.iteration2_adjust_stack(&mut stack);

        self.iteration2_debug_step();

        self.iteration2_resize_pair_dependencies_and_sigma();

        self.iteration2_rbfs_to_add_the_new_pair_dependencies(&stack, s, scores)
    }

    pub fn maybe_insert_into_sigmas(
        &mut self, 
        v_n:    NodeId, 
        source: NodeId)
    {
        if self.has_delta_articulation_point(source)
        && self.has_delta_articulation_point(v_n)
        && source != v_n 
        {
            self.sigmas_insert_from_articulation_point_map(source,v_n);

            // this guy must not change!
            // scores.score_for_node(&v_n) = scores.score_for_node(&v_n) - c_t;
        }
    }
    pub fn rbfs_build_maps(&mut self, 
        v_n:          NodeId,
        v_s:          &Vec<NodeId>,
        source:       NodeId,
        src:          NodeId,
        dst:          NodeId,
        src_distance: f64,
        dst_distance: f64,
        scores:       &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError> 
    {
        trace!(
            "reverse BFS from {source}, node {v_n} of {} reached, edge ({src}, {dst}), distances ({src_distance}, {dst_distance})",
            v_s.len()
        );
        let parents = self.bcc_subgraph_parents_for_node(v_n);

        for &v_p in parents.iter() {

            let sp_sn = self.compute_path_cnt_ratio(v_p,v_n);

            self.insert_pairwise_balanced(v_p,v_n,sp_sn);

            if self.has_delta_articulation_point(source) {

                self.sigmas_insert_balanced(v_p,v_n,sp_sn);

                scores.set_score_for_node(
                    v_p, 
                    scores.score_for_node(v_p) - self.bcc_subgraph_sigma_value_for_node(v_n) * sp_sn / 2.0
                );
            }
        }
        Ok(())
    }

    pub fn rbfs_maybe_insert(&mut self, 
        source: NodeId, 
        v_n:    NodeId, 
        scores: &mut BetweennessScores) 
    {
        if source != v_n {

            scores.set_score_for_node(
                v_n, 
                scores.score_for_node(v_n) - self.bcc_subgraph_pair_dependency_for_node(v_n) / 2.0
            );
        }
    }

    pub fn rbfs_to_subtract_old_pair_dependency_step(&mut self, 
        v_n:          NodeId,
        v_s:          &Vec<NodeId>,
        source:       NodeId,
        src:          NodeId,
        dst:          NodeId,
        src_distance: f64,
        dst_distance: f64,
        scores:       &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError> 
    {
        self.maybe_insert_into_sigmas(v_n,source);

        self.rbfs_build_maps(
            v_n, 
            v_s, 
            source, 
            src, 
            dst, 
            src_distance, 
            dst_distance, 
            scores
        )?;

        self.rbfs_maybe_insert(source,v_n,scores);

        if self.has_delta_articulation_point(source) {

            let vg_s: f64 = self.subgraph_micentraltude_through_delta_articulation_point(source);

            scores.set_score_for_node(
                v_n, 
                scores.score_for_node(v_n) - self.bcc_subgraph_pair_dependency_for_node(v_n) * vg_s
            );
        }

        Ok(())
    }

    pub fn rbfs_to_subtract_old_pair_dependency(&mut self, 
        v_s:          &Vec<NodeId>,
        source:       NodeId,
        src:          NodeId,
        dst:          NodeId,
        src_distance: f64,
        dst_distance: f64,
        scores:       &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError> 
    {
        for &v_n in v_s.iter().rev() {
            self.rbfs_to_subtract_old_pair_dependency_step(
                v_n,
                v_s, 
                source, 
                src, 
                dst, 
                src_distance, 
                dst_distance, 
                scores
            )?;
        }

        Ok(())
    }
    
    pub fn dbg_iteration(&mut self, 
        source:       NodeId,
        src:          NodeId,
        dst:          NodeId,
        src_distance: f64,
        dst_distance: f64,
        scores:       &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError> 
    {
        let edge = Edge::new(src, dst);
        if src == dst || self.bcc_subgraph.has_edge(&edge) || self.bcc_subgraph.has_edge(&edge.reversed()) {
            return Ok(());
        }
        let nodes = self.bcc_subgraph.nodeid_range();
        for v in [source, src, dst] {
            if !nodes.contains(&v) {
                return Err(BCError::no_key(v.val()));
            }
        }
        for &v in &nodes {
            if !scores.contains_node(v) {
                return Err(BCError::no_key(v.val()));
            }
        }

        // The reference traversal produces a negative contribution. Compute
        // both snapshots separately so a failed traversal cannot alter scores.
        let negative_contribution = |block: &mut Self| {
            let mut stack = Vec::new();
            let mut contribution = BetweennessScores::new_from_nodeids(nodes.clone(), "debug contribution");
            block.bcc_subgraph_init_dbg_iteration(source);
            block.bcc_subgraph_dbg_iteration_step(&mut stack)?;
            block.rbfs_to_subtract_old_pair_dependency(
                &stack, source, src, dst, src_distance, dst_distance, &mut contribution,
            )?;
            Ok::<_, BetweennessCentralityError>(contribution)
        };
        let before = negative_contribution(self)?;
        self.bcc_subgraph_insert_edge(&edge)?;
        let after = negative_contribution(self);
        self.bcc_subgraph_remove_edge(&edge)?;
        let after = after?;
        for v in nodes {
            scores.increase_score_for_node(v, before.score_for_node(v) - after.score_for_node(v));
        }
        Ok(())
    }

    pub fn iteration2_debug_step(&self) {
        trace!("updated iteration 2 shortest paths: {:?}", self.bcc_fast_subgraph);
    }
}
