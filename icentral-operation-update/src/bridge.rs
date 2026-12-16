// A bridge edit changes exactly the unordered pairs straddling its cut.
// Count each pair once. The caller's scores can include arbitrary offsets.
use crate::imports::*;
use std::collections::HashMap;

pub(crate) fn score_bridge<GH>(
    scores: &mut BetweennessScores,
    graph: &Graph<GH>,
    edge: Edge,
    op: Operation,
) -> Result<(), BetweennessCentralityError> {
    // Finish both traversals before modifying the caller's accumulator.
    let left = side(graph, edge.src, edge.dst)?;
    let right = side(graph, edge.dst, edge.src)?;
    let sign = if op.is_insertion() { 1.0 } else { -1.0 };
    let left_factor = sign * right.len() as f64;
    let right_factor = sign * left.len() as f64;
    for (nodes, factor) in [(left, left_factor), (right, right_factor)] {
        for (node, dependency) in nodes {
            scores.increase_score_for_node(node, factor * dependency);
        }
    }
    Ok(())
}

// On this side a shortest crossing path follows a shortest route to root.
// The number of choices on the far side cancels in each path fraction.
fn side<GH>(
    graph: &Graph<GH>,
    root: NodeId,
    opposite: NodeId,
) -> Result<Vec<(NodeId, f64)>, BetweennessCentralityError> {
    let mut index = HashMap::from([(root, 0usize)]);
    let mut queue = vec![(root, 0.0)];
    let mut depth = vec![0usize];
    let mut paths = vec![1.0f64];
    let mut arcs = Vec::new();
    let mut i = 0;
    while i < queue.len() {
        let u = queue[i].0;
        let level = depth[i] + 1;
        for v in graph.neighbors(u) {
            // For a deletion the bridge is still present in the graph.
            if v == opposite {
                if u == root {
                    continue;
                }
                return Err(BCError::DataMismatch {
                    msg: "Bridge endpoints have an alternate path".into(),
                });
            }
            let j = *index.entry(v).or_insert_with(|| {
                queue.push((v, 0.0));
                depth.push(level);
                paths.push(0.0);
                queue.len() - 1
            });
            if depth[j] == level {
                paths[j] += paths[i];
                arcs.push((i, j));
            }
        }
        i += 1;
    }

    // FIFO discovery orders the shortest-path arcs by increasing depth.
    // Replay them in log space if a route count exceeded the float range.
    let logarithmic = paths.iter().any(|n| !n.is_finite());
    if logarithmic {
        paths.fill(f64::NEG_INFINITY);
        paths[0] = 0.0;
        for &(parent, child) in &arcs {
            let hi = paths[parent].max(paths[child]);
            let lo = paths[parent].min(paths[child]);
            paths[child] = hi + (lo - hi).exp2().ln_1p() * std::f64::consts::LOG2_E;
        }
    }
    for (parent, child) in arcs.into_iter().rev() {
        if parent != 0 {
            let fraction = if logarithmic {
                (paths[parent] - paths[child]).exp2()
            } else {
                paths[parent] / paths[child]
            };
            queue[parent].1 += fraction * (1.0 + queue[child].1);
        }
    }
    // Each vertex here except the root itself has the root as an
    // intermediate vertex on every crossing route.
    queue[0].1 = (queue.len() - 1) as f64;
    Ok(queue)
}
