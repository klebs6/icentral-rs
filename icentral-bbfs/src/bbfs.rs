// ---------------- [ File: icentral-bbfs/src/bbfs.rs ]
crate::ix!();

/**
  | If dd=1 will compute both old values
  | and new values to eliminate need for
  | PartialBFS later
  | 
  | IMP: edge.src is assumed to be closer
  | to the source than edge.dst
  |
  */
pub fn bbfs(
    maybe_config:  Option<BBFSConfig>,
    workspace:     &mut ICentralWorkspace,
    component:     &Component,

    // source of the iteration
    source:        NodeId)
-> Result<(),BetweennessCentralityError> 
{
    if source.val() >= component.num_nodes() {
        return Err(BCError::no_key(source.val()));
    }
    let config = maybe_config.unwrap_or_default();

    let mut queue = bbfs_initialize(&config, workspace, source)?;

    debug!(
        "running bbfs from source: {}, config: {:?}, initial_queue: {:#?}", 
        source, 
        config, 
        queue
    );

    while let Some(nodeid) = queue.dequeue() {

        debug!("bbfs processing nodeid {} from queue", nodeid);

        workspace.stack_push(nodeid);

        bbfs_step(
            workspace,
            nodeid, 
            &config, 
            component, 
            &mut queue
        )?;
    }

    Ok(())
}

fn bbfs_initialize(
    config:    &BBFSConfig,
    workspace: &mut ICentralWorkspace,
    source:    NodeId)
-> Result<NodeIdQueue,BetweennessCentralityError>
{
    let mut queue = NodeIdQueue::empty("bbfs_initialize::queue");

    debug!("bbfs_initialize -- initializing sigma and distance values for source node {}", source);

    //  Assumes workspace is initialized
    workspace.set_sigma_value_for_node(source, 1.0);
    workspace.set_distance_for_node(source, 0.0);

    if config.handle_new_sigmas() {

        debug!("also setting `new_sigmas` sigma value for source node {}", source);

        workspace.new_sigmas_set_sigma_value_for_node(source, 1.0);
    }

    debug!("adding source node to queue {}", queue.name());

    queue.enqueue(source);

    Ok(queue)
}

fn bbfs_step(
    workspace: &mut ICentralWorkspace,
    nodeid:    NodeId,
    config:    &BBFSConfig, 
    component: &Component, 
    queue:     &mut NodeIdQueue

) -> Result<(),BetweennessCentralityError> {

    if config.handle_new_sigmas() {

        let edge = config.edge();

        if nodeid == edge.dst {

            let val = workspace.sigma_value_for_node(edge.src);

            debug!("updating sigmas for node={} with val={}", nodeid, val);

            workspace.new_sigmas_increment_sigma_value_for_node(nodeid, val);
        }
    }

    debug!(
        "component.subgraph {:#?}", 
        component.subgraph()
    );

    let nbrs = component.neighbors(nodeid);

    debug!("nbrs: {:#?}", nbrs);

    for &v_n in nbrs.iter() {

        debug!("bbfs from node={}, scanning neighbor={}", nodeid, v_n);

        if workspace.distance_is_infinite(v_n) {

            debug!(
                "found that neighbor={} is infinite distance away from node={}! enqueuing and setting as one step away", 
                v_n, 
                nodeid
            );

            queue.enqueue(v_n);

            workspace.set_distance_one_step_away(v_n,nodeid);

        } else {

            let dist = workspace.distance(v_n);

            debug!("found neighbor={}! {} steps away", v_n, dist);
        }

        if workspace.distance(v_n) == workspace.distance(nodeid) + 1.0 {

            debug!(
                "distance of neighbor={} is one step away from node={}, will increment sigma value", 
                v_n, 
                nodeid
            );

            workspace.increment_sigma_value_for_node(
                v_n, 
                workspace.sigma_value_for_node(nodeid)
            );

            if config.handle_new_sigmas() {

                workspace.new_sigmas_increment_sigma_value_for_node(
                    v_n, 
                    workspace.new_sigmas_sigma_value_for_node(nodeid)
                );
            }

            debug!("parenting {} to its neighbor {}", nodeid, v_n);

            workspace.add_parent(v_n, nodeid);
        }
    }

    debug!("bbfs_step, finished processing {} neighbors for node={}", nbrs.len(), nodeid);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use icentral_edges::InsertEdge;
    use icentral_graph_hash::GraphHash;

    #[test]
    fn counts_an_added_equal_length_route_through_its_descendant() {
        let mut graph = GraphHash::empty("path with a tail");
        for vertex in 0..4 {
            graph.insert_edge(&Edge::new_with_ids(vertex, vertex + 1)).unwrap();
        }
        let component = Component::new_from_graph_ref(&graph, "path with a tail");
        let mut workspace = ICentralWorkspace::new_init_all(5, "test BF traversal");
        let config = BBFSConfig::new_rbfs_d1(Edge::new_with_ids(0, 3));
        bbfs(Some(config), &mut workspace, &component, NodeId::from(1)).unwrap();

        assert_eq!(workspace.stack_len(), 5);
        assert_eq!(workspace.distance(NodeId::from(4)), 3.0);
        assert_eq!(workspace.sigma_value_for_node(NodeId::from(4)), 1.0);
        assert_eq!(workspace.new_sigmas_sigma_value_for_node(NodeId::from(4)), 2.0);
        assert_eq!(workspace.parents_for_node(NodeId::from(3)), [NodeId::from(2)]);
        assert!(matches!(bbfs(None, &mut workspace, &component, NodeId::from(5)), Err(BCError::NoKey { key: 5 })));
    }
}
