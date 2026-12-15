// ---------------- [ File: icentral-graph/src/mcb_find.rs ]
crate::ix!();
use std::collections::VecDeque;

impl<GH> McbFind for Graph<GH> {
    fn mcb_find(&self) {
        let basis = self.minimum_cycle_basis();
        *self.mcb.write().unwrap_or_else(|error| error.into_inner()) = basis;
    }
}

impl<GH> Graph<GH> {
    /// Compute a minimum-total-length cycle basis for an unweighted simple graph.
    /// Horton candidates from consistently tie-broken shortest-path trees contain
    /// a minimum basis. Greedy binary elimination picks one from those candidates.
    pub fn minimum_cycle_basis(&self) -> MinimumCycleBasis {
        let mut edges: Vec<_> = self.edges().iter()
            .filter(|edge| edge.src != edge.dst)
            .map(|edge| Edge::new(edge.src.min(edge.dst), edge.src.max(edge.dst)))
            .collect();
        edges.sort_unstable();
        edges.dedup();
        let vertices = self.nodeid_range();
        let node_index: HashMap<_, _> = vertices.into_iter().enumerate()
            .map(|(index, node)| (node, index))
            .collect();
        let mut neighbors = vec![Vec::new(); node_index.len()];
        for (index, edge) in edges.iter().enumerate() {
            let (u, v) = (node_index[&edge.src], node_index[&edge.dst]);
            neighbors[u].push((v, index));
            neighbors[v].push((u, index));
        }
        let endpoints: Vec<_> = edges.iter()
            .map(|edge| (node_index[&edge.src], node_index[&edge.dst]))
            .collect();

        let mut candidates = HashSet::new();
        let words = edges.len().div_ceil(64);
        for root in 0..neighbors.len() {
            let paths = shortest_path_masks(root, &neighbors, words);
            for (edge_index, &(u, v)) in endpoints.iter().enumerate() {
                if let (Some(from), Some(to)) = (&paths[u], &paths[v]) {
                    let mut cycle = from.clone();
                    xor(&mut cycle, to);
                    cycle[edge_index / 64] ^= 1 << (edge_index % 64);
                    let length: usize = cycle.iter().map(|word| word.count_ones() as usize).sum();
                    if length != 0 {
                        candidates.insert((length, cycle));
                    }
                }
            }
        }

        let mut candidates: Vec<_> = candidates.into_iter().collect();
        candidates.sort_unstable();
        let mut pivots: Vec<Option<Vec<u64>>> = vec![None; edges.len()];
        let mut basis = Vec::new();
        for (_, cycle) in candidates {
            let mut row = cycle.clone();
            while let Some(word_index) = row.iter().rposition(|&word| word != 0) {
                let pivot = word_index * 64 + row[word_index].ilog2() as usize;
                if let Some(previous) = &pivots[pivot] {
                    xor(&mut row, previous);
                } else {
                    pivots[pivot] = Some(row);
                    basis.push(Cycle::from_edges(order_cycle(&cycle, &edges)));
                    break;
                }
            }
        }

        MinimumCycleBasis::from_cycles(basis)
    }
}

fn shortest_path_masks(
    root: usize,
    neighbors: &[Vec<(usize, usize)>],
    words: usize,
) -> Vec<Option<Vec<u64>>> {
    let mut distances = vec![usize::MAX; neighbors.len()];
    let mut paths = vec![None; neighbors.len()];
    let mut queue = VecDeque::from([root]);
    distances[root] = 0;
    paths[root] = Some(vec![0; words]);
    while let Some(node) = queue.pop_front() {
        let next_distance = distances[node] + 1;
        for &(neighbor, edge) in &neighbors[node] {
            if distances[neighbor] < next_distance {
                continue;
            }
            let mut path = paths[node].as_ref().expect("each BFS vertex has a path").clone();
            path[edge / 64] |= 1 << (edge % 64);
            if distances[neighbor] > next_distance {
                distances[neighbor] = next_distance;
                paths[neighbor] = Some(path);
                queue.push_back(neighbor);
            } else if paths[neighbor].as_ref().is_some_and(|old| path.iter().rev().lt(old.iter().rev())) {
                // Compare the additive perturbation sum of 2^edge_rank exactly.
                paths[neighbor] = Some(path);
            }
        }
    }
    paths
}

fn xor(a: &mut [u64], b: &[u64]) {
    for (to, from) in a.iter_mut().zip(b) {
        *to ^= from;
    }
}

fn order_cycle(mask: &[u64], graph_edges: &[Edge]) -> Vec<Edge> {
    let cycle: Vec<_> = graph_edges.iter().enumerate()
        .filter(|(i, _)| mask[i / 64] & (1 << (i % 64)) != 0)
        .map(|(_, edge)| *edge)
        .collect();
    let mut neighbors: HashMap<NodeId, Vec<NodeId>> = HashMap::new();
    for edge in &cycle {
        neighbors.entry(edge.src).or_default().push(edge.dst);
        neighbors.entry(edge.dst).or_default().push(edge.src);
    }
    let mut ordered = Vec::with_capacity(cycle.len());
    let start = cycle[0].src;
    let mut previous = start;
    let mut current = cycle[0].dst;
    ordered.push(Edge::new(previous, current));
    while current != start {
        let pair = &neighbors[&current];
        let next = if pair[0] == previous { pair[1] } else { pair[0] };
        ordered.push(Edge::new(current, next));
        (previous, current) = (current, next);
    }
    ordered
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortest_independent_cycles_survive_sparse_ids_and_an_isolated_node() {
        let mut graph = Graph::<()>::empty("minimum cycle basis");
        for (u, v) in [(1, 5), (5, 9), (9, 1), (5, 14), (14, 9), (14, 81)] {
            graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
        }
        graph.nodes_map.set_neighbors(NodeId::from(92), Vec::new());
        let result = graph.minimum_cycle_basis();
        assert_eq!(result.num_cycles(), 2);
        let mut members = Vec::new();
        for cycle in result.cycles() {
            assert_eq!(cycle.num_edges(), 3);
            let edges = cycle.edges();
            assert_eq!(edges[0].src, edges[2].dst);
            assert_eq!(edges[0].dst, edges[1].src);
            assert_eq!(edges[1].dst, edges[2].src);
            let mut nodes: Vec<_> = edges.iter().map(|edge| edge.src.val()).collect();
            nodes.sort_unstable();
            members.push(nodes);
        }
        members.sort_unstable();
        assert_eq!(members, vec![vec![1, 5, 9], vec![5, 9, 14]]);
    }
}
