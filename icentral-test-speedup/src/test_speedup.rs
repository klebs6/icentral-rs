// ---------------- [ File: icentral-test-speedup/src/test_speedup.rs ]
crate::ix!();

/// Estimate the speedup of insertions over the whole graph.
pub fn speedup_info<GH: BccGraphHashInterface>(
    graph: &mut Graph<GH>,
    num_edges_to_insert: i32,
) -> Result<(), BetweennessCentralityError> {
    if num_edges_to_insert <= 0 {
        return Ok(());
    }

    let candidates = gen_rand_edges(&mut WyRand::default(), num_edges_to_insert as usize, graph)?;
    graph.print_header();
    let graph_size = (graph.num_nodes() + graph.num_edges()) as f64;
    let mut estimates = Vec::with_capacity(candidates.len());

    for edge in candidates {
        let mut bcc = GraphHash::empty("affected biconnected component");
        graph.insert_edge(&edge)?;
        let extraction = graph.find_edge_bcc_subgraph(&mut bcc, &edge);
        let restoration = graph.remove_edge(&edge);
        extraction?;
        restoration?;

        let (d0, d1, d2) = bcc.find_pruning_counts_exp(edge.src, edge.dst)?;
        let size_fraction = (bcc.num_nodes() + bcc.num_edges()) as f64 / graph_size;
        let active_fraction = (d1 + d2) as f64 / graph.num_nodes() as f64;
        estimates.push(1.0 / (active_fraction * size_fraction));
        debug!(?edge, d0, d1, d2, size_fraction);
    }

    let stats = SpeedupStats::from(&mut estimates);
    debug!(?stats, "estimated equal-cost iteration speedups");
    debug!(
        lower_mean = stats.mean / 1.5,
        upper_mean = stats.mean,
        "estimated mean speedup"
    );
    Ok(())
}

#[test]
fn all_path_nonedges_can_be_measured_without_editing_the_graph(
) -> Result<(), BetweennessCentralityError> {
    use icentral_edge::Edge;

    let mut graph = Graph::<GraphHash>::empty("path");
    let original = [(0, 1), (1, 2), (2, 3)].map(|(u, v)| Edge::new_with_ids(u, v));
    for edge in &original {
        graph.insert_edge(edge)?;
    }

    speedup_info(&mut graph, 3)?;
    assert_eq!(graph.num_edges(), original.len());
    assert!(original
        .iter()
        .all(|edge| graph.has_edge(edge) || graph.has_edge(&edge.reversed())));
    assert!(speedup_info(&mut graph, 4).is_err());
    assert_eq!(graph.num_edges(), original.len());
    Ok(())
}
