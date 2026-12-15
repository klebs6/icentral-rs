// ---------------- [ File: icentral-test-insertion/src/test_insertion_max_iter.rs ]
crate::ix!();
use icentral_nodeid::NumNodes;

pub fn insertion_test_fuad_max_iter<GH: BccGraphHashInterface>(
    graph: &mut Graph<GH>,
    num_edges_to_insert: usize,
    num_iter: usize,
    time_to_run_all_iter: Option<Duration>,
    rand_edge_vec: Option<Vec<Edge>>,
) -> Result<(), BetweennessCentralityError>
where
    Graph<GH>: InsertEdgeUpdateBc + ApproxBrandesIterationRuntimeOnBccSubgraph,
{
    let supplied = rand_edge_vec.unwrap_or_default();
    let edges = if supplied.is_empty() {
        gen_rand_edges(&mut WyRand::default(), num_edges_to_insert, graph)?
    } else {
        supplied
    };
    if edges.is_empty() {
        return Ok(());
    }
    if num_iter == 0 {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: "the FUAD source iteration budget must be positive".into(),
        });
    }

    let sources = num_iter.min(graph.num_nodes());
    if sources == 0 {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: "cannot benchmark insertion sources in an empty graph".into(),
        });
    }
    let started = std::time::Instant::now();
    brandes_bc_hash_out(graph, Some(sources))?;
    let approximate = started
        .elapsed()
        .mul_f64(graph.num_nodes() as f64 / sources as f64);
    let within_budget = time_to_run_all_iter.is_some_and(|budget| approximate <= budget);
    if within_budget {
        let started = std::time::Instant::now();
        brandes_bc_hash_out(graph, None)?;
        exp_fuad_p(graph, None, &edges, started.elapsed())
    } else {
        exp_fuad_p(graph, Some(num_iter), &edges, approximate)
    }
}

#[test]
fn zero_source_budget_rejects_a_supplied_edit_before_mutation(
) -> Result<(), BetweennessCentralityError> {
    let mut graph = Graph::<GraphHash>::empty("three-vertex path");
    graph.insert_edge(&Edge::new_with_ids(0, 1))?;
    graph.insert_edge(&Edge::new_with_ids(1, 2))?;
    let edges = vec![Edge::new_with_ids(0, 2)];

    assert!(insertion_test_fuad_max_iter(&mut graph, 1, 0, None, Some(edges)).is_err());
    assert_eq!(graph.num_edges(), 2);
    Ok(())
}
