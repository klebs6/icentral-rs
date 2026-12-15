// ---------------- [ File: icentral-rbfs/src/rbfs.rs ]
crate::ix!();

#[derive(Debug)]
pub enum RbfsOperation {
    Addition,
    Subtraction,
}

pub(crate) fn check_path_count(
    workspace: &ICentralWorkspace,
    node: NodeId,
) -> Result<f64, BetweennessCentralityError> {
    let count = workspace.sigma_value_for_node(node);
    if count.is_finite() && count > 0.0 {
        return Ok(count);
    }
    Err(BetweennessCentralityError::DataMismatch {
        msg: format!("invalid shortest-path count {count} at {node}"),
    })
}

pub fn rbfs(
    delta_bc_of_vertices: &mut BetweennessScores,

    // component could be BiconnectedComponents,
    // MinimumUnionCycle, or just a graph
    component: &Component,
    source_of_the_iteration: NodeId,
    workspace: &mut ICentralWorkspace,
    op: Option<RbfsOperation>,
) -> Result<(), BetweennessCentralityError> {
    debug!("running rbfs from source={}", source_of_the_iteration);

    let len = component.num_nodes();

    workspace.deltas_fill_to_len(len, 0.0);

    match component.ty() {
        CompType::Graph => rbfs_graph(
            delta_bc_of_vertices,
            source_of_the_iteration,
            workspace,
            &op,
        )?,

        CompType::BiconnectedComponent => rbfs_bcc(
            delta_bc_of_vertices,
            component,
            source_of_the_iteration,
            workspace,
            &op,
        )?,
        CompType::MinimumUnionCycle => {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: "reverse BFS requires a graph or biconnected component".into(),
            });
        }
    }

    Ok(())
}
