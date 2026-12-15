// ---------------- [ File: icentral-alg/src/icentral_alg.rs ]
crate::ix!();

pub fn create_scores_for_threads(num_threads: usize) -> Vec<Arc<Mutex<BetweennessScores>>> {
    (0..num_threads)
        .map(|index| {
            let name = format!("scores_on_thread_{index}");
            arcmut![BetweennessScores::empty_mapped(&name)]
        })
        .collect()
}

pub fn icentral_serial_iter(
    node: NodeId,
    workspace: &mut ICentralWorkspace,
    src_distances: &DistanceMap,
    dst_distances: &DistanceMap,
    delta_bc_of_vertices: &mut BetweennessScores,
    component: &Component,
    edge: Edge,
    op: Operation,
) -> Result<(), BetweennessCentralityError> {
    validate_node(component, node)?;
    validate_edit(component, edge, op)?;
    let src_distance = src_distances
        .try_distance(node)
        .ok_or_else(|| BetweennessCentralityError::no_key(node.val()))?;
    let dst_distance = dst_distances
        .try_distance(node)
        .ok_or_else(|| BetweennessCentralityError::no_key(node.val()))?;
    if src_distance != dst_distance {
        icentral_iter(
            delta_bc_of_vertices,
            component,
            node,
            edge,
            workspace,
            None,
            None,
            Some(op),
        )?;
    }
    Ok(())
}

pub fn icentral_serial(
    delta_bc_of_vertices: &mut BetweennessScores,
    component: &Component,
    edge: Edge,
    op: Operation,
) -> Result<(), BetweennessCentralityError> {
    let sources = affected_sources(
        component,
        edge,
        op,
        NodeIdRange::new(0, component.num_nodes()),
    )?;
    let result = score_sources(component, edge, op, &sources)?;
    write_delta(delta_bc_of_vertices, &result);
    Ok(())
}

/// Computes score increments for one edge update in component-local ID space.
///
/// Each worker keeps its own workspace and score vector. The graph is shared
/// read-only and worker totals are added in source-range order.
pub fn icentral(
    num_threads: usize,
    delta_bc_of_vertices: &mut BetweennessScores,
    component: Arc<Mutex<Component>>,
    edge: Edge,
    op: Option<Operation>,
) -> Result<(), BetweennessCentralityError> {
    if num_threads == 0 {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: "iCentral requires at least one worker".into(),
        });
    }

    let component = component.lock()?;
    let op = op.unwrap_or_default();
    let sources = affected_sources(
        &component,
        edge,
        op,
        NodeIdRange::new(0, component.num_nodes()),
    )?;
    let workers = num_threads.min(sources.len());
    let result = if workers <= 1 {
        score_sources(&component, edge, op, &sources)?
    } else {
        parallel_delta(&component, edge, op, &sources, workers)?
    };
    write_delta(delta_bc_of_vertices, &result);
    Ok(())
}

pub(crate) fn validate_node(
    component: &Component,
    node: NodeId,
) -> Result<(), BetweennessCentralityError> {
    if node.val() >= component.num_nodes() {
        return Err(BetweennessCentralityError::no_key(node.val()));
    }
    Ok(())
}

fn validate_edit(
    component: &Component,
    edge: Edge,
    op: Operation,
) -> Result<(), BetweennessCentralityError> {
    validate_node(component, edge.src)?;
    validate_node(component, edge.dst)?;
    if edge.src == edge.dst {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: "iCentral edge updates require distinct endpoints".into(),
        });
    }
    match (
        op,
        component.subgraph().edges().connects(edge.src, edge.dst),
    ) {
        (Operation::Insertion, true) => {
            Err(BetweennessCentralityError::DuplicateEdgeInsertion { edge })
        }
        (Operation::Deletion, false) => Err(BetweennessCentralityError::DataMismatch {
            msg: format!("cannot delete absent edge {edge:?}"),
        }),
        _ => Ok(()),
    }
}

pub(crate) fn affected_sources(
    component: &Component,
    edge: Edge,
    op: Operation,
    candidates: impl IntoIterator<Item = NodeId>,
) -> Result<Vec<NodeId>, BetweennessCentralityError> {
    validate_edit(component, edge, op)?;
    let (src_distances, dst_distances) = component.create_distance_maps(&edge)?;
    let mut sources = Vec::new();
    for node in candidates {
        validate_node(component, node)?;
        if src_distances.distance(node) != dst_distances.distance(node) {
            sources.push(node);
        }
    }
    Ok(sources)
}

pub(crate) fn score_sources(
    component: &Component,
    edge: Edge,
    op: Operation,
    sources: &[NodeId],
) -> Result<BetweennessScores, BetweennessCentralityError> {
    let len = component.num_nodes();
    let mut scores = BetweennessScores::new(len, "iCentral score delta");
    if sources.is_empty() {
        return Ok(scores);
    }

    let mut workspace = ICentralWorkspace::new_init_all(len, "iCentral workspace");
    for &source in sources {
        icentral_iter(
            &mut scores,
            component,
            source,
            edge,
            &mut workspace,
            None,
            None,
            Some(op),
        )?;
    }
    Ok(scores)
}

pub(crate) fn write_delta(output: &mut BetweennessScores, result: &BetweennessScores) {
    output.reinit(result.len());
    for node in NodeIdRange::new(0, result.len()) {
        output.set_score_for_node(node, result.score_for_node(node));
    }
}

fn parallel_delta(
    component: &Component,
    edge: Edge,
    op: Operation,
    sources: &[NodeId],
    workers: usize,
) -> Result<BetweennessScores, BetweennessCentralityError> {
    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(workers);
        let mut first_error = None;
        let mut start = 0;
        for worker in 0..workers {
            let width = sources.len() / workers + usize::from(worker < sources.len() % workers);
            let end = start + width;
            let range = &sources[start..end];
            match std::thread::Builder::new()
                .spawn_scoped(scope, move || score_sources(component, edge, op, range))
            {
                Ok(handle) => handles.push(handle),
                Err(error) => {
                    first_error = Some(error.into());
                    break;
                }
            }
            start = end;
        }

        let mut total = BetweennessScores::new(component.num_nodes(), "iCentral score delta");
        for handle in handles {
            let result = handle.join().unwrap_or_else(|_| {
                Err(BetweennessCentralityError::DataMismatch {
                    msg: "iCentral worker panicked".into(),
                })
            });
            match result {
                Ok(scores) => {
                    for node in NodeIdRange::new(0, total.len()) {
                        total.increase_score_for_node(node, scores.score_for_node(node));
                    }
                }
                Err(error) => {
                    first_error.get_or_insert(error);
                }
            }
        }
        match first_error {
            Some(error) => Err(error),
            None => Ok(total),
        }
    })
}
