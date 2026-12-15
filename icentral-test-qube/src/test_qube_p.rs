// ---------------- [ File: icentral-test-qube/src/test_qube_p.rs ]
crate::ix!();

pub fn exp_qube_p_step<GH>(
    tot_speedup: &mut f64,
    tot_time: &mut Duration,
    speedup_vec: &mut Vec<f64>,
    rand_edge: Edge,
    graph: &mut Graph<GH>,
    num_iter: Option<usize>,
    _rand_edge_vec: &Vec<Edge>,
    brandes_time: Duration,
    edge_stat_vec: &mut Vec<EdgeStat>,
) -> Result<(), BetweennessCentralityError>
where
    GH: GraphHashMucInterface + GetConnectedComponentSizes + GetNeighborsForNode + GetNodeIdRange,
    Graph<GH>: FindMucs,
{
    if num_iter == Some(0) {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: "the source iteration budget must be positive".into(),
        });
    }
    let mut tm = Timer::default();
    let mut edge_stat = EdgeStat::default();

    if HasEdge::has_edge(graph, &rand_edge) {
        return Err(BetweennessCentralityError::DuplicateEdgeInsertion { edge: rand_edge });
    }
    tm.start();

    graph.try_insert_edge_update_muc(&rand_edge)?;
    tm.stop();

    edge_stat.edge_ins_time = tm.interval();

    let muc_id: MinimumUnionCycleId = graph.nodeid_to_mucid(rand_edge.src);

    edge_stat.muc_num_edges = graph.muc(muc_id).num_edges();
    edge_stat.muc_num_nodes = graph.muc(muc_id).num_nodes();

    let mut scores = BetweennessScores::empty_mapped("exp_qube_p_step::scores");

    tm.start();

    graph.muc_mut(muc_id).compute_bc(&mut scores, num_iter)?;

    tm.stop();

    edge_stat.muc_bc_update_time = match num_iter {
        Some(limit) if edge_stat.muc_num_nodes > limit => tm
            .interval()
            .mul_f64(edge_stat.muc_num_nodes as f64 / limit as f64),
        Some(_) => tm.interval(),
        None => tm.interval(),
    };

    edge_stat.muc_bc_update_time += edge_stat.edge_ins_time;

    let speedup = if edge_stat.muc_bc_update_time.is_zero() {
        0.0
    } else {
        brandes_time.div_duration_f64(edge_stat.muc_bc_update_time)
    };

    *tot_speedup += speedup;

    speedup_vec.push(speedup);

    *tot_time += edge_stat.muc_bc_update_time;

    debug!(
        "e({:6},{:6})  tm[{:.2?}]  sup[{:.2}]",
        rand_edge.src, rand_edge.dst, edge_stat.muc_bc_update_time, speedup
    );

    edge_stat_vec.push(edge_stat);

    Ok(())
}

pub fn exp_qube_p<GH>(
    graph: &mut Graph<GH>,
    num_iter: Option<usize>,
    rand_edge_vec: &Vec<Edge>,
    brandes_time: Duration,
) -> Result<(), BetweennessCentralityError>
where
    GH: GraphHashMucInterface + GetNeighborsForNode + GetNodeIdRange + GetConnectedComponentSizes,

    Graph<GH>: GetLimitedNodeIdRange + MappedNodes + FindMucs,
{
    if rand_edge_vec.is_empty() {
        return Ok(());
    }
    graph.print_header();

    debug!("Brandes_tm[{:.2?}]", brandes_time);

    let started = std::time::Instant::now();
    graph.find_mucs_fast()?;
    let muc_find_time = started.elapsed();

    debug!("{}", graph.get_num_mucs());

    debug!("Time to find MinimumUnionCycles: {:?}", muc_find_time);

    let mut edge_stat_vec: Vec<EdgeStat> = vec![];

    let mut tot_speedup: f64 = 0.0;

    let mut tot_time: Duration = Duration::from_secs(0);

    let mut speedup_vec: Vec<f64> = vec![];

    for i in 0..rand_edge_vec.len() {
        let rand_edge: Edge = rand_edge_vec[i];

        exp_qube_p_step(
            &mut tot_speedup,
            &mut tot_time,
            &mut speedup_vec,
            rand_edge,
            graph,
            num_iter,
            rand_edge_vec,
            brandes_time,
            &mut edge_stat_vec,
        )?;
    }

    let avg_speedup: f64 = tot_speedup / rand_edge_vec.len() as f64;

    // debug!("[[Avg. speedup (qube): {}]]", avg_speedup);
    let avg_time = tot_time / rand_edge_vec.len() as u32;

    debug!("Avg.tm[{:.2?}]  Avg.sup[{:.2}]", avg_time, avg_speedup);

    Ok(())
}

#[test]
fn whole_muc_preserves_sparse_ids_and_fractional_cycle_scores(
) -> Result<(), BetweennessCentralityError> {
    let mut subgraph = GraphHash::empty("sparse four-cycle");
    let ids = [10, 20, 30, 40];
    for (u, v) in [(10, 20), (20, 30), (30, 40), (40, 10)] {
        subgraph.insert_edge(&Edge::new_with_ids(u, v))?;
    }
    let mut muc = MinimumUnionCycle::default();
    muc.set_muc_subgraph(subgraph);
    let mut scores = BetweennessScores::empty_mapped("MUC scores");

    muc.compute_bc(&mut scores, None)?;

    assert_eq!(
        ids.map(|u| scores.score_for_node(NodeId::from(u))),
        [0.5; 4]
    );
    Ok(())
}

#[test]
fn full_benchmark_commits_the_only_insertion_in_a_three_vertex_path(
) -> Result<(), BetweennessCentralityError> {
    let mut graph = Graph::<GraphHash>::empty("three-vertex path");
    graph.insert_edge(&Edge::new_with_ids(0, 1))?;
    graph.insert_edge(&Edge::new_with_ids(1, 2))?;
    let edge = Edge::new_with_ids(0, 2);

    crate::insertion_test_qube_hash(&mut graph, Some(1), None, Some(false), Some(1))?;

    assert!(HasEdge::has_edge(&graph, &edge));
    assert_eq!(graph.num_edges(), 3);
    assert_eq!(graph.muc(graph.nodeid_to_mucid(edge.src)).num_nodes(), 3);
    Ok(())
}
