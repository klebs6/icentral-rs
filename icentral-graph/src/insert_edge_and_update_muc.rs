// ---------------- [ File: icentral-graph/src/insert_edge_and_update_muc.rs ]
crate::ix!();

impl<GH> Graph<GH>
where
    GH: GraphHashMucInterface,
    Self: FindMucs,
{
    /// Insert an edge and keep the minimum-union-cycle index consistent.
    pub fn try_insert_edge_update_muc(&mut self, edge: &Edge) -> Result<(), BetweennessCentralityError> {
        for node in [edge.src, edge.dst] {
            if !self.has_map_for_node(node) {
                return Err(BetweennessCentralityError::no_key(node.val()));
            }
        }
        if edge.src == edge.dst {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: format!("cannot insert a self-loop into the minimum-union-cycle index: {edge:?}"),
            });
        }
        // A normal insertion can leave membership stale even when the
        // requested edge is already present in the graph.
        if !self.muc_index_current {
            self.find_mucs_fast()?;
        }
        if self.has_edge(edge) {
            return Ok(());
        }

        let src = self.nodeid_to_mucid(edge.src);
        let dst = self.nodeid_to_mucid(edge.dst);
        self.insert_edge(edge)?;
        if src == dst {
            if let Err(error) = self.muc_mut(src).insert_edge(edge) {
                self.remove_edge(edge)?;
                return Err(error);
            }
        } else if let Err(error) = self.find_mucs_fast() {
            self.remove_edge(edge)?;
            self.find_mucs_fast()?;
            return Err(error);
        }
        self.muc_index_current = true;
        Ok(())
    }
}

impl<GH> InsertEdgeUpdateMuc for Graph<GH>
where
    GH: GraphHashMucInterface,
    Self: FindMucs,
{
    fn insert_edge_and_update_muc_when_full_edge_contained_in_muc(
        &mut self,
        edge: &Edge,
        _src_muc_id: MinimumUnionCycleId,
    ) {
        self.insert_edge_update_muc(edge);
    }

    fn insert_edge_and_update_muc_when_we_are_not_in_the_same_muc(
        &mut self,
        edge: &Edge,
        _src_muc_id: MinimumUnionCycleId,
        _dst_muc_id: MinimumUnionCycleId,
    ) -> Result<(), BetweennessCentralityError> {
        self.try_insert_edge_update_muc(edge)
    }

    fn insert_edge_update_muc(&mut self, edge: &Edge) {
        if let Err(error) = self.try_insert_edge_update_muc(edge) {
            error!("could not update minimum-union cycles for {edge:?}: {error:?}");
        }
    }
}
