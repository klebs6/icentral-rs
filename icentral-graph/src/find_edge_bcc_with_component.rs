// ---------------- [ File: icentral-graph/src/find_edge_bcc_with_component.rs ]
crate::ix!();

impl<GH> Graph<GH>
where
    GH: BccGraphHashInterface + GetNodeIdRange + GetNeighborsForNode + RemoveEdge,
{
    /// Read the block from the topology containing the edited edge.
    /// For insertion, remove the edge only from the component passed to the scorer.
    pub fn prepare_edge_bcc(
        &mut self,
        component: &mut Component,
        edge: &Edge,
        keep_edge: bool,
    ) -> Result<(), BetweennessCentralityError> {
        if !self.edges.connects(edge.src, edge.dst) {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: format!("edge {edge:?} is absent from the graph"),
            });
        }

        let mut block = GH::empty("edge biconnected component");
        self.find_edge_bcc_subgraph(&mut block, edge)?;
        let attachments = self.bcc_attachments(&block.nodeid_range());

        if !keep_edge {
            block.remove_edge(edge)?;
        }
        component.reset_subgraph_with(&mut block);
        component.clear_articulation_points();
        for (vertex, sizes) in attachments {
            component.map_articulation_point(component.label_map_outin(vertex), &sizes);
        }
        Ok(())
    }

    pub(crate) fn bcc_attachments(&self, vertices: &[NodeId]) -> Vec<(NodeId, Vec<usize>)> {
        // Each outside branch meets this block at exactly one articulation
        // point. Mark the full block so an outside traversal cannot re-enter it.
        let mut visited: HashSet<_> = vertices.iter().copied().collect();
        let mut pending = Vec::new();
        let mut attachments = Vec::new();
        for &vertex in vertices {
            let sizes = self.gather_bcc_attachment_sizes(vertex, &mut visited, &mut pending);
            if !sizes.is_empty() {
                attachments.push((vertex, sizes));
            }
        }
        attachments
    }

    pub(crate) fn gather_bcc_attachment_sizes(
        &self,
        vertex: NodeId,
        visited: &mut HashSet<NodeId>,
        pending: &mut Vec<NodeId>,
    ) -> Vec<usize> {
        let mut sizes = Vec::new();
        for neighbor in self.neighbors(vertex) {
            if !visited.insert(neighbor) {
                continue;
            }
            pending.push(neighbor);
            let mut size = 0;
            while let Some(next) = pending.pop() {
                size += 1;
                for target in self.neighbors(next) {
                    if visited.insert(target) {
                        pending.push(target);
                    }
                }
            }
            sizes.push(size);
        }
        sizes
    }
}

impl<GH> FindEdgeBccWithComponent<GH> for Graph<GH>
where
    GH: BccGraphHashInterface + GetNodeIdRange + GetNeighborsForNode + RemoveEdge,
{
    fn find_edge_bcc_with_component_step(
        &mut self,
        graph: &GH,
        vertex: NodeId,
        component: &mut Component,
        _edge: &Edge,
    ) -> Result<(), BetweennessCentralityError> {
        let mut visited = graph.nodeid_range().into_iter().collect();
        let sizes = self.gather_bcc_attachment_sizes(vertex, &mut visited, &mut Vec::new());
        component.map_articulation_point(vertex, &sizes);
        Ok(())
    }

    fn find_edge_bcc_with_component(
        &mut self,
        component: &mut Component,
        edge: &Edge,
    ) -> Result<(), BetweennessCentralityError> {
        if self.edges.connects(edge.src, edge.dst) {
            return Err(BetweennessCentralityError::DuplicateEdgeInsertion { edge: *edge });
        }
        for node in [edge.src, edge.dst] {
            if !self.nodes_map.has_map_for_node(node) {
                return Err(BetweennessCentralityError::no_key(node.val()));
            }
        }
        if edge.src == edge.dst {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: format!("self-loop {edge:?} is outside simple graph update mode"),
            });
        }

        let bc_computed = self.bc_computed;
        let muc_index_current = self.muc_index_current;
        self.insert_edge(edge)?;
        let result = self.prepare_edge_bcc(component, edge, false);
        let restored = self.remove_edge(edge);
        if restored.is_ok() {
            self.bc_computed = bc_computed;
            self.muc_index_current = muc_index_current;
        }
        result.and(restored)
    }
}
