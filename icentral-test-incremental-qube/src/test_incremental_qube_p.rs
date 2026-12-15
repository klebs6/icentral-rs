// ---------------- [ File: icentral-test-incremental-qube/src/test_incremental_qube_p.rs ]
crate::ix!();

pub fn exp_inc_qube_p_step<GH>(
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
    Graph<GH>: FindMucs + NodeIdToMucId + GetMuc<GH>,
    MinimumUnionCycle<GH>: NumEdges + NumNodes,
    GH: GetConnectedComponentSizes
        + ExtendWith<GH>
        + GetEdges
        + GetNeighborsForNode
        + GetNodeIdRange
        + HasMapForNode
        + InsertEdge
        + InsertNode
        + MappedNodes
        + NumEdges
        + NumNodes,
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

    let mut scores = BetweennessScores::empty_mapped("exp_inc_qube_p_step::scores");

    tm.start();

    graph
        .muc_mut(muc_id)
        .compute_bc_inc(&mut scores, rand_edge.src, rand_edge.dst, num_iter)?;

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

pub fn exp_inc_qube_p<GH>(
    graph: &mut Graph<GH>,
    num_iter: Option<usize>,
    rand_edge_vec: &Vec<Edge>,
    brandes_time: Duration,
) -> Result<(), BetweennessCentralityError>
where
    Graph<GH>: PrintHeader
        + FindMucs
        + GetNumMucs
        + MappedNodes
        + GetLimitedNodeIdRange,
    GH: GetConnectedComponentSizes
        + CreateNamedEmpty
        + ExtendWith<GH, Error = BetweennessCentralityError>
        + GetEdges
        + GetNeighborsForNode
        + GetNodeIdRange
        + HasMapForNode
        + InsertEdge
        + InsertNode
        + MappedNodes
        + NumEdges
        + NumNodes,
{
    if rand_edge_vec.is_empty() {
        return Ok(());
    }
    graph.print_header();

    debug!("Brandes_tm[{:.2?}]", brandes_time);

    let mut tm: Timer = Timer::default();

    debug!("# MinimumUnionCycles:   ");

    tm.start();

    graph.find_mucs_fast()?;

    tm.stop();

    let muc_find_time = tm.interval();

    debug!("{}", graph.get_num_mucs());

    debug!("Time to find MinimumUnionCycles:  {:?}", muc_find_time);

    let mut edge_stat_vec: Vec<EdgeStat> = vec![];

    let mut tot_speedup: f64 = 0.0;
    let mut tot_time = Duration::default();

    let mut speedup_vec: Vec<f64> = vec![];

    for i in 0..rand_edge_vec.len() {
        let rand_edge: Edge = rand_edge_vec[i];

        exp_inc_qube_p_step(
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

    // debug!("[[Avg. speedup (inc_qube): {}]]", avg_speedup);
    let avg_time: Duration = tot_time / rand_edge_vec.len() as u32;

    debug!("Avg.tm[{:.2?}]  Avg.sup[{:.2}]", avg_time, avg_speedup);

    Ok(())
}

#[test]
fn chord_update_matches_exact_recomputation_and_rejects_a_missing_edge(
) -> Result<(), BetweennessCentralityError> {
    use icentral_graph_hash::GraphHash;

    let ids = [10, 20, 30, 40];
    let mut subgraph = GraphHash::empty("sparse four-cycle");
    for (u, v) in [(10, 20), (20, 30), (30, 40), (40, 10)] {
        subgraph.insert_edge(&Edge::new_with_ids(u, v))?;
    }
    let mut muc = MinimumUnionCycle::default();
    muc.set_muc_subgraph(subgraph);
    let mut scores = BetweennessScores::empty_mapped("before insertion");
    muc.compute_bc(&mut scores, None)?;
    assert_eq!(
        ids.map(|u| scores.score_for_node(NodeId::from(u))),
        [0.5; 4]
    );
    let chord = Edge::new_with_ids(10, 30);
    assert!(muc
        .compute_bc_inc(&mut scores, chord.src, chord.dst, None)
        .is_err());
    assert_eq!(
        ids.map(|u| scores.score_for_node(NodeId::from(u))),
        [0.5; 4]
    );

    muc.insert_edge(&chord)?;
    muc.compute_bc_inc(&mut scores, chord.src, chord.dst, None)?;
    let expected = [0.5, 0.0, 0.5, 0.0];
    assert_eq!(
        ids.map(|u| scores.score_for_node(NodeId::from(u))),
        expected
    );

    let mut exact = BetweennessScores::empty_mapped("complete recomputation");
    muc.compute_bc(&mut exact, None)?;
    assert_eq!(ids.map(|u| exact.score_for_node(NodeId::from(u))), expected);
    Ok(())
}

#[test]
fn incremental_benchmark_merges_three_single_vertex_mucs() -> Result<(), BetweennessCentralityError>
{
    use icentral_graph_hash::GraphHash;

    let mut graph = Graph::<GraphHash>::empty("three-vertex path");
    graph.insert_edge(&Edge::new_with_ids(0, 1))?;
    graph.insert_edge(&Edge::new_with_ids(1, 2))?;
    let edge = Edge::new_with_ids(0, 2);

    exp_inc_qube_p(&mut graph, None, &vec![edge], Duration::from_millis(1))?;

    assert!(HasEdge::has_edge(&graph, &edge));
    assert_eq!(graph.num_edges(), 3);
    assert_eq!(graph.muc(graph.nodeid_to_mucid(edge.src)).num_nodes(), 3);
    Ok(())
}
