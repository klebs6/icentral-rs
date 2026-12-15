// ---------------- [ File: icentral-alg/src/icentral_block.rs ]
crate::ix!();

use crate::icentral_alg::{affected_sources, score_sources, write_delta};

pub fn icentral_block(
    delta_bc_of_vertices: Arc<Mutex<BetweennessScores>>,
    component: Arc<Mutex<Component>>,
    edge: Edge,
    source_vec: Arc<Mutex<Vec<NodeId>>>,
    op: Operation,
) -> Result<(), BetweennessCentralityError> {
    let candidates = source_vec.lock()?.clone();
    let result = {
        let component = component.lock()?;
        let sources = affected_sources(&component, edge, op, candidates)?;
        score_sources(&component, edge, op, &sources)?
    };
    let mut output = delta_bc_of_vertices.lock()?;
    write_delta(&mut output, &result);
    Ok(())
}
