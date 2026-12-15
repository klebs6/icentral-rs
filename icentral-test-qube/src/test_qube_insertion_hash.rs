// ---------------- [ File: icentral-test-qube/src/test_qube_insertion_hash.rs ]
crate::ix!();

pub fn insertion_test_qube_hash_step<GH>(
    brandes_time: &Duration,
    tot_speedup: &mut f64,
    tot_ideal_speedup: &mut f64,
    speedup_vec: &mut Vec<f64>,
    rand_edge: Edge,
    graph: &mut Graph<GH>,
    _num_edges_to_insert: usize,
    use_incremental_algo: bool,
    max_iter: Option<usize>,
    edge_stat_vec: &mut Vec<EdgeStat>,
) -> Result<(), BetweennessCentralityError>
where
    GH: GraphHashMucInterface + GetConnectedComponentSizes + GetNeighborsForNode + GetNodeIdRange,
    Graph<GH>: FindMucs,
{
    if max_iter == Some(0) {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: "the QUBE source iteration budget must be positive".into(),
        });
    }
    if graph.has_edge(&rand_edge) || rand_edge.src == rand_edge.dst {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: format!("expected a missing edge between distinct vertices: {rand_edge}"),
        });
    }
    let started = std::time::Instant::now();
    graph.try_insert_edge_update_muc(&rand_edge)?;
    let edge_ins_time = started.elapsed();
    let muc_id = graph.nodeid_to_mucid(rand_edge.src);
    let muc = graph.muc_mut(muc_id);
    let muc_num_nodes = muc.num_nodes();
    let muc_num_edges = muc.num_edges();
    let mut scores = BetweennessScores::empty_mapped("QUBE benchmark scores");

    let started = std::time::Instant::now();
    if use_incremental_algo {
        muc.compute_bc_inc(&mut scores, rand_edge.src, rand_edge.dst, max_iter)?;
    } else {
        muc.compute_bc(&mut scores, max_iter)?;
    }
    let elapsed = started.elapsed();
    let estimated = match max_iter {
        Some(limit) if limit < muc_num_nodes => {
            elapsed.mul_f64(muc_num_nodes as f64 / limit as f64)
        }
        _ => elapsed,
    };
    let muc_bc_update_time = estimated + edge_ins_time;
    if !muc_bc_update_time.is_zero() {
        let speedup = brandes_time.div_duration_f64(muc_bc_update_time);
        *tot_speedup += speedup;
        speedup_vec.push(speedup);
    }

    let vertices = graph.num_nodes() as f64;
    let graph_size = (graph.num_nodes() + graph.num_edges()) as f64;
    let muc_size = (muc_num_nodes + muc_num_edges) as f64;
    let ideal_speedup = (graph_size / muc_size) * (vertices / muc_num_nodes as f64);
    *tot_ideal_speedup += ideal_speedup;
    edge_stat_vec.push(EdgeStat {
        edge_ins_time,
        muc_bc_update_time,
        muc_num_nodes,
        muc_num_edges,
    });
    debug!(?rand_edge, ?muc_bc_update_time, ideal_speedup);
    Ok(())
}

/// Compare full or incremental QUBE updates with a Brandes baseline.
pub fn insertion_test_qube_hash<GH>(
    graph: &mut Graph<GH>,
    num_edges_to_insert: Option<usize>,
    rand_edge_vec: Option<Vec<Edge>>,
    use_incremental_algo: Option<bool>,
    max_iter: Option<usize>,
) -> Result<(), BetweennessCentralityError>
where
    GH: GraphHashMucInterface + GetConnectedComponentSizes + GetNeighborsForNode + GetNodeIdRange,
    Graph<GH>: FindMucs,
{
    let supplied = rand_edge_vec.unwrap_or_default();
    let edges = if supplied.is_empty() {
        gen_rand_edges_for_nodes(
            &mut WyRand::default(),
            num_edges_to_insert.unwrap_or(2),
            graph,
            &graph.mapped_nodes(),
        )?
    } else {
        supplied
    };
    if edges.is_empty() {
        return Ok(());
    }
    if max_iter == Some(0) {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: "the QUBE source iteration budget must be positive".into(),
        });
    }

    graph.print_header();
    let started = std::time::Instant::now();
    brandes_bc_hash_out(graph, max_iter)?;
    let elapsed = started.elapsed();
    let brandes_time = match max_iter {
        Some(limit) if limit < graph.num_nodes() => {
            elapsed.mul_f64(graph.num_nodes() as f64 / limit as f64)
        }
        _ => elapsed,
    };

    let started = std::time::Instant::now();
    graph.find_mucs_fast()?;
    debug!(muc_count = graph.get_num_mucs(), build_time = ?started.elapsed());

    let mut edge_stats = Vec::with_capacity(edges.len());
    let mut speedups = Vec::with_capacity(edges.len());
    let mut total_speedup = 0.0;
    let mut total_ideal_speedup = 0.0;
    for &edge in &edges {
        insertion_test_qube_hash_step(
            &brandes_time,
            &mut total_speedup,
            &mut total_ideal_speedup,
            &mut speedups,
            edge,
            graph,
            edges.len(),
            use_incremental_algo.unwrap_or(false),
            max_iter,
            &mut edge_stats,
        )?;
    }

    if !speedups.is_empty() {
        let count = speedups.len() as f64;
        let stats = SpeedupStats::from(&mut speedups);
        let margin = 1.96 * stats.stddev / count.sqrt();
        debug!(
            average = total_speedup / count,
            ideal_average = total_ideal_speedup / edges.len() as f64,
            lower = stats.mean - margin,
            upper = stats.mean + margin,
            "QUBE estimated speedups"
        );
    }
    Ok(())
}
