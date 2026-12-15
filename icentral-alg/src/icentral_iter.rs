// ---------------- [ File: icentral-alg/src/icentral_iter.rs ]
crate::ix!();

use crate::icentral_alg::{validate_edit, validate_node};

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
    icentral_iter(
        delta_bc_of_vertices,
        component,
        source,
        edge,
        workspace,
        None,
        None,
        Some(Operation::Insertion),
    )
}

pub fn icentral_iter_deletion(
    delta_bc_of_vertices: &mut BetweennessScores,
    component: &Component,
    source: NodeId,
    edge: Edge,
    workspace: &mut ICentralWorkspace,
) -> Result<(), BetweennessCentralityError> {
    icentral_iter(
        delta_bc_of_vertices,
        component,
        source,
        edge,
        workspace,
        None,
        None,
        Some(Operation::Deletion),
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
    _use_d_1: Option<bool>,
    op: Option<Operation>,
) -> Result<(), BetweennessCentralityError> {
    validate_node(component, source)?;
    let op = op.unwrap_or_default();
    validate_edit(component, edge, op)?;
    let edge = if dd.unwrap_or(-1.0) > 0.0 {
        edge.reversed()
    } else {
        edge
    };
    score_validated_source(delta_bc_of_vertices, component, source, edge, workspace, op)
}

/// The caller has validated the source and the edit on this component.
/// Batched updates share that validation across all affected sources.
pub(crate) fn score_validated_source(
    scores: &mut BetweennessScores,
    component: &Component,
    source: NodeId,
    edge: Edge,
    workspace: &mut ICentralWorkspace,
    op: Operation,
) -> Result<(), BetweennessCentralityError> {
    workspace.init_all(component.num_nodes());
    bbfs(None, workspace, component, source)?;
    rbfs(
        scores,
        component,
        source,
        workspace,
        Some(RbfsOperation::Subtraction),
    )?;
    match op {
        Operation::Insertion => partial_bbfs_addition(workspace, component, source, edge)?,
        Operation::Deletion => {
            partial_bbfs_deletion_from_snapshot(workspace, component, source, &edge)?
        }
    }
    rbfs(
        scores,
        component,
        source,
        workspace,
        Some(RbfsOperation::Addition),
    )
}
