// ---------------- [ File: icentral-alg/src/icentral_iter.rs ]
crate::ix!();

use crate::icentral_alg::validate_node;

pub fn icentral_iter_insertion(
    _subgraph_len: usize,
    delta_bc_of_vertices: &mut BetweennessScores,
    component: &Component,
    source: NodeId,
    edge: Edge,
    workspace: &mut ICentralWorkspace,
    _dd: f64,
    _use_d_1: bool,
    _op: Operation,
) -> Result<(), BetweennessCentralityError> {
    bbfs(None, workspace, component, source)?;
    rbfs(
        delta_bc_of_vertices,
        component,
        source,
        workspace,
        Some(RbfsOperation::Subtraction),
    )?;
    partial_bbfs_addition(workspace, component, source, edge)?;
    rbfs(
        delta_bc_of_vertices,
        component,
        source,
        workspace,
        Some(RbfsOperation::Addition),
    )
}

pub fn icentral_iter_deletion(
    delta_bc_of_vertices: &mut BetweennessScores,
    component: &Component,
    source: NodeId,
    edge: Edge,
    workspace: &mut ICentralWorkspace,
) -> Result<(), BetweennessCentralityError> {
    bbfs(None, workspace, component, source)?;
    rbfs(
        delta_bc_of_vertices,
        component,
        source,
        workspace,
        Some(RbfsOperation::Subtraction),
    )?;
    partial_bbfs_deletion_from_snapshot(workspace, component, source, &edge)?;
    rbfs(
        delta_bc_of_vertices,
        component,
        source,
        workspace,
        Some(RbfsOperation::Addition),
    )
}

/// Accumulates a single source's score changes in component-local ID space.
pub fn icentral_iter(
    delta_bc_of_vertices: &mut BetweennessScores,
    component: &Component,
    source: NodeId,
    edge: Edge,
    workspace: &mut ICentralWorkspace,
    dd: Option<f64>,
    use_d_1: Option<bool>,
    op: Option<Operation>,
) -> Result<(), BetweennessCentralityError> {
    validate_node(component, source)?;
    validate_node(component, edge.src)?;
    validate_node(component, edge.dst)?;

    let dd = dd.unwrap_or(-1.0);
    let edge = if dd > 0.0 { edge.reversed() } else { edge };
    let use_d_1 = use_d_1.unwrap_or(true);
    let op = op.unwrap_or_default();

    let len = component.num_nodes();
    workspace.init_all(len);

    match op {
        Operation::Insertion => icentral_iter_insertion(
            len,
            delta_bc_of_vertices,
            component,
            source,
            edge,
            workspace,
            dd.abs(),
            use_d_1,
            op,
        ),
        Operation::Deletion => {
            icentral_iter_deletion(delta_bc_of_vertices, component, source, edge, workspace)
        }
    }
}
