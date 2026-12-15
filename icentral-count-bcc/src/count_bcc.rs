// ---------------- [ File: icentral-count-bcc/src/count_bcc.rs ]
crate::ix!();

/// Log how many blocks contain at least the specified number of edges.
pub fn count_bcc<G, GH>(graph: &mut G, num_edges: i32) -> Result<(), BetweennessCentralityError>
where
    G: PrintHeader + NumEdges + FindBiconnectedComponent,
    GH: BccGraphHashInterface + NumEdges,
{
    let threshold = usize::try_from(num_edges)?;
    graph.print_header();

    let mut blocks = Vec::<GH>::new();
    graph.find_bicon_component(&mut blocks);
    let (largest, second_largest, matching) =
        summarize_edges(blocks.iter().map(NumEdges::num_edges), threshold);

    let total_edges = graph.num_edges();
    let fraction = if total_edges == 0 {
        0.0
    } else {
        largest as f64 / total_edges as f64
    };
    debug!("Edges in largest block: {largest}");
    debug!("Edges in second largest block: {second_largest}");
    debug!("Fraction of edges in largest block: {fraction}");
    debug!("Number of blocks: {}", blocks.len());
    debug!("Number of blocks with at least {threshold} edges: {matching}");
    Ok(())
}

fn summarize_edges(
    sizes: impl IntoIterator<Item = usize>,
    threshold: usize,
) -> (usize, usize, usize) {
    let (mut largest, mut second_largest, mut matching) = (0, 0, 0);
    for size in sizes {
        if size > largest {
            second_largest = largest;
            largest = size;
        } else {
            second_largest = second_largest.max(size);
        }
        matching += usize::from(size >= threshold);
    }
    (largest, second_largest, matching)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_empty_single_and_tied_blocks() {
        assert_eq!(summarize_edges([], 1), (0, 0, 0));
        assert_eq!(summarize_edges([3], 3), (3, 0, 1));
        assert_eq!(summarize_edges([3, 5, 1, 5, 2], 3), (5, 5, 3));
        assert_eq!(summarize_edges([5, 3, 5], 6), (5, 5, 0));
    }
}
