// ---------------- [ File: icentral-timing-update/src/timing_update_bc_mem.rs ]
crate::ix!();

pub fn timing_update_bc_mem<GH>(
    paths_of_the_graphs: Vec<String>,
    num_random_edges: usize,
    rand_seed: i32,
    num_sources: usize,
    algorithms_to_eval: i32,
) -> Result<(), BetweennessCentralityError>
where
    Graph<GH>: HasEdge + MappedNodes + GetNodeIdRange + GetLimitedNodeIdRange,
    GH: BccGraphHashInterface,
{
    let mut cases = generate_random_edges_for_graphs_from_files::<GH>(
        rand_seed,
        num_random_edges,
        paths_of_the_graphs,
    )?;
    let num_sources = if num_sources == 0 {
        -1
    } else {
        i32::try_from(num_sources)?
    };
    for (graph, edges) in &mut cases {
        timing_update_bc_mem_graph(graph, edges, num_sources, algorithms_to_eval, None, None)?;
    }
    Ok(())
}
