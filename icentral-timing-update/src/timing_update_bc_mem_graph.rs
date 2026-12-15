// ---------------- [ File: icentral-timing-update/src/timing_update_bc_mem_graph.rs ]
crate::ix!();

/// Compare independent cached insertion trials against a common graph baseline.
pub fn timing_update_bc_mem_graph<GH>(
    graph: &mut Graph<GH>,
    edges: &mut Vec<Edge>,
    num_sources: i32,
    algo_flag: i32,
    do_brandes: Option<bool>,
    brandes_time: Option<f64>,
) -> Result<(), BetweennessCentralityError>
where
    Graph<GH>: MappedNodes + GetNodeIdRange + CreateScoresVector + GetLimitedNodeIdRange,
{
    if num_sources != -1 && usize::try_from(num_sources).ok() != Some(graph.num_nodes()) {
        return Err(BCError::DataMismatch {
            msg: "cached update timing requires all sources".to_owned(),
        });
    }
    if algo_flag != 1 {
        return Err(BCError::DataMismatch {
            msg: format!("unknown cached update algorithm {algo_flag}"),
        });
    }
    if brandes_time.is_some_and(|seconds| !seconds.is_finite() || seconds < 0.0) {
        return Err(BCError::DataMismatch {
            msg: "Brandes reference time must be finite and nonnegative".to_owned(),
        });
    }
    if edges.is_empty() {
        return Ok(());
    }

    let mut timer = Timer::default();
    let (baseline, reference_seconds) = if do_brandes.unwrap_or(true) {
        timer.start();
        let baseline = brandes_bc(graph, None)?;
        (baseline, Some(timer.interval().as_secs_f64()))
    } else {
        (graph.create_scores_vector(), brandes_time)
    };

    let component = Component::new_from_graph_ref(&*graph, "timed cached insertion");
    let mut initial = WorkspaceMap::new(graph.num_nodes(), "timed cached paths");
    initial.try_bbfs(None, &component)?;

    let mut elapsed = Vec::with_capacity(edges.len());
    let mut speedups = Vec::with_capacity(edges.len());
    let mut scratch = BcMemWorkspace::empty("timed cached insertion");
    for &edge in edges.iter() {
        let mut workspaces = initial.clone();
        let mut scores = baseline.clone();
        timer.start();
        update_bc_mem(&mut scratch, &mut scores, graph, edge, &mut workspaces)?;
        let interval = timer.interval();
        elapsed.push(interval);
        debug!("Edge {edge:?} update time: {interval:?}");
        if let Some(seconds) = reference_seconds.filter(|_| !interval.is_zero()) {
            speedups.push(seconds / interval.as_secs_f64());
        }
    }

    debug!(
        "Mean cached update time: {:?}",
        SimpleStats::from(&mut elapsed).mean
    );
    if !speedups.is_empty() {
        debug!(
            "Mean reference speedup: {:?}",
            SpeedupStats::from(&mut speedups).mean
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use icentral_graph_hash::GraphHash;

    #[test]
    fn cached_trials_share_the_baseline_and_propagate_invalid_edits() {
        let mut graph = Graph::<GraphHash>::empty("timing path");
        graph.init_size(4);
        for (u, v) in [(0, 1), (1, 2), (2, 3)] {
            graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
        }
        let mut trials = vec![Edge::new_with_ids(0, 2), Edge::new_with_ids(0, 3)];
        timing_update_bc_mem_graph(&mut graph, &mut trials, -1, 1, Some(false), None).unwrap();
        assert_eq!(graph.num_edges(), 3);
        trials.push(Edge::new_with_ids(0, 1));
        assert!(timing_update_bc_mem_graph(&mut graph, &mut trials, 4, 1, None, None).is_err());
    }
}
