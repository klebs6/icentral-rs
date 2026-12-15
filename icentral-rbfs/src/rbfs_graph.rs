// ---------------- [ File: icentral-rbfs/src/rbfs_graph.rs ]
crate::ix!();

/// Accumulate dependencies in reverse BFS order. Passing `None` computes
/// dependencies without changing scores.
pub fn rbfs_graph(
    delta_bc_of_vertices: &mut BetweennessScores,
    source: NodeId,
    workspace: &mut ICentralWorkspace,
    op: &Option<RbfsOperation>,
) -> Result<(), BetweennessCentralityError> {
    info!("running rbfs from source: {}, op: {:?}", source, op);

    // Insertion reorders this stack between subtracting and adding dependencies.
    let preserve_stack = matches!(op, Some(RbfsOperation::Subtraction));
    for index in (0..workspace.stack_len()).rev() {
        let w = if preserve_stack {
            workspace.stack_node_at_index(index)
        } else {
            workspace.stack_pop().expect("one stack entry per reverse step")
        };

        rbfs_graph_step(w, delta_bc_of_vertices, source, workspace, op)?;
    }

    debug!("updated delta_bc_of_vertices: {:?}", delta_bc_of_vertices);
    Ok(())
}

fn rbfs_graph_step(
    w: NodeId,
    scores: &mut BetweennessScores,
    source: NodeId,
    workspace: &mut ICentralWorkspace,
    op: &Option<RbfsOperation>,
) -> Result<(), BetweennessCentralityError> {
    let path_count = crate::rbfs::check_path_count(workspace, w)?;
    debug!("rbfs_graph, processing item from stack, {}", w);
    let dependency = workspace.delta_value_for_node(w);
    for parent in workspace.parents_for_node(w) {
        let share = workspace.sigma_value_for_node(parent) / path_count;
        workspace.increment_delta_value_for_node(parent, share * (1.0 + dependency));
    }

    // Each unordered pair contributes once from each endpoint.
    if w != source {
        match op {
            Some(RbfsOperation::Addition) => scores.increase_score_for_node(w, dependency / 2.0),
            Some(RbfsOperation::Subtraction) => scores.decrease_score_for_node(w, dependency / 2.0),
            None => {}
        }
    }
    Ok(())
}
