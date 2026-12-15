// ---------------- [ File: icentral-test-insertion/src/test_insertion_hash.rs ]
crate::ix!();

pub fn insertion_test_fuad_hash(
    graph: &mut Graph<GraphHash>,
    num_edges_to_insert: i32,
) -> Result<(), BetweennessCentralityError> {
    if num_edges_to_insert <= 0 {
        return Ok(());
    }
    let edges = gen_rand_edges(&mut WyRand::default(), num_edges_to_insert as usize, graph)?;
    let started = std::time::Instant::now();
    brandes_bc_hash_out(graph, None)?;
    exp_fuad_p(graph, None, &edges, started.elapsed())
}

#[test]
fn hash_insertion_finishes_at_exhaustion_without_duplicating_an_edge(
) -> Result<(), BetweennessCentralityError> {
    let mut graph = Graph::<GraphHash>::empty("three-vertex path");
    graph.insert_edge(&Edge::new_with_ids(0, 1))?;
    graph.insert_edge(&Edge::new_with_ids(1, 2))?;

    insertion_test_fuad_hash(&mut graph, 1)?;
    let only_candidate = Edge::new_with_ids(0, 2);
    assert!(graph.has_edge(&only_candidate) || graph.has_edge(&only_candidate.reversed()));
    assert_eq!(graph.num_edges(), 3);
    assert!(insertion_test_fuad_hash(&mut graph, 1).is_err());
    assert_eq!(graph.num_edges(), 3);
    Ok(())
}
