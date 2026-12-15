// ---------------- [ File: icentral-calculate-bc-mem/src/calculate_bc_mem.rs ]
crate::ix!();

//-------------------------------------------[icentral/src/_bc_mem.cc]

/// Update scores and cached shortest-path DAGs before inserting an edge into `graph`.
pub fn update_bc_mem<GH>(
    bc_mem:     &mut BcMemWorkspace,
    scores:     &mut BetweennessScores,
    graph:      &Graph<GH>,
    edge:       Edge,
    workspaces: &mut WorkspaceMap) 
-> Result<(), BetweennessCentralityError> 
where Graph<GH>: MappedNodes + GetNodeIdRange
{
    let component = Component::new_from_graph_ref(graph, "update_bc_mem::component");
    let n = component.num_nodes();
    for endpoint in [edge.src, edge.dst] {
        if endpoint.val() >= n {
            return Err(BetweennessCentralityError::no_key(endpoint.val()));
        }
    }
    if edge.src == edge.dst || component.subgraph().connects(edge.src, edge.dst) {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: format!("expected a missing edge between distinct vertices, got {edge:?}"),
        });
    }
    for source in NodeIdRange::new(0, n) {
        if !workspaces.has_workspace(source) {
            return Err(BetweennessCentralityError::no_key(source.val()));
        }
    }

    let delta_bc_of_vertices = icentral_mem(
        bc_mem,
        component, 
        edge, 
        workspaces
    )?;

    for node in delta_bc_of_vertices.nodeid_range() {

        scores.increase_score_for_node(
            node,  
            delta_bc_of_vertices.score_for_node(node)
        );
    }

    Ok(())
}

fn icentral_mem(
    bc_mem:     &mut BcMemWorkspace,
    component:  Component,
    edge:       Edge,
    workspaces: &mut WorkspaceMap) 
-> Result<BetweennessScores,BetweennessCentralityError> 
{
    let subgraph_len = component.num_nodes();

    let mut delta_bc_of_vertices = BetweennessScores::new(subgraph_len, "icentral_mem::delta_bc_of_vertices");

    let (src_distances, dst_distances) = component.create_distance_maps(&edge)?;

    let mut component = component;

    for source in NodeIdRange::new(0,subgraph_len) {

        if src_distances.distance(source) != dst_distances.distance(source) {

            let workspace = workspaces.workspace_mut(source);

            apply_cached_insertion(
                bc_mem,
                &mut delta_bc_of_vertices, 
                &mut component,
                source, 
                edge, 
                workspace
            )?;
        }
    }

    Ok(delta_bc_of_vertices)
}

pub fn construct_queue_for_bc_increment_computation(
    workspace: &mut ICentralWorkspace, 
    src:       NodeId, 
    dst:       NodeId)
-> Result<NodeIdQueue,BetweennessCentralityError>
{
    let mut queue = NodeIdQueue::empty("construct_queue_for_bc_increment_computation::queue");

    queue.enqueue(dst);

    workspace.set_distance_one_step_away(dst,src);

    workspace.inc_sigmas_set_sigma_value_for_node(
        dst, 
        workspace.sigma_value_for_node(src)
    );

    workspace.visit(dst);

    Ok(queue)
}

pub fn maybe_initialize_new_sigmas_for_bc_increment_computation(
    bc_mem:    &mut BcMemWorkspace,
    workspace: &mut ICentralWorkspace)
-> Result<(), BetweennessCentralityError>  
{
    bc_mem.set_new_sigmas_from(workspace.sigmas());

    Ok(())
}

pub fn orient_edge_for_distance(
    workspace: &mut ICentralWorkspace, 
    edge:      &Edge) -> Edge 
{
    let src_distance = workspace.distance(edge.src);
    let dst_distance = workspace.distance(edge.dst);

    match src_distance > dst_distance {
        true  => edge.reversed(),
        false => *edge,
    }
}

pub fn update_level_vec(
    bc_mem:    &mut BcMemWorkspace,
    workspace: &mut ICentralWorkspace, 
    v:         NodeId) 
-> Result<(), BetweennessCentralityError>  
{
    let v_dist: usize = workspace.distance(v) as usize;

    if v_dist >= bc_mem.level_vec_len() {
        bc_mem.level_vec_resize_default(v_dist + 1);
    }

    bc_mem.level_push(v_dist,v);

    Ok(())
}

pub fn bc_increment_process_neighbor(
    bc_mem:    &mut BcMemWorkspace,
    neighbor:  NodeId,
    queue:     &mut NodeIdQueue,
    workspace: &mut ICentralWorkspace, 
    v:         NodeId) 
-> Result<(), BetweennessCentralityError>  
{
    let neighbor_dist = workspace.distance(neighbor);
    let v_dist        = workspace.distance(v);

    match neighbor_dist {
        _ if neighbor_dist > (v_dist + 1.0) => workspace.process_outer_layer_neighbor(
            bc_mem,
            neighbor, 
            queue, 
            v
        )?,
        _ if neighbor_dist == (v_dist + 1.0) => workspace.process_first_layer_neighbor(
            bc_mem,
            neighbor, 
            queue, 
            v
        )?,
        _ => {}
    }

    Ok(())
}

pub fn bc_increment_process_neighbors(
    bc_mem:    &mut BcMemWorkspace,
    queue:     &mut NodeIdQueue,
    workspace: &mut ICentralWorkspace, 
    nbr_vec:   &Vec<NodeId>, 
    v:         NodeId) 
-> Result<(), BetweennessCentralityError>  
{
    for &neighbor in nbr_vec.iter() {

        bc_increment_process_neighbor(
            bc_mem,
            neighbor, 
            queue, 
            workspace, 
            v
        )?;
    }

    Ok(())
}

pub fn bc_increment_drain_queue(
    bc_mem:    &mut BcMemWorkspace,
    workspace: &mut ICentralWorkspace, 
    component: Arc<Mutex<Component>>,
    queue:     &mut NodeIdQueue) 
-> Result<(), BetweennessCentralityError>  
{
    while let Some(v) = queue.dequeue() {

        update_level_vec(bc_mem,workspace,v)?;

        let component = component.lock()?;

        let nbr_vec = component.neighbors(v);

        bc_increment_process_neighbors(bc_mem, queue, workspace,&nbr_vec,v)?;
    }

    Ok(())
}

pub fn maybe_update_level_vec(
    bc_mem: &mut BcMemWorkspace,
    level:  usize,
    v:      NodeId) 
-> Result<(),BetweennessCentralityError>
{
    if level > 0 {
        bc_mem.level_push(level - 1,v);
    }

    Ok(())
}

/**
  | Computes the increments/decrements
  | to BC of a subgraph in @component
  | 
  | This function deals with nodes indexed
  | from 0 to N-1 in the passed subgraph and
  | knows nothing about the original graph,
  | the caller must add the deltas to the
  | BC vector of the original graph
  | 
  | Assumes @workspace has shortest path
  | info, so no BBFS is done
  | 
  | IMP: for now works for Graph component only
  |
  */
pub fn compute_bc_increments_and_decrements_of_a_subgraph_in_component(
    bc_mem:               &mut BcMemWorkspace,
    delta_bc_of_vertices: &mut BetweennessScores,
    component:            Arc<Mutex<Component>>,
    source:               NodeId,
    inserted_edge:        Edge,
    workspace:            &mut ICentralWorkspace) 

-> Result<(), BetweennessCentralityError>  
{
    let mut component = component.lock()?;
    apply_cached_insertion(bc_mem, delta_bc_of_vertices, &mut component, source, inserted_edge, workspace)
}

fn apply_cached_insertion(
    bc_mem: &mut BcMemWorkspace,
    scores: &mut BetweennessScores,
    component: &mut Component,
    source: NodeId,
    edge: Edge,
    workspace: &mut ICentralWorkspace,
) -> Result<(), BetweennessCentralityError> {
    if workspace.distance(edge.src) == workspace.distance(edge.dst) {
        return Ok(());
    }

    // A caller may have prepared both BFS passes, consuming the stack while
    // retaining the distances and parents. Recover the order without a BFS.
    if workspace.stack_len() == 0 {
        let order = bc_mem.stack_buffer_mut();
        order.clear();
        order.extend(
            NodeIdRange::new(0, component.num_nodes())
                .into_iter()
                .filter(|&v| !workspace.distance_is_infinite(v)),
        );
        order.sort_unstable_by(|&a, &b| workspace.distance(a).total_cmp(&workspace.distance(b)));
        for &v in order.iter() {
            workspace.stack_push(v);
        }
    }

    rbfs(scores, component, source, workspace, Some(RbfsOperation::Subtraction))?;
    partial_bbfs_addition(workspace, component, source, edge)?;

    let order = bc_mem.stack_buffer_mut();
    order.clear();
    order.extend((0..workspace.stack_len()).map(|i| workspace.stack_node_at_index(i)));
    rbfs(scores, component, source, workspace, Some(RbfsOperation::Addition))?;
    if workspace.stack_len() == 0 {
        for &v in order.iter() {
            workspace.stack_push(v);
        }
    }

    workspace.inc_sigmas_fill_sigmas(0.0);
    workspace.fill_visit_markers(false);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_layer_scan_ignores_same_and_previous_layers() {
        let mut memory = BcMemWorkspace::empty("memory");
        let mut workspace = ICentralWorkspace::new_init_all(3, "workspace");
        let mut queue = NodeIdQueue::empty("scan");
        let [previous, same, current] = [0, 1, 2].map(NodeId::from);
        workspace.set_distance_for_node(previous, 0.0);
        workspace.set_distance_for_node(same, 1.0);
        workspace.set_distance_for_node(current, 1.0);

        for neighbor in [previous, same] {
            bc_increment_process_neighbor(&mut memory, neighbor, &mut queue, &mut workspace, current)
                .unwrap();
        }
        assert_eq!(queue.dequeue(), None);
        assert_eq!(workspace.distance(previous), 0.0);
        assert_eq!(workspace.distance(same), 1.0);
    }
}

pub fn increment_computation_process_unvisited(
    bc_mem:               &mut BcMemWorkspace,
    workspace:            &mut ICentralWorkspace, 
    w:                    NodeId, 
    level:                usize,
    source:               NodeId,
    delta_bc_of_vertices: &mut BetweennessScores) 
-> Result<(),BetweennessCentralityError>
{
    if workspace.unvisited(w) {

        workspace.visit(w);

        let old_delta = workspace.delta_value_for_node(w);

        let parents = workspace.parents_for_node(w);

        for &v in parents.iter() {

            let attenuation_step = workspace.calculate_deltas_step(v,w);

            workspace.attenuate_delta_value_for_node(
                v, 
                attenuation_step
            );

            let sigma_ratio = bc_mem.new_sigmas_sigma_ratio(v,w);

            let augmentation_step = workspace.calculate_deltas_step_with_sigma_ratio(
                sigma_ratio,
                w
            );

            workspace.increment_delta_value_for_node(
                v, 
                augmentation_step
            );

            maybe_update_level_vec(bc_mem,level,v)?;
        }

        for v in bc_mem.new_parents_parents_for_node(w) {

            let sigma_ratio = bc_mem.new_sigmas_sigma_ratio(v,w);

            workspace.increment_delta_value_for_node(
                v, 
                sigma_ratio * (1.0 + workspace.delta_value_for_node(w))
            );

            if level > 0 {
                bc_mem.level_push(level - 1,v);
            }
        }

        // has to update parents with new_parents
        // for the next edge insertions
        //
        workspace.set_parents_for_node(
            w, 
            bc_mem.new_parents_parents_for_node(w)
        );

        if w != source {

            delta_bc_of_vertices.decrease_score_for_node(
                w, 
                old_delta / 2.0
            );

            delta_bc_of_vertices.increase_score_for_node(
                w, 
                workspace.delta_value_for_node(w) / 2.0
            );
        }
    }

    Ok(())
}
