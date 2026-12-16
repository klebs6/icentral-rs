// ---------------- [ File: icentral-operation-update/src/update.rs ]
crate::ix!();

fn check_update_input<GH>(
    scores: &BetweennessScores,
    graph: &Graph<GH>,
    edge: Edge,
    op: Operation,
) -> Result<(), BetweennessCentralityError> {
    if scores.len() != graph.num_nodes() {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: format!("expected {} scores, found {}", graph.num_nodes(), scores.len()),
        });
    }
    for node in [edge.src, edge.dst] {
        if !HasMapForNode::has_map_for_node(graph, node) {
            return Err(BetweennessCentralityError::no_key(node.val()));
        }
    }
    if edge.src == edge.dst {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: format!("self-loop {edge:?} is outside simple graph update mode"),
        });
    }
    match (op, graph.edges().connects(edge.src, edge.dst)) {
        (Operation::Insertion, true) =>
            Err(BetweennessCentralityError::DuplicateEdgeInsertion { edge }),
        (Operation::Deletion, false) => Err(BetweennessCentralityError::DataMismatch {
            msg: format!("cannot delete absent edge {edge:?}"),
        }),
        _ => Ok(()),
    }?;
    // An edit inside one block will never project scores for its tail.
    // Equal lengths and membership of every graph ID establish key equality.
    for node in graph.nodeid_range() {
        if !scores.contains_node(node) {
            return Err(BetweennessCentralityError::no_key(node.val()));
        }
    }
    Ok(())
}

fn project_scores(
    scores: &mut BetweennessScores,
    component: &Component,
    delta: &BetweennessScores,
) -> Result<(), BetweennessCentralityError> {
    let local_ids = delta.nodeid_range();
    for &local in &local_ids {
        let original = component.label_map_inout(local);
        if !scores.contains_node(original) {
            return Err(BetweennessCentralityError::no_key(original.val()));
        }
    }
    for local in local_ids {
        scores.increase_score_for_node(component.label_map_inout(local), delta.score_for_node(local));
    }
    Ok(())
}

pub fn update_bc_for_graph<GH>(
    scores: &mut BetweennessScores,
    graph: &Graph<GH>,
    _comp_type: CompType,
    edge: Edge,
    num_threads: usize,
    op: Operation,
) -> Result<(), BetweennessCentralityError> {
    check_update_input(scores, graph, edge, op)?;
    score_graph_edit(scores, graph, edge, num_threads, op)
}

fn score_graph_edit<GH>(
    scores: &mut BetweennessScores,
    graph: &Graph<GH>,
    edge: Edge,
    num_threads: usize,
    op: Operation,
) -> Result<(), BetweennessCentralityError> {
    let component = Component::new_from_graph_ref(graph, "graph score update");
    let mut local_delta = BetweennessScores::new(component.num_nodes(), "graph score delta");
    let edge = Edge::new(
        component.label_map_outin(edge.src),
        component.label_map_outin(edge.dst),
    );
    let component = arcmut![component];
    icentral(num_threads, &mut local_delta, component.clone(), edge, Some(op))?;
    let component = component.lock()?;
    project_scores(scores, &component, &local_delta)
}

pub fn execute_biconnected_component_update_operation<GH>(
    graph: &mut Graph<GH>,
    component: &mut Component,
    edge: &mut Edge,
    op: &Operation,
) -> Result<(), BetweennessCentralityError>
where
    GH: BccGraphHashInterface + GetNeighborsForNode + GetNodeIdRange + RemoveEdge,
{
    match op {
        Operation::Insertion => graph.find_edge_bcc_with_component(component, edge)?,
        Operation::Deletion => graph.prepare_edge_bcc(component, edge, true)?,
    }

    edge.src = component.label_map_outin(edge.src);
    edge.dst = component.label_map_outin(edge.dst);
    Ok(())
}

pub fn update_bc_for_biconnected_component<GH>(
    scores: &mut BetweennessScores,
    graph: &mut Graph<GH>,
    _comp_type: CompType,
    edge: Edge,
    num_threads: usize,
    op: Operation,
) -> Result<(), BetweennessCentralityError>
where
    GH: BccGraphHashInterface + GetNeighborsForNode + GetNodeIdRange + RemoveEdge,
{
    check_update_input(scores, graph, edge, op)?;
    let mut component = Component::new_biconnected("biconnected score update");
    let mut local_edge = edge;
    execute_biconnected_component_update_operation(graph, &mut component, &mut local_edge, &op)?;

    // A bridge edit changes paths beyond the two-vertex block on both sides.
    if component.num_nodes() == 2 {
        if num_threads == 0 {
            return Err(BCError::DataMismatch {
                msg: "iCentral requires at least one worker".into(),
            });
        }
        return crate::bridge::score_bridge(scores, graph, edge, op);
    }

    let mut local_delta = BetweennessScores::new(component.num_nodes(), "biconnected score delta");
    let component = arcmut![component];
    icentral(num_threads, &mut local_delta, component.clone(), local_edge, Some(op))?;
    let component = component.lock()?;
    project_scores(scores, &component, &local_delta)
}

/// Add the score changes for an edit without applying the edit to the graph.
pub fn update_bc<GH>(
    scores: &mut BetweennessScores,
    graph: &mut Graph<GH>,
    comp_type: CompType,
    edge: Edge,
    num_threads: Option<usize>,
    op: Option<Operation>,
) -> Result<(), BetweennessCentralityError>
where
    GH: BccGraphHashInterface + GetNeighborsForNode + GetNodeIdRange + RemoveEdge,
{
    let num_threads = num_threads.unwrap_or(1);
    let op = op.unwrap_or(Operation::Insertion);
    match comp_type {
        CompType::BiconnectedComponent =>
            update_bc_for_biconnected_component(scores, graph, comp_type, edge, num_threads, op),
        // Minimum-union-cycle mode can use the same exact graph update when
        // no minimum-union-cycle index accompanies the request.
        CompType::Graph | CompType::MinimumUnionCycle =>
            update_bc_for_graph(scores, graph, comp_type, edge, num_threads, op),
    }
}
