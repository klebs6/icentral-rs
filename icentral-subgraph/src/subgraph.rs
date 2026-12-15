// ---------------- [ File: icentral-subgraph/src/subgraph.rs ]
crate::ix!();

/**
  | all functions here assume the given
  | node ids are proper ones from 0 to n-1
  | so, the caller must use
  |
  */
pub struct SubGraph {

    pub(crate) name:                   String,
    pub(crate) nodes_map:              NeighborsMap,
    pub(crate) edges:                  Edges,

    pub(crate) label_map:              LabelMap,

    /**
      | structures to be used by algorithms
      | they are here so they are built once
      |
      */
    pub(crate) parents:                ParentsMap,

    pub(crate) path_counts:            PathCounts,
    pub(crate) new_path_counts:        PathCounts,
    pub(crate) inc_path_counts:        PathCounts,

    pub(crate) distances:              DistanceMap,

    pub(crate) pair_dependencies:      PairDependencies,
    pub(crate) new_pair_dependencies:  PairDependencies,

    pub(crate) sigmas:                 SigmaMap,
    pub(crate) new_sigmas:             SigmaMap,

    pub(crate) visit_markers:          VisitMarkers,
    pub(crate) stack:                  NodeIdStack,
    pub(crate) queue:                  NodeIdQueue,
}

delegate_to_bfs_stack![SubGraph];
delegate_to_bfs_queue![SubGraph];
delegate_to_parents![SubGraph];
delegate_to_visit_markers![SubGraph];
delegate_to_label_map![SubGraph];
delegate_to_distances![SubGraph];

delegate_to_sigmas![SubGraph];
delegate_to_sigmas![SubGraph; new_sigmas];

delegate_to_pair_dependencies![SubGraph];
delegate_to_pair_dependencies![SubGraph; new_pair_dependencies];

delegate_to_path_counts![SubGraph];
delegate_to_path_counts![SubGraph; new_path_counts];
delegate_to_path_counts![SubGraph; inc_path_counts];

//-------------------------------------------[icentral/src/subgraph_t.cc]
impl SubGraph {

    delegate_to_neighbors_map!{}
    delegate_to_edges!{}

    pub fn iteration1_build_stack(
        &mut self,
        src:   NodeId,
        dst:   NodeId,
        stack: &mut Stack<NodeId>)
    -> Result<(),BetweennessCentralityError>
    {
        self.iteration1_fill_stack(stack, src, dst)
    }

    pub fn iteration2_build_stack(&mut self, 
        s:     NodeId, 
        stack: &mut Vec<NodeId>)
    -> Result<(),BetweennessCentralityError> 
    {
        if self.distances.try_distance(s) != Some(0.0) {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: format!("iteration 2 was not initialized for source {s}"),
            });
        }
        self.iteration2_update1(stack)
    }

    pub fn init_iteration1(&mut self, source: NodeId)
    {
        self.reinit_maps();

        self.set_path_count_to_one(source);
        self.new_path_counts.set_path_count_to_one(source);

        self.distances.set_zero_distance(source);

        self.enqueue(source);
    }

    pub fn iteration1_step1_process_nodes(
        &mut self, 
        v_i:   NodeId,
        stack: &mut Stack<NodeId>, 
        src:   NodeId, 
        dst:   NodeId)
    {
        stack.push(v_i);
        // Count the extra parent before forwarding the new total to children.
        if v_i == dst {
            self.new_path_counts_increment_path_count_for_node(v_i, self.path_count_for_node(src));
        }

        let neighbors = self.nodes_map.neighbors(v_i);

        for &node in neighbors.iter() {

            if self.distances.is_infinite(node) {

                self.enqueue(node);

                self.distances.set_distance_for_node(
                    node,
                    self.distance(v_i) + 1.0
                );
            }

            if self.distances.is_one_step_away(node,v_i) {

                self.increment_path_count_for_node_from(
                    node, 
                    v_i
                );

                self.new_path_counts_increment_path_count_for_node_from(
                    node, 
                    v_i
                );

                self.parents.add_parent(node,v_i);
            }
        }
    }

    pub fn iteration1_fill_stack(
        &mut self, 
        stack: &mut Stack<NodeId>, 
        src:   NodeId, 
        dst:   NodeId)
    -> Result<(),BetweennessCentralityError> 
    {
        while let Some(v_i) = self.queue.dequeue() {

            self.iteration1_step1_process_nodes(
                v_i, 
                stack, 
                src, 
                dst
            );
        }

        Ok(())
    }

    pub fn init_iteration2(&mut self, source: NodeId)
    {
        self.reinit_maps();

        self.set_path_count_to_one(source);

        self.set_distance_zero(source);

        self.enqueue(source);
    }

    pub fn adjust_stack(&self, stack: &mut Vec<NodeId>) {

        // Keep the original BFS order within each distance layer.
        stack.sort_by(|&a, &b| self.distance(a).total_cmp(&self.distance(b)));
    }

    pub fn resize_pair_dependencies_and_sigma_based_on_map_len(&mut self) {

        let map_len = self.nodes_map.len();

        self.pair_dependencies.reinit(map_len);
        self.reinit_sigmas(map_len);
    }

    pub fn iteration2_update1(&mut self, stack: &mut Vec<NodeId>) 
    -> Result<(),BetweennessCentralityError>
    {
        while let Some(v_i) = self.dequeue() {

            stack.push(v_i);

            let neighbors = self.nodes_map.neighbors(v_i);

            for &node in neighbors.iter() {

                if self.distance_is_infinite(node) {

                    self.enqueue(node);

                    self.set_distance_one_step_away(node,v_i);
                }

                if self.distance_is_one_step_away(node,v_i) {

                    self.increment_path_count_for_node_from(node,v_i);

                    self.add_parent(node,v_i);
                }
            }
        }

        Ok(())
    }

    pub fn iteration2_update2_process_neighbor(&mut self, v: NodeId, nbr: NodeId) 
    {
        if self.distance_is_farther_than_one_away(nbr, v) {

            self.set_distance_one_step_away(nbr, v);

            self.set_single_parent(nbr, v);

            self.set_path_count_to_zero(nbr);

            self.inc_path_counts_update_path_counts(nbr,v);

            let nbr_inc_paths = self.inc_path_counts_path_count_for_node(nbr);

            self.increment_path_count_for_node(
                nbr, 
                nbr_inc_paths 
            );

            self.bfs_maybe_visit(nbr);

        } else if self.distance_is_one_step_away(nbr,v) {

            self.inc_path_counts_increment_path_count_for_node_from(nbr,v);

            self.increment_path_count_for_node(
                nbr, 
                self.inc_path_counts_path_count_for_node(v)
            );

            self.add_parent(nbr,v);

            self.bfs_maybe_visit(nbr);
        }
    }

    pub fn iteration2_update2(&mut self) 
    -> Result<(),BetweennessCentralityError>
    {
        while let Some(v) = self.dequeue() {

            let neighbors = self.neighbors(v);

            for &nbr in neighbors.iter() {

                self.iteration2_update2_process_neighbor(
                    v, 
                    nbr
                );
            }
        }

        Ok(())
    }

    pub fn bfs_maybe_visit(&mut self, node: NodeId) {

        if self.unvisited(node) {

            self.visit(node);

            self.enqueue(node);
        }
    }

    pub fn maybe_augment_bc_value_for_node(&self, 
        source: NodeId, 
        v_n:    NodeId, 
        scores: &mut BetweennessScores)
    {
        if source != v_n {

            let remapped: NodeId = self.label_map_inout(v_n);

            let val = scores.score_for_node(remapped) + self.pair_dependency_for_node(v_n) / 2.0;

            scores.set_score_for_node(
                remapped, 
                val
            );
        }
    }

    pub fn maybe_attenuate_bc_value_for_node(&self, 
        source: NodeId, 
        v_n:    NodeId, 
        scores: &mut BetweennessScores)
    {
        if source != v_n {

            let remapped: NodeId = self.label_map_inout(v_n);

            let val = scores.score_for_node(remapped) - self.pair_dependency_for_node(v_n) / 2.0;

            scores.set_score_for_node(
                remapped, 
                val
            );
        }
    }

    pub fn maybe_attenuate_bc_value_for_node_using_vertex_map<GH: NumNodes>(
        &self, 
        source:              NodeId, 
        v_n:                 NodeId, 
        scores:              &mut BetweennessScores,
        tmp_subgraph_map:    &SubGraphMap<GH>,
        tmp_conn_vertex_map: &ConnVertexMap)
    {
        if tmp_conn_vertex_map.has_mapping_for_node(source) {

            let vg_s: f64 = tmp_subgraph_map.subgraph_for_node(source).num_nodes() as f64;

            let new_v_n: NodeId = self.label_map_inout(v_n);

            scores.set_score_for_node(
                new_v_n, 
                scores.score_for_node(new_v_n) - self.pair_dependency_for_node(v_n) * vg_s
            );
        }
    }

    pub fn maybe_augment_bc_value_for_node_using_vertex_map<GH: NumNodes>(
        &self, 
        source:              NodeId, 
        v_n:                 NodeId, 
        scores:              &mut BetweennessScores,
        tmp_subgraph_map:    &SubGraphMap<GH>,
        tmp_conn_vertex_map: &ConnVertexMap)
    {
        if tmp_conn_vertex_map.has_mapping_for_node(source) {

            let vg_s: f64 = tmp_subgraph_map.subgraph_for_node(source).num_nodes() as f64;

            let new_v_n: NodeId = self.label_map_inout(v_n);

            let val = scores.score_for_node(new_v_n) + self.pair_dependency_for_node(v_n) * vg_s;

            scores.set_score_for_node(
                new_v_n, 
                val
            );
        }
    }

    pub fn rbfs1_to_add_the_new_pair_dependencies_step<GH: NumNodes>(
        &mut self,
        v_n:                 NodeId,
        source:              NodeId,
        _stack:              &Vec<NodeId>,
        tmp_subgraph_map:    &SubGraphMap<GH>,
        tmp_conn_vertex_map: &ConnVertexMap,
        scores:              &mut BetweennessScores)
    -> Result<(), BetweennessCentralityError>
    {
        self.maybe_update_all_sigmas(
            v_n,
            source,
            tmp_subgraph_map,
            tmp_conn_vertex_map
        )?;

        self.muc_attenuate_no_new(
            v_n,
            source,
            tmp_conn_vertex_map, 
            scores
        );

        self.maybe_attenuate_bc_value_for_node(
            source,
            v_n,
            scores
        );

        self.maybe_attenuate_bc_value_for_node_using_vertex_map(
            source,
            v_n,
            scores,
            tmp_subgraph_map,
            tmp_conn_vertex_map,
        );

        Ok(())
    }

    pub fn rbfs1_to_add_the_new_pair_dependencies<GH: NumNodes>(
        &mut self,
        source:              NodeId,
        stack:               &Vec<NodeId>,
        tmp_subgraph_map:    &SubGraphMap<GH>,
        tmp_conn_vertex_map: &ConnVertexMap,
        scores:              &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError>
    {
        for &v_n in stack.iter().rev() {
            self.rbfs1_to_add_the_new_pair_dependencies_step(
                v_n, 
                source, 
                stack, 
                tmp_subgraph_map, 
                tmp_conn_vertex_map, 
                scores
            )?;
        }

        Ok(())
    }

    pub fn rbfs2_to_add_the_new_pair_dependencies_step<GH: NumNodes>(
        &mut self,
        v_n:                 NodeId,
        source:              NodeId,
        _stack:              &Vec<NodeId>,
        tmp_subgraph_map:    &SubGraphMap<GH>,
        tmp_conn_vertex_map: &ConnVertexMap,
        scores:              &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError>
    {
        self.maybe_update_all_sigmas(
            v_n,
            source,
            tmp_subgraph_map,
            tmp_conn_vertex_map
        )?;

        self.muc_augment_no_new(
            v_n,
            source,
            tmp_conn_vertex_map, 
            scores
        );

        self.maybe_augment_bc_value_for_node(
            source,
            v_n,
            scores
        );

        self.maybe_augment_bc_value_for_node_using_vertex_map(
            source,
            v_n,
            scores,
            tmp_subgraph_map,
            tmp_conn_vertex_map
        );

        Ok(())
    }

    pub fn rbfs2_to_add_the_new_pair_dependencies<GH: NumNodes>(
        &mut self,
        source:              NodeId,
        stack:               &Vec<NodeId>,
        tmp_subgraph_map:    &SubGraphMap<GH>,
        tmp_conn_vertex_map: &ConnVertexMap,
        scores:              &mut BetweennessScores)
    -> Result<(), BetweennessCentralityError>
    {
        // RBFS to add the new pair dependencies
        for &v_n in stack.iter().rev() {
            self.rbfs2_to_add_the_new_pair_dependencies_step(
                v_n, 
                source, 
                stack, 
                tmp_subgraph_map, 
                tmp_conn_vertex_map, 
                scores
            )?;
        }

        Ok(())
    }

    pub fn src_dist_is_greater_than_dst_plus_one(
        &self, 
        src: NodeId, 
        dst: NodeId) -> bool
    {
        self.distance(src) > (self.distance(dst) + 1.0)
    }

    pub fn src_dist_equals_dst_plus_one(
        &self, 
        src: NodeId, 
        dst: NodeId) -> bool
    {
        self.distance(src) == (self.distance(dst) + 1.0)
    }
    
    // |src_distance-dst_distance| >= 2 (the difficult case)
    //
    pub fn iteration_2<GH: NumNodes>(
        &mut self, 
        tmp_subgraph_map:    &SubGraphMap<GH>,
        tmp_conn_vertex_map: &ConnVertexMap,
        source:              NodeId,
        src:                 NodeId,
        dst:                 NodeId,
        src_distance:        f64,
        dst_distance:        f64,
        scores:              &mut BetweennessScores) 
    -> Result<(),BetweennessCentralityError> 
    {
        if src_distance == dst_distance {
            return Ok(());
        }
        let (src, dst) = if src_distance < dst_distance { (src, dst) } else { (dst, src) };
        let mut stack: Vec<NodeId> = default!();
        let mut updated_scores = scores.clone();

        self.init_iteration2(source);

        self.iteration2_build_stack(source, &mut stack)?;

        /*
        * steps:
        * 1. do the reverse BFS and subtract the olds
        * 2. compute the new counts
        * 3. fix the order of stack
        * 4. add the new increments
        */
        self.rbfs1_to_add_the_new_pair_dependencies(
            source,
            &stack,
            tmp_subgraph_map,
            tmp_conn_vertex_map,
            &mut updated_scores,
        )?;

        self.compute_new_path_counts_and_paths(src, dst);
        self.update(src, dst);

        self.iteration2_update2()?;

        self.adjust_stack(&mut stack);

        self.resize_pair_dependencies_and_sigma_based_on_map_len();

        self.rbfs2_to_add_the_new_pair_dependencies(
            source,
            &stack,
            tmp_subgraph_map,
            tmp_conn_vertex_map,
            &mut updated_scores,
        )?;

        *scores = updated_scores;
        Ok(())
    }

    pub fn iteration2_step3_when_src_dist_is_greater_than_dst_plus_one(
        &mut self, 
        w: NodeId, 
        v: NodeId)
    -> Result<(),BetweennessCentralityError>
    {
        self.distances.set_distance_for_node(
            w, 
            self.distance(v) + 1.0
        );

        self.set_single_parent(w,v);

        self.set_path_count_for_node(w,0);

        let v_inc_paths = self.inc_path_counts_path_count_for_node(v);

        self.inc_path_counts_set_path_count_for_node(
            w, 
            v_inc_paths 
        );

        let w_inc_paths = self.inc_path_counts_path_count_for_node(w);

        self.increment_path_count_for_node(
            w, 
            w_inc_paths 
        );

        self.bfs_maybe_visit(w);

        Ok(())
    }

    pub fn iteration2_step3_when_src_dist_equals_dst_plus_one(
        &mut self, 
        w: NodeId, 
        v: NodeId)
    -> Result<(),BetweennessCentralityError>
    {
        self.inc_path_counts_increment_path_count_for_node(
            w, 
            self.inc_path_counts_path_count_for_node(v)
        );

        self.increment_path_count_for_node(
            w, 
            self.inc_path_counts_path_count_for_node(v)
        );

        if !self.has_parent(w,v) {

            self.add_parent(w,v);
        }

        self.bfs_maybe_visit(w);

        Ok(())
    }

    pub fn iteration2_step3_process_neighbor(&mut self, v: NodeId, nbr: NodeId)
    -> Result<(),BetweennessCentralityError>
    {
        if self.src_dist_is_greater_than_dst_plus_one(nbr,v) {

            self.iteration2_step3_when_src_dist_is_greater_than_dst_plus_one(nbr,v)?;

        } else if self.src_dist_equals_dst_plus_one(nbr, v) {

            self.iteration2_step3_when_src_dist_equals_dst_plus_one(nbr, v)?;
        }

        Ok(())
    }

    pub fn iteration2_step3_process(&mut self, v: NodeId) -> Result<(), BetweennessCentralityError> {
        for neighbor in self.neighbors(v) {
            self.iteration2_step3_process_neighbor(v, neighbor)?;
        }

        Ok(())
    }

    pub fn iteration2_step3(&mut self) -> Result<(), BetweennessCentralityError> {
        while let Some(v) = self.queue.dequeue() {
            self.iteration2_step3_process(v)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Attachment(usize);

    impl NumNodes for Attachment {
        fn num_nodes(&self) -> usize {
            self.0
        }
    }

    #[test]
    fn adjacent_insertion_counts_new_paths_before_forwarding_to_children() {
        let [a, b, c, d, e] = [0, 1, 2, 3, 4].map(NodeId::from);
        let mut graph = SubGraph::empty("two branches");
        graph.nodes_map_reinit(5);
        for (src, dst) in [(a, b), (a, c), (c, d), (d, e), (e, d)] {
            graph.insert_edge(&Edge::new(src, dst)).unwrap();
        }
        assert_eq!(graph.neighbors(e), vec![d]);
        graph.init_iteration1(a);
        let mut stack: Stack<NodeId> = default!();
        graph.iteration1_build_stack(b, d, &mut stack).unwrap();
        assert_eq!(graph.path_count_for_node(e), 1);
        assert_eq!(graph.new_path_counts_path_count_for_node(e), 2);
        assert_eq!(std::iter::from_fn(|| stack.pop()).count(), 5);
    }

    #[test]
    fn shortcut_reaches_descendants_and_preserves_reverse_pass_scores() {
        let nodes = [0, 1, 2, 3].map(NodeId::from);
        let [a, b, c, d] = nodes;
        let mut path = SubGraph::empty("original");
        path.nodes_map_reinit(4);
        for (src, dst) in [(a, b), (b, c), (c, d)] {
            path.insert_edge(&Edge::new(src, dst)).unwrap();
        }
        let mut graph = SubGraph::empty("working");
        graph.reset_with(&path);
        let mut components = SubGraphMap::<Attachment>::empty_mapped("attachments");
        let mut vertices = ConnVertexMap::empty_mapped("vertices");
        let mut scores = BetweennessScores::new(4, "delta");
        graph.iteration_2(&components, &vertices, a, c, a, 2.0, 0.0, &mut scores).unwrap();
        assert_eq!(graph.distance(d), 2.0);
        assert_eq!(graph.path_count_for_node(d), 1);
        assert_eq!(nodes.map(|v| scores.score_for_node(v)), [0.0, -1.0, 0.0, 0.0]);

        for v in [a, d] {
            components.set_subgraph_map_for_node(v, Arc::new(Attachment(1)));
            vertices.set_vertex_map_for_node(v, vec![]);
        }
        let mut weighted = BetweennessScores::new(4, "weighted delta");
        graph.iteration_2(&components, &vertices, a, a, c, 0.0, 2.0, &mut weighted).unwrap();
        assert_eq!(nodes.map(|v| weighted.score_for_node(v)), [0.0, -3.5, 0.0, 0.0]);
        // D2 reuses one dependency workspace. The D1 scratch maps stay clean.
        assert_eq!(nodes.map(|v| graph.new_sigmas_sigma_value_for_node(v)), [0.0; 4]);

        graph.init_iteration2(a);
        let mut stack = Vec::new();
        assert!(graph.iteration2_build_stack(b, &mut stack).is_err());
        assert!(stack.is_empty());
        graph.iteration2_build_stack(a, &mut stack).unwrap();
        stack.reverse();
        graph.adjust_stack(&mut stack);
        assert_eq!(stack, nodes);
    }

    #[test]
    fn attachment_error_reaches_caller_without_changing_scores() {
        let [a, b, c, d] = [0, 1, 2, 3].map(NodeId::from);
        let mut original = SubGraph::empty("original path");
        original.nodes_map_reinit(4);
        for (src, dst) in [(a, b), (b, c), (c, d)] {
            original.insert_edge(&Edge::new(src, dst)).unwrap();
        }
        let mut graph = SubGraph::empty("working path");
        graph.reset_with(&original);

        let mut components = SubGraphMap::empty_mapped("attachment sizes");
        components.set_subgraph_map_for_node(a, Arc::new(Attachment(1)));
        components.set_subgraph_map_for_node(b, Arc::new(Attachment(i32::MAX as usize + 1)));
        let mut vertices = ConnVertexMap::empty_mapped("attachment vertices");
        vertices.set_vertex_map_for_node(a, vec![]);
        vertices.set_vertex_map_for_node(b, vec![]);

        let mut scores = BetweennessScores::new(4, "existing scores");
        scores.set_score_for_node(c, 50.0);
        let result = graph.iteration_2(&components, &vertices, a, a, d, 0.0, 3.0, &mut scores);
        assert!(matches!(result, Err(BetweennessCentralityError::TryFromIntError(_))));
        assert_eq!([a, b, c, d].map(|node| scores.score_for_node(node)), [0.0, 0.0, 50.0, 0.0]);

        let result = graph.rbfs2_to_add_the_new_pair_dependencies(
            a,
            &vec![b],
            &components,
            &vertices,
            &mut scores,
        );
        assert!(matches!(result, Err(BetweennessCentralityError::TryFromIntError(_))));
    }
}
