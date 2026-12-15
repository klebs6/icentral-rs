// ---------------- [ File: icentral-rbfs/src/rbfs_bcc.rs ]
crate::ix!();

pub fn rbfs_bcc(
    delta_bc_of_vertices: &mut BetweennessScores,
    component: &Component,
    source: NodeId,
    workspace: &mut ICentralWorkspace,
    op: &Option<RbfsOperation>,
) -> Result<(), BetweennessCentralityError> {
    let outside_source = component.subgraph_micentraltude_through_articulation_point(source);
    let score_sign = match op {
        Some(RbfsOperation::Addition) => Some(1.0),
        Some(RbfsOperation::Subtraction) => Some(-1.0),
        None => None,
    };
    workspace.capital_deltas_deltas_fill_to_len(component.num_nodes(), 0.0);

    for idx in (0..workspace.stack_len()).rev() {
        let node = workspace.stack_node_at_index(idx);
        let path_count = crate::rbfs::check_path_count(workspace, node)?;
        let dependency = workspace.delta_value_for_node(node);

        // Endpoints outside the block route through their articulation points.
        // The capital dependency carries pairs with both endpoints outside.
        let mut capital = 0.0;
        if outside_source > 0.0 {
            let outside_node = component.subgraph_micentraltude_through_articulation_point(node);
            let outside_pairs = outside_source * outside_node;
            workspace.capital_deltas_increment_delta_value_for_node(node, outside_pairs);
            capital = workspace.capital_deltas_delta_value_for_node(node);
        }

        for parent in workspace.parents_for_node(node) {
            let share = workspace.sigma_value_for_node(parent) / path_count;
            workspace.increment_delta_value_for_node(parent, share * (1.0 + dependency));
            if outside_source > 0.0 {
                workspace.capital_deltas_increment_delta_value_for_node(parent, share * capital);
            }
        }

        if let Some(sign) = score_sign {
            if node != source {
                delta_bc_of_vertices.increase_score_for_node(node, sign * dependency / 2.0);
            }
            if outside_source > 0.0 {
                delta_bc_of_vertices
                    .increase_score_for_node(node, sign * dependency * outside_source);
                delta_bc_of_vertices.increase_score_for_node(node, sign * capital / 2.0);
            }
        }
    }
    Ok(())
}
