// ---------------- [ File: icentral-compare-runtime/src/compare_brandes_hash_vs_vector.rs ]
crate::ix!();

pub fn compare_brandes_hash_vs_vector<GH>(
    graph: &mut Graph<GH>,
    num_iter: usize,
) -> Result<(), BetweennessCentralityError>
where
    GH: NewFromGraphRef<Graph<GH>>
        + NumNodes
        + SpawnScores
        + MappedNodes
        + BrandesIterInit
        + BrandesIterUpdatePairDependenciesAndFill
        + BrandesIterUpdateDistancesAndPathForNeighbors,
    Graph<GH>: PrintHeader + GetLimitedNodeIdRange,
{
    graph.print_header();
    let mut graphhash = GH::new_from_graph_ref(graph, "compare_brandes_hash_vs_vector::graphhash");
    let sources = num_iter.min(graph.num_nodes()).min(graphhash.num_nodes());
    if sources == 0 {
        return Ok(());
    }
    let divisor = u32::try_from(sources)?;
    let mut timer = Timer::default();

    timer.start();
    std::hint::black_box(brandes_bc(graph, Some(sources))?);
    let vector_time = timer.interval();

    timer.start();
    std::hint::black_box(brandes_bc_hash(&mut graphhash, Some(sources))?);
    let hash_time = timer.interval();

    let full_scale = graph.num_nodes() as f64 / sources as f64;
    debug!(
        "Vector Brandes average per source: {:?}",
        vector_time / divisor
    );
    debug!("Hash Brandes average per source: {:?}", hash_time / divisor);
    debug!(
        "Vector Brandes estimated total: {:?}",
        vector_time.mul_f64(full_scale)
    );
    debug!(
        "Hash Brandes estimated total: {:?}",
        hash_time.mul_f64(full_scale)
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use icentral_edge::Edge;
    use icentral_edges::InsertEdge;
    use icentral_graph_hash::GraphHash;
    use renew_traits::{CreateNamedEmpty, InitWithSize};

    #[test]
    fn zero_sources_empty_graph_and_oversized_sample() {
        let mut graph = Graph::<GraphHash>::empty("comparison");
        compare_brandes_hash_vs_vector(&mut graph, 10).unwrap();
        graph.init_size(3);
        graph.insert_edge(&Edge::new_with_ids(0, 1)).unwrap();
        graph.insert_edge(&Edge::new_with_ids(1, 2)).unwrap();
        for sample in [0, 1, 10] {
            compare_brandes_hash_vs_vector(&mut graph, sample).unwrap();
        }
    }
}
