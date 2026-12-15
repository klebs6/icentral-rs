// ---------------- [ File: icentral-subgraph/src/update_sigmas.rs ]
crate::ix!();

fn attachment_pair_count<GH: NumNodes>(
    node: NodeId,
    source: NodeId,
    subgraph_map: &SubGraphMap<GH>,
    conn_vertex_map: &ConnVertexMap,
) -> Result<Option<f64>, BetweennessCentralityError> {
    if !conn_vertex_map.has_mapping_for_node(source) {
        return Ok(None);
    }
    if !subgraph_map.has_mapping_for_node(source) {
        return Err(BetweennessCentralityError::no_key(source.val()));
    }
    if source == node || !conn_vertex_map.has_mapping_for_node(node) {
        return Ok(None);
    }
    if !subgraph_map.has_mapping_for_node(node) {
        return Err(BetweennessCentralityError::no_key(node.val()));
    }

    let source_size = i32::try_from(subgraph_map.subgraph_for_node(source).num_nodes())?;
    let node_size = i32::try_from(subgraph_map.subgraph_for_node(node).num_nodes())?;
    Ok(Some(f64::from(source_size) * f64::from(node_size)))
}

pub trait UpdateSigmas {

    fn maybe_update_all_sigmas<GH: NumNodes>(
        &mut self, 
        v_n:             NodeId, 
        source:          NodeId, 
        subgraph_map:    &SubGraphMap<GH>, 
        conn_vertex_map: &ConnVertexMap)
    -> Result<(),BetweennessCentralityError>;

    fn maybe_update_all_sigmas_and_do_new<GH: NumNodes>(
        &mut self, 
        v_n:             NodeId, 
        source:          NodeId, 
        subgraph_map:    &SubGraphMap<GH>, 
        conn_vertex_map: &ConnVertexMap)
    -> Result<(),BetweennessCentralityError>;

    fn update_all_sigmas(&mut self, v_p: NodeId, v_n: NodeId);

    fn update_new_sigmas(&mut self, v_p: NodeId, v_n: NodeId);

    fn update_sigmas(&mut self, v_p: NodeId, v_n: NodeId);
}

impl UpdateSigmas for SubGraph {

    fn maybe_update_all_sigmas<GH: NumNodes>(
        &mut self, 
        v_n:             NodeId, 
        source:          NodeId, 
        subgraph_map:    &SubGraphMap<GH>, 
        conn_vertex_map: &ConnVertexMap)
    -> Result<(),BetweennessCentralityError> 
    {
        if let Some(pair_count) = attachment_pair_count(v_n, source, subgraph_map, conn_vertex_map)? {
            self.increment_sigma_value_for_node(v_n, pair_count);
        }

        Ok(())
    }

    fn maybe_update_all_sigmas_and_do_new<GH: NumNodes>(
        &mut self, 
        v_n:             NodeId, 
        source:          NodeId, 
        subgraph_map:    &SubGraphMap<GH>, 
        conn_vertex_map: &ConnVertexMap)
    -> Result<(),BetweennessCentralityError> 
    {
        if let Some(pair_count) = attachment_pair_count(v_n, source, subgraph_map, conn_vertex_map)? {
            self.increment_sigma_value_for_node(v_n, pair_count);
            self.new_sigmas_increment_sigma_value_for_node(v_n, pair_count);
        }

        Ok(())
    }

    fn update_all_sigmas(&mut self, v_p: NodeId, v_n: NodeId)
    {
        self.update_sigmas(v_p,v_n);
        self.update_new_sigmas(v_p,v_n);
    }

    fn update_new_sigmas(&mut self, v_p: NodeId, v_n: NodeId)
    {
        let new_sp_sn = self.new_path_counts_path_count_ratio(v_p,v_n);

        self.new_sigmas.update(
            v_p,
            v_n,
            new_sp_sn
        );
    }

    fn update_sigmas(&mut self, v_p: NodeId, v_n: NodeId)
    {
        let sp_sn = self.path_count_ratio(v_p,v_n);

        self.sigmas.update(
            v_p,
            v_n,
            sp_sn
        );
    }
}
