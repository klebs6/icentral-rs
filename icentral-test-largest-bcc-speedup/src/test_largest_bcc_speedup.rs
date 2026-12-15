// ---------------- [ File: icentral-test-largest-bcc-speedup/src/test_largest_bcc_speedup.rs ]
crate::ix!();

/// Estimate the speedup of insertions confined to the largest biconnected component.
pub fn speedup_info_lbcc(
    graph: Arc<Mutex<Graph<GraphHash>>>,
    num_edges_to_insert: i32,
) -> Result<(), BetweennessCentralityError> {
    if num_edges_to_insert <= 0 {
        return Ok(());
    }

    let mut components: Vec<GraphHash> = Vec::new();
    let (graph_nodes, graph_size) = {
        let mut graph = graph.lock()?;
        graph.print_header();
        graph.find_bicon_component(&mut components);
        (graph.num_nodes(), graph.num_nodes() + graph.num_edges())
    };
    let mut bcc = components
        .into_iter()
        .max_by_key(|component| component.num_nodes() + component.num_edges())
        .ok_or_else(|| BetweennessCentralityError::DataMismatch {
            msg: "no biconnected component contains an insertion candidate".into(),
        })?;

    let candidates = gen_rand_edges_for_nodes(
        &mut WyRand::default(),
        num_edges_to_insert as usize,
        &bcc,
        &bcc.mapped_nodes(),
    )?;
    let size_fraction = (bcc.num_nodes() + bcc.num_edges()) as f64 / graph_size as f64;
    let mut estimates = Vec::with_capacity(candidates.len());

    for edge in candidates {
        let (d0, d1, d2) = bcc.find_pruning_counts_exp(edge.src, edge.dst)?;
        let active_fraction = (d1 + d2) as f64 / graph_nodes as f64;
        estimates.push(1.0 / (active_fraction * size_fraction));
        debug!(?edge, d0, d1, d2);
    }

    let stats = SpeedupStats::from(&mut estimates);
    debug!(?stats, "estimated equal-cost iteration speedups");
    debug!(
        lower_mean = stats.mean / 1.2,
        upper_mean = stats.mean,
        "estimated mean speedup"
    );
    Ok(())
}

#[test]
fn restricts_candidates_to_the_original_ids_in_the_largest_block(
) -> Result<(), BetweennessCentralityError> {
    use icentral_edge::Edge;
    use icentral_edges::InsertEdge;
    use renew_traits::CreateNamedEmpty;

    let mut graph = Graph::<GraphHash>::empty("four-cycle with tail");
    for (u, v) in [(0, 1), (1, 2), (2, 3), (3, 4), (4, 1)] {
        graph.insert_edge(&Edge::new_with_ids(u, v))?;
    }
    let graph = Arc::new(Mutex::new(graph));

    speedup_info_lbcc(graph.clone(), 2)?;
    assert!(speedup_info_lbcc(graph.clone(), 3).is_err());
    assert_eq!(graph.lock()?.num_edges(), 5);
    Ok(())
}
