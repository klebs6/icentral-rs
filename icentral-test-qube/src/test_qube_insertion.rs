// ---------------- [ File: icentral-test-qube/src/test_qube_insertion.rs ]
crate::ix!();

pub fn insertion_test_qube_step<GH>(
    brandes_time: &Duration,
    edge_stat_vec: &mut Vec<EdgeStat>,
    tm: &mut Timer,
    rand_edge: Edge,
    graph: &mut Graph<GH>,
    num_edges_to_insert: u32,
) -> Result<(), BetweennessCentralityError>
where
    Graph<GH>: FindMucs + NodeIdToMucId + GetMuc<GH>,
    GH: GetConnectedComponentSizes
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
    let mut edge_stat: EdgeStat = EdgeStat::default();

    if rand_edge.src == rand_edge.dst || HasEdge::has_edge(graph, &rand_edge) {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: format!("expected a missing edge for the QUBE benchmark, got {rand_edge}"),
        });
    }
    debug!(
        "Adding edge {} ({} of {})",
        rand_edge,
        edge_stat_vec.len() + 1,
        num_edges_to_insert
    );

    tm.start();

    graph.try_insert_edge_update_muc(&rand_edge)?;
    tm.stop();

    edge_stat.edge_ins_time = tm.interval();

    debug!(
        "Time to update MinimumUnionCycles: {:?}",
        edge_stat.edge_ins_time
    );

    let muc_id: MinimumUnionCycleId = graph.nodeid_to_mucid(rand_edge.src);

    edge_stat.muc_num_edges = graph.muc(muc_id).num_edges();

    edge_stat.muc_num_nodes = graph.muc(muc_id).num_nodes();

    let mut scores = BetweennessScores::empty_mapped("insertion_test_qube_step::scores");

    tm.start();

    graph.muc_mut(muc_id).compute_bc(&mut scores, None)?;

    tm.stop();

    edge_stat.muc_bc_update_time = tm.interval();

    debug!("Time to update BC: {:?}", edge_stat.muc_bc_update_time);

    if !edge_stat.muc_bc_update_time.is_zero() {
        debug!(
            "BC speedup: {:?}",
            brandes_time.div_duration_f64(edge_stat.muc_bc_update_time)
        );
    }
    debug!("MinimumUnionCycle # nodes: {}", edge_stat.muc_num_nodes);
    debug!("MinimumUnionCycle # edges: {}", edge_stat.muc_num_edges);

    edge_stat_vec.push(edge_stat);

    Ok(())
}

/**
| 1. prepare structures to store the results for
| each edge
|
| 2. generate random edges
|
| 3. run Brandes and find time
|
| 4. run update after each edge insertion and
| record results
|
| 5. print the results progressively
*/
pub fn insertion_test_qube<GH>(
    graph: &mut Graph<GH>,
    num_edges_to_insert: Option<u32>,
) -> Result<(), BetweennessCentralityError>
where
    Graph<GH>: GetNeighborsForNode + NumNodes + CreateScoresVector + FindMucs,
    GH: BccGraphHashInterface
        + GetNeighborsForNode
        + GetConnectedComponentSizes
        + GetNodeIdRange
        + HasMapForNode
        + InsertNode
        + MappedNodes
        + CreateNamedEmpty
        + ExtendWith<GH, Error = BetweennessCentralityError>,
{
    let num_edges_to_insert: u32 = num_edges_to_insert.unwrap_or(1);
    if num_edges_to_insert == 0 {
        return Ok(());
    }
    let rand_edge_vec = gen_rand_edges_for_nodes(
        &mut WyRand::default(),
        num_edges_to_insert as usize,
        graph,
        &graph.mapped_nodes(),
    )?;

    graph.print_header();

    let mut tm: Timer = Timer::default();

    tm.start();

    let scores = brandes_betweenness_centrality(graph)?;

    tm.stop();

    let brandes_time = tm.interval();
    debug!("Brandes computed {} scores in {:?}", scores.len(), brandes_time);
    drop(scores);

    tm.start();

    graph.find_mucs_fast()?;

    tm.stop();

    let muc_find_time = tm.interval();

    debug!("# MinimumUnionCycles: {}", graph.get_num_mucs());

    debug!("Time to find MinimumUnionCycles: {:?}", muc_find_time);

    let mut edge_stat_vec = Vec::with_capacity(rand_edge_vec.len());
    for rand_edge in rand_edge_vec {
        insertion_test_qube_step(
            &brandes_time,
            &mut edge_stat_vec,
            &mut tm,
            rand_edge,
            graph,
            num_edges_to_insert,
        )?;
    }

    let total_muc_update_time: Duration = edge_stat_vec
        .iter()
        .map(|stat| stat.muc_bc_update_time)
        .sum();
    if !total_muc_update_time.is_zero() {
        let avg_speedup = brandes_time.div_duration_f64(total_muc_update_time)
            * edge_stat_vec.len() as f64;
        debug!("[[Average BC speedup: {}]]", avg_speedup);
    }

    Ok(())
}

#[test]
fn zero_insertions_preserve_the_path_and_one_closes_it() -> Result<(), BetweennessCentralityError> {
    let mut graph = Graph::<GraphHash>::empty("three-vertex path");
    graph.insert_edge(&Edge::new_with_ids(0, 1))?;
    graph.insert_edge(&Edge::new_with_ids(1, 2))?;
    insertion_test_qube(&mut graph, Some(0))?;
    assert_eq!(graph.num_edges(), 2);
    insertion_test_qube(&mut graph, Some(1))?;
    assert!(HasEdge::has_edge(&graph, &Edge::new_with_ids(0, 2)));
    assert_eq!(graph.num_edges(), 3);
    Ok(())
}

#[test]
fn unknown_endpoint_preserves_the_insertion_error_and_sample_count() {
    let mut graph = Graph::<GraphHash>::empty("two vertices");
    graph.insert_edge(&Edge::new_with_ids(0, 1)).unwrap();
    let mut samples = Vec::new();
    let result = insertion_test_qube_step(
        &Duration::ZERO, &mut samples, &mut Timer::default(),
        Edge::new_with_ids(0, 17), &mut graph, 1,
    );
    assert!(matches!(result, Err(BetweennessCentralityError::NoKey { key: 17 })));
    assert!(samples.is_empty());
    assert_eq!(graph.num_edges(), 1);
}
