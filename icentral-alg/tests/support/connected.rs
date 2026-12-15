// Share the oracle functions without re-registering another target's tests.
#[path = "paths.rs"]
mod paths;
pub(crate) use paths::{adjacency, Pair};
use paths::reference_scores;
use icentral_operation::Operation;

pub(crate) fn reachable(neighbors: &[Vec<usize>], start: usize, seen: &mut usize) {
    if *seen & (1 << start) != 0 {
        return;
    }
    *seen |= 1 << start;
    for &next in &neighbors[start] {
        reachable(neighbors, next, seen);
    }
}

pub(crate) fn graph_scores(n: usize, edges: &[Pair]) -> Vec<f64> {
    reference_scores(&adjacency(n, edges))
}

pub(crate) fn bcc_expected_delta(
    n: usize,
    old_edges: &[Pair],
    edited: Pair,
    op: Operation,
) -> Vec<f64> {
    let mut after = old_edges.to_vec();
    match op {
        Operation::Insertion => after.push(edited),
        Operation::Deletion => after.retain(|&edge| edge != edited),
    }
    graph_scores(n, old_edges)
        .into_iter()
        .zip(reference_scores(&adjacency(n, &after)))
        .map(|(old, new)| new - old)
        .collect()
}

pub(crate) fn agrees(actual: &[f64], expected: &[f64]) -> bool {
    actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() <= 1e-12)
}

pub(crate) fn connected_edits(mut check: impl FnMut(usize, &[Pair], Pair, Operation)) {
    for n in 2..=5 {
        let pairs: Vec<_> = (0..n)
            .flat_map(|u| (u + 1..n).map(move |v| (u, v)))
            .collect();
        for mask in 0..1 << pairs.len() {
            let old: Vec<_> = pairs
                .iter()
                .copied()
                .enumerate()
                .filter_map(|(i, edge)| (mask & (1 << i) != 0).then_some(edge))
                .collect();
            let mut seen = 0;
            reachable(&adjacency(n, &old), 0, &mut seen);
            if seen != (1 << n) - 1 {
                continue;
            }
            for (i, &edited) in pairs.iter().enumerate() {
                let op = if mask & (1 << i) == 0 {
                    Operation::Insertion
                } else {
                    let remaining: Vec<_> = old.iter().copied().filter(|&e| e != edited).collect();
                    let mut seen = 0;
                    reachable(&adjacency(n, &remaining), edited.0, &mut seen);
                    if seen & (1 << edited.1) == 0 {
                        continue;
                    }
                    Operation::Deletion
                };
                check(n, &old, edited, op);
            }
        }
    }
}
