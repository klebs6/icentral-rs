// ---------------- [ File: icentral-test-incremental-brandes/src/test_incremental_brandes.rs ]
crate::ix!();

pub fn incremental_brandes_test<GH: BccGraphHashInterface>(
    graph: Arc<Mutex<Graph<GH>>>,
    num_edges_to_insert: Option<usize>,
    rand_edge_vec: Option<Vec<Edge>>,
) -> Result<(), BetweennessCentralityError> {
    let (candidates, brandes_time) = {
        let mut graph = graph.lock()?;
        let supplied = rand_edge_vec.unwrap_or_default();
        let candidates = if supplied.is_empty() {
            gen_rand_edges(
                &mut WyRand::default(),
                num_edges_to_insert.unwrap_or(1),
                &*graph,
            )?
        } else {
            supplied
        };
        if candidates.is_empty() {
            return Ok(());
        }
        let started = std::time::Instant::now();
        brandes_bc(&mut *graph, None)?;
        (candidates, started.elapsed())
    };
    exp_inc_brandes_p(graph, None, &candidates, brandes_time)
}
