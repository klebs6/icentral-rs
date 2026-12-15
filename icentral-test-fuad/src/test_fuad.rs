// ---------------- [ File: icentral-test-fuad/src/test_fuad.rs ]
crate::ix!();

pub fn exp_fuad_p<GH>(
    graph: &mut Graph<GH>,
    num_iter: Option<usize>,
    rand_edge_vec: &Vec<Edge>,
    brandes_time: Duration,
) -> Result<(), BetweennessCentralityError>
where
    Graph<GH>: InsertEdgeUpdateBc + ApproxBrandesIterationRuntimeOnBccSubgraph,
    GH: BccGraphHashInterface,
{
    if rand_edge_vec.is_empty() {
        return Ok(());
    }
    if num_iter == Some(0) {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: "the FUAD source iteration budget must be positive".into(),
        });
    }
    graph.print_header();

    let mut total_speedup = 0.0;
    let mut measured = 0;
    for edge in rand_edge_vec {
        let mut stats = BiconnectedComponentsStat::default();
        graph.insert_edge_update_bc_experimental(edge, &mut stats, num_iter, num_iter)?;

        let elapsed = if num_iter.is_none() {
            stats.bc_update_time + stats.bcc_find_time
        } else {
            stats.bcc_find_time
                + stats.single_source_shortest_paths_tm
                + extrapolate(stats.tot_d1_tm, stats.num_d1_iter, stats.tot_d1_iter)
                + extrapolate(stats.tot_d2_tm, stats.num_d2_iter, stats.tot_d2_iter)
        };
        let mut naive_iteration = Duration::ZERO;
        graph.approx_bcc_iter_tm(
            edge.src,
            edge.dst,
            &mut naive_iteration,
            num_iter.or(Some(10)),
        )?;

        if !elapsed.is_zero() {
            total_speedup += brandes_time.div_duration_f64(elapsed);
            measured += 1;
        }
        debug!(?edge, ?stats, ?elapsed, ?naive_iteration);
    }
    if measured > 0 {
        debug!(
            mean_speedup = total_speedup / f64::from(measured),
            "FUAD insertion benchmark"
        );
    }
    Ok(())
}

fn extrapolate(elapsed: Duration, sampled: i32, total: i32) -> Duration {
    if sampled > 0 {
        elapsed.mul_f64(f64::from(total) / f64::from(sampled))
    } else {
        Duration::ZERO
    }
}

#[test]
fn triangle_edit_records_bcc_size_and_source_pruning() -> Result<(), BetweennessCentralityError> {
    use icentral_graph_hash::GraphHash;
    use renew_traits::CreateNamedEmpty;

    let mut graph = Graph::<GraphHash>::empty("triangle and tail");
    for (u, v) in [(0, 1), (1, 2), (2, 3)] {
        graph.insert_edge(&Edge::new_with_ids(u, v))?;
    }
    let edge = Edge::new_with_ids(0, 2);
    let mut stats = BiconnectedComponentsStat::default();
    graph.insert_edge_update_bc_experimental(&edge, &mut stats, None, None)?;

    assert_eq!((stats.bcc_num_nodes, stats.bcc_num_edges), (3, 3));
    assert_eq!(
        [stats.tot_d0_iter, stats.tot_d1_iter, stats.tot_d2_iter],
        [1, 0, 2]
    );
    assert_eq!(graph.num_edges(), 4);
    assert!(graph.has_edge(&edge) || graph.has_edge(&edge.reversed()));
    assert!(graph
        .insert_edge_update_bc_experimental(&edge, &mut stats, None, None)
        .is_err());
    assert_eq!(graph.num_edges(), 4);
    Ok(())
}
