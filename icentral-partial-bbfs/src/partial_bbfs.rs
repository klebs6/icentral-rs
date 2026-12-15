// ---------------- [ File: icentral-partial-bbfs/src/partial_bbfs.rs ]
crate::ix!();

pub fn update_workspace_for_partial_bbfs_addition(
    workspace: &mut ICentralWorkspace,
    component: &Component,
    queue: &mut NodeIdQueue,
) -> Result<(), BetweennessCentralityError> {
    while let Some(v) = queue.dequeue() {
        let nbrs = component.neighbors(v);

        for &w in nbrs.iter() {
            workspace.update_for_partial_bbfs_addition(queue, w, v);
        }
    }

    Ok(())
}

pub fn partial_bbfs_addition(
    workspace: &mut ICentralWorkspace,
    component: &Component,
    source: NodeId,
    inserted_edge: Edge,
) -> Result<(), BetweennessCentralityError> {
    // In particular, a consuming reverse pass may have emptied the stack.
    // Reject a missing or mismatched snapshot before changing any parents.
    if workspace.stack_len() == 0 || workspace.stack_node_at_index(0) != source {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: format!("expected a BFS stack rooted at {source} before insertion"),
        });
    }
    let src_distance = workspace.distance(inserted_edge.src);
    let dst_distance = workspace.distance(inserted_edge.dst);
    if src_distance == dst_distance {
        return Ok(());
    }

    let edge = if src_distance > dst_distance {
        inserted_edge.reversed()
    } else {
        inserted_edge
    };
    let (src, dst) = (edge.src, edge.dst);

    // The old BFS stack only contains vertices reachable before insertion.
    if workspace.distance_is_infinite(dst) {
        workspace.stack_push(dst);
    }

    workspace.compute_new_path_counts_and_paths(src, dst);

    let mut queue = NodeIdQueue::empty("partial_bbfs_addition::queue");

    queue.enqueue(dst);

    workspace.set_distance_one_step_away(dst, src);

    workspace.inc_sigmas_set_sigma_value_for_node(dst, workspace.sigma_value_for_node(src));

    workspace.visit(dst);

    update_workspace_for_partial_bbfs_addition(workspace, component, &mut queue)?;

    workspace.fix_order_of_workspace_stack();

    Ok(())
}

/// Updates a valid pre-deletion BFS snapshot. An alternate shortest-path
/// parent keeps every distance unchanged, so only affected path counts need
/// updating. Losing the last parent can change distances and reachability.
pub fn partial_bbfs_deletion_from_snapshot(
    workspace: &mut ICentralWorkspace,
    component: &Component,
    source: NodeId,
    deleted_edge: &Edge,
) -> Result<(), BetweennessCentralityError> {
    let (upstream, downstream) =
        if workspace.distance(deleted_edge.src) <= workspace.distance(deleted_edge.dst) {
            (deleted_edge.src, deleted_edge.dst)
        } else {
            (deleted_edge.dst, deleted_edge.src)
        };
    let mut parents = workspace.parents_for_node(downstream);
    let parent_count = parents.len();
    parents.retain(|&parent| parent != upstream);
    if parents.len() == parent_count {
        return Ok(());
    }
    if parents.is_empty() {
        return partial_bbfs_deletion(workspace, component, source, deleted_edge);
    }

    workspace.set_parents_for_node(downstream, parents);
    let mut queued = vec![false; component.num_nodes()];
    queued[downstream.val()] = true;
    let mut affected = NodeIdQueue::empty("partial_bbfs_deletion::affected");
    affected.enqueue(downstream);
    while let Some(node) = affected.dequeue() {
        // Sum the remaining parents directly, so losing a large parent count
        // cannot round away a much smaller surviving count.
        let count = workspace
            .parents_for_node(node)
            .iter()
            .map(|&parent| workspace.sigma_value_for_node(parent))
            .sum();
        workspace.set_sigma_value_for_node(node, count);
        for &next in component.neighbors(node).iter() {
            if !queued[next.val()] && workspace.distance_is_one_step_away(next, node) {
                queued[next.val()] = true;
                affected.enqueue(next);
            }
        }
    }
    Ok(())
}

/// Rebuilds the source's BFS snapshot while excluding the deleted edge.
pub fn partial_bbfs_deletion(
    workspace: &mut ICentralWorkspace,
    component: &Component,
    source: NodeId,
    deleted_edge: &Edge,
) -> Result<(), BetweennessCentralityError> {
    let mut queue = NodeIdQueue::empty("partial_bbfs_deletion::queue");

    workspace.init_all(component.num_nodes());
    workspace.sigma_set_node_to_one(source);
    workspace.set_distance_zero(source);

    queue.enqueue(source);

    while let Some(v_i) = queue.dequeue() {
        workspace.stack_push(v_i);

        let nbrs = component.neighbors(v_i);

        for &v_n in nbrs.iter() {
            if deleted_edge.connects_nodes(v_i, v_n) {
                continue;
            }

            if workspace.distance_is_infinite(v_n) {
                queue.enqueue(v_n);

                workspace.set_distance_one_step_away(v_n, v_i);
            }

            if workspace.distance_is_one_step_away(v_n, v_i) {
                let sn = workspace.sigma_value_for_node(v_n);
                let si = workspace.sigma_value_for_node(v_i);

                workspace.set_sigma_value_for_node(v_n, sn + si);

                workspace.add_parent(v_n, v_i);
            }
        }
    }

    Ok(())
}
