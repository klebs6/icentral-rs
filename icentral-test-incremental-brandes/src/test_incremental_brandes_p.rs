// ---------------- [ File: icentral-test-incremental-brandes/src/test_incremental_brandes_p.rs ]
crate::ix!();
use icentral_scores::CreateScoresVector;

pub fn exp_inc_brandes_p<GH: BccGraphHashInterface>(
    graph: Arc<Mutex<Graph<GH>>>,
    _num_iter: Option<usize>,
    rand_edge_vec: &[Edge],
    brandes_time: Duration,
) -> Result<(), BetweennessCentralityError> {
    if rand_edge_vec.is_empty() {
        return Ok(());
    }
    let baseline = {
        let graph = graph.lock()?;
        graph.print_header();
        graph.create_scores_vector()
    };

    let counts = Arc::new(Mutex::new(Vec::new()));
    let times = Arc::new(Mutex::new(Vec::new()));
    let mut total_counts = [0; 3];
    let mut total_times = [Duration::ZERO; 3];
    let mut speedups = Vec::new();

    for edge in rand_edge_vec {
        let mut scores = baseline.clone();
        incremental_brandes_experimental(
            graph.clone(),
            edge.src,
            edge.dst,
            &mut scores,
            times.clone(),
            counts.clone(),
        )?;
        let times = times.lock()?;
        let counts = counts.lock()?;
        for i in 0..3 {
            total_counts[i] += counts[i];
            total_times[i] += times[i];
        }
        let elapsed: Duration = times.iter().sum();
        if !elapsed.is_zero() {
            speedups.push(brandes_time.div_duration_f64(elapsed));
        }
    }

    for (distance_difference, (count, time)) in
        total_counts.into_iter().zip(total_times).enumerate()
    {
        let average = (count > 0).then(|| time.div_f64(count as f64));
        debug!(distance_difference, count, ?average);
    }
    if !speedups.is_empty() {
        let mean_speedup = speedups.iter().sum::<f64>() / speedups.len() as f64;
        debug!(mean_speedup, "incremental Brandes");
    }
    Ok(())
}

#[test]
fn triangle_closure_has_no_distance_one_sources() -> Result<(), BetweennessCentralityError> {
    use icentral_graph_hash::GraphHash;
    use renew_traits::CreateNamedEmpty;

    let mut graph = Graph::<GraphHash>::empty("three-vertex path");
    graph.insert_edge(&Edge::new_with_ids(0, 1))?;
    graph.insert_edge(&Edge::new_with_ids(1, 2))?;
    let graph = Arc::new(Mutex::new(graph));
    let insertion = Edge::new_with_ids(0, 2);
    let mut scores = BetweennessScores::new(3, "path scores");
    scores.set_score_for_node(NodeId::from(1), 1.0);
    let counts = Arc::new(Mutex::new(Vec::new()));

    incremental_brandes_experimental(
        graph.clone(),
        insertion.src,
        insertion.dst,
        &mut scores,
        Arc::new(Mutex::new(Vec::new())),
        counts.clone(),
    )?;

    assert_eq!(*counts.lock()?, [1, 0, 2]);
    assert_eq!(
        [0, 1, 2].map(|u| scores.score_for_node(NodeId::from(u))),
        [0.0; 3]
    );
    exp_inc_brandes_p(graph, None, &[insertion], Duration::from_millis(1))?;
    Ok(())
}
