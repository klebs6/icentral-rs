crate::ix!();

/// Compact adjacency shared by Brandes workers. The caller supplies the graph's
/// vertex IDs, which may be sparse.
pub struct BrandesGraph {
    nodes: Vec<NodeId>,
    outgoing: Rows,
    incoming: Rows,
}

// Compressed sparse rows. Empty rows have equal consecutive offsets.
struct Rows {
    offsets: Box<[usize]>,
    arcs: Box<[usize]>,
}

impl std::ops::Index<usize> for Rows {
    type Output = [usize];

    #[inline]
    fn index(&self, i: usize) -> &[usize] {
        &self.arcs[self.offsets[i]..self.offsets[i + 1]]
    }
}

impl BrandesGraph {
    pub fn new<G: GetNeighborsForNode>(
        graph: &G,
        mut nodes: Vec<NodeId>,
    ) -> Result<Self, BetweennessCentralityError> {
        nodes.sort_unstable();
        nodes.dedup();
        let indices: HashMap<_, _> = nodes
            .iter()
            .enumerate()
            .map(|(i, &node)| (node, i))
            .collect();
        let n = nodes.len();
        let mut offsets = Vec::with_capacity(n + 1);
        offsets.push(0);
        let mut targets = Vec::new();
        let mut reverse = vec![0usize; n + 1];
        for &node in &nodes {
            let neighbors = graph.neighbors(node);
            targets.reserve(neighbors.len());
            for neighbor in neighbors {
                let target = *indices
                    .get(&neighbor)
                    .ok_or_else(|| BCError::no_key(neighbor.val()))?;
                targets.push(target);
                reverse[target + 1] += 1;
            }
            offsets.push(targets.len());
        }
        let outgoing = Rows {
            offsets: offsets.into_boxed_slice(),
            arcs: targets.into_boxed_slice(),
        };

        // Slot v+1 goes from degree to write cursor to the end of row v.
        // Visit sources in order to preserve the order of floating-point sums.
        let mut start = 0;
        for cursor in &mut reverse[1..] {
            let degree = *cursor;
            *cursor = start;
            start += degree;
        }
        let mut parents = vec![0; outgoing.arcs.len()];
        for source in 0..n {
            for &target in &outgoing[source] {
                let cursor = &mut reverse[target + 1];
                parents[*cursor] = source;
                *cursor += 1;
            }
        }
        let incoming = Rows {
            offsets: reverse.into_boxed_slice(),
            arcs: parents.into_boxed_slice(),
        };
        Ok(Self {
            nodes,
            outgoing,
            incoming,
        })
    }

    pub fn nodes(&self) -> &[NodeId] {
        &self.nodes
    }

    // On an undirected graph, a search visits k vertices and scans a arcs in
    // its component. Cut sorted source IDs near equal shares of that work.
    // Retain the original reduction order when all sources cost the same.
    fn source_ranges(&self, workers: usize) -> Vec<Range<usize>> {
        let n = self.nodes.len();
        let uniform = || {
            let chunk = n.div_ceil(workers);
            (0..n)
                .step_by(chunk)
                .map(|start| start..(start + chunk).min(n))
                .collect()
        };
        let mut weight = vec![0usize; n];
        let mut queue = Vec::with_capacity(n);
        let mut total = 0u128;
        for root in 0..n {
            if weight[root] != 0 {
                continue;
            }
            queue.clear();
            queue.push(root);
            weight[root] = 1;
            let mut cursor = 0;
            let mut arcs = 0;
            while cursor < queue.len() {
                let row = &self.outgoing[queue[cursor]];
                cursor += 1;
                arcs += row.len();
                for &next in row {
                    if weight[next] == 0 {
                        weight[next] = 1;
                        queue.push(next);
                    }
                }
            }
            let k = queue.len();
            if k == n {
                return uniform();
            }
            total += (k as u128) * ((k + arcs) as u128);
            for &node in &queue {
                weight[node] = k + arcs;
            }
        }
        if weight.iter().all(|&w| w == weight[0]) {
            return uniform();
        }

        // Round each cumulative target to the nearest source boundary.
        // Compute the quotient first to avoid multiplying total by workers.
        let count = workers as u128;
        let mut ranges = Vec::with_capacity(workers);
        let mut end = 0;
        let mut prefix = 0u128;
        for worker in 1..workers {
            let j = worker as u128;
            let target = total / count * j + ((total % count) * j + count / 2) / count;
            let start = end;
            let limit = n - (workers - worker);
            while end < limit {
                let next = prefix + weight[end] as u128;
                if end > start && next.abs_diff(target) >= prefix.abs_diff(target) {
                    break;
                }
                prefix = next;
                end += 1;
            }
            ranges.push(start..end);
        }
        ranges.push(end..n);
        ranges
    }

    /// Return unordered-pair betweenness for an undirected graph. Each worker
    /// owns its traversal buffers and partial scores. Results are reduced by
    /// increasing source range, independent of completion order. Changing the
    /// source grouping may change the last bits of floating-point sums.
    pub fn scores(&self, workers: usize) -> Result<Vec<f64>, BetweennessCentralityError> {
        let n = self.nodes.len();
        if n == 0 {
            return Ok(Vec::new());
        }
        let workers = workers.clamp(1, n);
        let mut scores = if workers == 1 {
            self.accumulate(0..n)
        } else {
            std::thread::scope(|scope| -> Result<Vec<f64>, BetweennessCentralityError> {
                let mut handles = Vec::with_capacity(workers);
                for sources in self.source_ranges(workers) {
                    handles.push(
                        std::thread::Builder::new()
                            .spawn_scoped(scope, move || self.accumulate(sources))?,
                    );
                }
                let mut scores = vec![0.0; n];
                for handle in handles {
                    let partial = handle.join().map_err(|_| BCError::DataMismatch {
                        msg: "Brandes scoring worker panicked".to_owned(),
                    })?;
                    for (total, value) in scores.iter_mut().zip(partial) {
                        *total += value;
                    }
                }
                Ok(scores)
            })?
        };
        for score in &mut scores {
            *score /= 2.0;
        }
        Ok(scores)
    }

    /// Add raw dependencies in the caller's source order, including repeats.
    /// Final undirected normalization belongs to the caller.
    pub(crate) fn add_sources(
        &self,
        sources: &[NodeId],
        scores: &mut BetweennessScores,
    ) -> Result<(), BetweennessCentralityError> {
        let index = |id: &NodeId| {
            self.nodes.binary_search(id).map_err(|_| BCError::no_key(id.val()))
        };
        match sources {
            [] => return Ok(()),
            [source] => {
                let i = index(source)?;
                for (&id, value) in self.nodes.iter().zip(self.accumulate(i..i + 1)) {
                    scores.increase_score_for_node(id, value);
                }
            }
            _ => {
                let indices = sources.iter().map(index).collect::<Result<Vec<_>, _>>()?;
                // Seed before traversal to preserve the order of floating-point
                // additions. Each old scatter added +0.0 even to untouched keys.
                let totals = self.accumulate_seeded(indices, |_| {
                    self.nodes.iter().map(|&id| scores.score_for_node(id) + 0.0).collect()
                });
                for (&id, value) in self.nodes.iter().zip(totals) {
                    scores.set_score_for_node(id, value);
                }
            }
        }
        Ok(())
    }

    fn accumulate(&self, sources: Range<usize>) -> Vec<f64> {
        self.accumulate_seeded(sources, |n| vec![0.0; n])
    }

    fn accumulate_seeded(
        &self,
        sources: impl IntoIterator<Item = usize>,
        seed: impl FnOnce(usize) -> Vec<f64>,
    ) -> Vec<f64> {
        let n = self.nodes.len();
        let mut scores = seed(n);
        let mut distance = vec![usize::MAX; n];
        let mut count = vec![0.0f64; n];
        let mut dependency = vec![0.0; n];
        let mut queue = Vec::with_capacity(n);

        for source in sources {
            let mut logarithmic = false;
            distance[source] = 0;
            count[source] = 1.0;
            queue.push(source);
            let mut cursor = 0;
            while cursor < queue.len() {
                let vertex = queue[cursor];
                cursor += 1;
                let next_distance = distance[vertex] + 1;
                let paths = count[vertex];
                // FIFO order settles every predecessor before this vertex.
                // Check the completed count once, including at a sink.
                logarithmic |= !paths.is_finite();
                for &neighbor in &self.outgoing[vertex] {
                    if distance[neighbor] == usize::MAX {
                        distance[neighbor] = next_distance;
                        count[neighbor] = paths;
                        dependency[neighbor] = 0.0;
                        queue.push(neighbor);
                    } else if distance[neighbor] == next_distance {
                        count[neighbor] += paths;
                    }
                }
            }

            // Recompute every reachable count in log space if needed.
            if logarithmic {
                count[source] = 0.0;
                for &vertex in &queue[1..] {
                    let previous = distance[vertex] - 1;
                    let mut total = f64::NEG_INFINITY;
                    for &parent in &self.incoming[vertex] {
                        if distance[parent] == previous {
                            let lower = total.min(count[parent]);
                            let upper = total.max(count[parent]);
                            total = upper + (lower - upper).exp().ln_1p();
                        }
                    }
                    count[vertex] = total;
                }
            }

            // All successors have contributed before we retire a vertex,
            // so later steps no longer need its distance. The only parent
            // of a vertex at depth one is the source, which is excluded.
            for &vertex in queue[1..].iter().rev() {
                let previous = distance[vertex] - 1;
                let value = dependency[vertex];
                if previous != 0 {
                    let paths = count[vertex];
                    let weight = 1.0 + value;
                    for &parent in &self.incoming[vertex] {
                        if distance[parent] == previous {
                            let share = if logarithmic {
                                (count[parent] - paths).exp()
                            } else {
                                count[parent] / paths
                            };
                            dependency[parent] += share * weight;
                        }
                    }
                }
                scores[vertex] += value;
                distance[vertex] = usize::MAX;
            }
            distance[source] = usize::MAX;
            queue.clear();
        }
        scores
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture(Vec<Vec<NodeId>>);

    impl NumNodes for Fixture {
        fn num_nodes(&self) -> usize {
            self.0.len()
        }
    }

    impl GetNeighborsForNode for Fixture {
        fn neighbors(&self, node: NodeId) -> Neighbors {
            self.0[node.val()].clone()
        }
    }

    impl CreateScoresVector for Fixture {
        fn create_scores_vector(&self) -> BetweennessScores {
            BetweennessScores::new(self.num_nodes(), "fixture")
        }
    }

    fn node_ids(n: usize) -> Vec<NodeId> {
        (0..n).map(NodeId::from).collect()
    }

    #[test]
    fn snapshot_reads_each_sparse_row_once_and_preserves_order() {
        struct Sparse(std::cell::RefCell<Vec<usize>>);

        impl GetNeighborsForNode for Sparse {
            fn neighbors(&self, node: NodeId) -> Neighbors {
                let last = usize::MAX - 1;
                self.0.borrow_mut().push(node.val());
                match node.val() {
                    7 => vec![last, 7, 31, last],
                    31 => vec![31, last],
                    _ => vec![],
                }
                .into_iter()
                .map(NodeId::from)
                .collect()
            }
        }

        let last = usize::MAX - 1;
        let input = Sparse(Default::default());
        let ids = [last, 7, 20, 31, last, 7].map(NodeId::from);
        let g = BrandesGraph::new(&input, ids.to_vec()).unwrap();
        assert_eq!(g.nodes(), [7, 20, 31, last].map(NodeId::from));
        assert_eq!(&g.outgoing[0][..], &[3, 0, 2, 3]);
        assert!(g.outgoing[1].is_empty());
        assert!(g.incoming[1].is_empty());
        assert_eq!(&g.incoming[2][..], &[0, 2]);
        assert_eq!(&g.incoming[3][..], &[0, 0, 2]);
        assert_eq!(input.0.into_inner(), [7, 20, 31, last]);
    }

    #[test]
    fn snapshot_rejects_an_in_range_index_outside_the_id_set() {
        let f = Fixture(vec![vec![], vec![], vec![NodeId::from(1)]]);
        assert!(matches!(
            BrandesGraph::new(&f, vec![NodeId::from(2), NodeId::zero()]),
            Err(BCError::NoKey { key: 1 })
        ));
    }

    #[test]
    fn snapshot_is_a_stable_transpose_for_all_three_vertex_multigraphs_up_to_two_copies() {
        // Each ordered pair, including loops, has multiplicity zero, one
        // or two. Request a non-sorted order and inspect both row sets.
        for mut code in 0..3usize.pow(9) {
            let mut adj = vec![vec![]; 3];
            for row in &mut adj {
                for target in [2, 0, 1] {
                    for _ in 0..code % 3 {
                        row.push(NodeId::from(target));
                    }
                    code /= 3;
                }
            }
            let f = Fixture(adj);
            let g = BrandesGraph::new(&f, node_ids(3)).unwrap();
            for i in 0..3 {
                let forward: Vec<_> = f.0[i].iter().map(|v| v.val()).collect();
                let mut reverse = vec![];
                for (source, row) in f.0.iter().enumerate() {
                    for v in row {
                        if v.val() == i {
                            reverse.push(source);
                        }
                    }
                }
                assert_eq!(&g.outgoing[i][..], forward);
                assert_eq!(&g.incoming[i][..], reverse);
            }
        }
    }

    #[test]
    fn balances_grouped_sources_and_preserves_uniform_chunks() {
        let mut rows = vec![vec![]; 64];
        for v in 1..32 {
            rows[v - 1].push(NodeId::from(v));
            rows[v].push(NodeId::from(v - 1));
        }
        let graph = BrandesGraph::new(&Fixture(rows), node_ids(64)).unwrap();
        assert_eq!(graph.source_ranges(4), [0..8, 8..16, 16..24, 24..64]);
        for workers in 1..=64 {
            let ranges = graph.source_ranges(workers);
            assert_eq!(ranges.len(), workers);
            assert!(ranges.iter().all(|range| !range.is_empty()));
            assert!(ranges.into_iter().flatten().eq(0..64));
        }
        for workers in [0, 1, 2, 3, 4, 7] {
            assert_eq!(graph.scores(workers).unwrap(), graph.scores(1).unwrap());
        }
        let isolates = BrandesGraph::new(&Fixture(vec![vec![]; 7]), node_ids(7)).unwrap();
        assert_eq!(isolates.source_ranges(3), [0..3, 3..6, 6..7]);
    }

    #[test]
    fn workers_agree_on_tied_paths_and_an_unreachable_vertex() {
        let fixture = Fixture(vec![
            [1, 2].map(NodeId::from).to_vec(),
            [0, 3].map(NodeId::from).to_vec(),
            [0, 3].map(NodeId::from).to_vec(),
            [1, 2].map(NodeId::from).to_vec(),
            vec![],
        ]);
        let graph = BrandesGraph::new(&fixture, node_ids(5)).unwrap();
        for workers in [1, 2, 4, 10] {
            assert_eq!(graph.scores(workers).unwrap(), [0.5, 0.5, 0.5, 0.5, 0.0]);
        }
    }

    #[test]
    fn empty_graph_and_neighbor_outside_domain() {
        let empty = BrandesGraph::new(&Fixture(vec![]), vec![]).unwrap();
        assert!(empty.scores(4).unwrap().is_empty());
        let fixture = Fixture(vec![vec![NodeId::from(9)]]);
        assert!(matches!(
            BrandesGraph::new(&fixture, node_ids(1)),
            Err(BCError::NoKey { key: 9 })
        ));
    }

    #[test]
    fn path_counts_beyond_linear_float_range_have_finite_shares() {
        let layers = 1_030;
        let mut adjacency = vec![vec![NodeId::from(1), NodeId::from(2)]];
        for layer in 1..layers {
            let next = [2 * layer + 1, 2 * layer + 2].map(NodeId::from).to_vec();
            adjacency.push(next.clone());
            adjacency.push(next);
        }
        adjacency.extend([vec![], vec![]]);
        let fixture = Fixture(adjacency);
        let graph = BrandesGraph::new(&fixture, node_ids(fixture.num_nodes())).unwrap();
        let result = graph.accumulate(0..1);
        assert!((result[1] - (layers - 1) as f64).abs() < 1e-7);
        assert_eq!(result[1], result[2]);
        assert_eq!(result[2 * layers], 0.0);
    }

    #[test]
    fn mixed_sources_preserve_unequal_shares_across_the_float_limit() {
        // A chain of 16 parallel edges per step ends in a diamond.
        // From 0, the first count of 2^1024 occurs at the sink for
        // end=255 and at the fork for end=256. Central sources fit
        // in f64 and reuse the same worker's scratch after overflow.
        for end in [255usize, 256] {
            let (a, b, sink, n) = (end + 1, end + 2, end + 3, end + 4);
            let mut rows = vec![vec![]; n];
            let mut link = |u: usize, v: usize, copies: usize| {
                for _ in 0..copies {
                    rows[u].push(NodeId::from(v));
                    rows[v].push(NodeId::from(u));
                }
            };
            for u in 0..end {
                link(u, u + 1, 16);
            }
            link(end, a, 4);
            link(end, b, 12);
            link(a, sink, 1);
            link(b, sink, 1);
            let graph = BrandesGraph::new(&Fixture(rows), node_ids(n)).unwrap();

            // Count unordered pairs separated by each chain vertex.
            // Of 49 shortest a-b paths, 48 use the fork and one the sink.
            // Each chain-to-sink pair splits 4:12 between the two arms.
            let mut expected = vec![0.0; n];
            for u in 0..=end {
                expected[u] = (u * (n - u - 1)) as f64;
            }
            expected[end] += 48.0 / 49.0;
            expected[sink] = 1.0 / 49.0;
            expected[a] = (end + 1) as f64 / 4.0;
            expected[b] = 3.0 * expected[a];

            for workers in [1, 4] {
                let scores = graph.scores(workers).unwrap();
                assert_eq!(scores.len(), n);
                for (u, (&got, &want)) in scores.iter().zip(&expected).enumerate() {
                    assert!(
                        (got - want).abs() < 1e-7,
                        "end={end} workers={workers} vertex={u} got {got}, expected {want}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_new_source_can_reach_part_of_the_previous_search() {
        // Directed edges make the reachable sets overlap only partly.
        // The parent of 2 changes on the second search. The self-loop
        // never supplies a shortest path to a distinct endpoint.
        let fixture = Fixture(vec![
            vec![NodeId::from(1), NodeId::from(2)],
            vec![NodeId::from(2)],
            vec![NodeId::from(2), NodeId::from(3)],
            vec![],
            vec![],
        ]);
        let graph = BrandesGraph::new(&fixture, node_ids(5)).unwrap();
        assert_eq!(graph.accumulate(0..5), [0.0, 0.0, 2.0, 0.0, 0.0]);
        assert_eq!(graph.accumulate(1..5), [0.0, 0.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn only_the_terminal_sink_exceeds_the_float_range() {
        // From 0, the fork has 16^255 = 2^1020 paths. Both arms fit
        // in f64, but their counts sum to 2^1024 at a sink with no arcs.
        let (fork, a, b, sink, n) = (255usize, 256, 257, 258, 259);
        let mut rows = vec![vec![]; n];
        for i in 0..fork {
            rows[i] = vec![NodeId::from(i + 1); 16];
        }
        rows[fork] = vec![NodeId::from(a); 4];
        rows[fork].extend([NodeId::from(b); 12]);
        rows[a].push(NodeId::from(sink));
        rows[b].push(NodeId::from(sink));
        let graph = BrandesGraph::new(&Fixture(rows), node_ids(n)).unwrap();
        let scores = graph.accumulate(0..1);

        // Each internal chain vertex carries every later target.
        // Only the sink's unit contribution is shared by the two arms.
        assert_eq!(scores.len(), n);
        assert_eq!(scores[0], 0.0);
        for i in 1..=fork {
            assert!((scores[i] - (n - 1 - i) as f64).abs() < 1e-7);
        }
        assert!((scores[a] - 0.25).abs() < 1e-12);
        assert!((scores[b] - 0.75).abs() < 1e-12);
        assert_eq!(scores[sink], 0.0);
    }


    #[test]
    #[ignore = "run explicitly in release mode to measure Brandes"]
    fn brandes_release_benchmark() {
        use std::hint::black_box;
        use std::time::{Duration, Instant};

        fn median(mut run: impl FnMut()) -> Duration {
            let mut times = [Duration::ZERO; 5];
            for elapsed in &mut times {
                let start = Instant::now();
                run();
                *elapsed = start.elapsed();
            }
            times.sort_unstable();
            times[2]
        }

        for n in [256, 1_200] {
            let fixture = Fixture(
                (0..n)
                    .map(|vertex| {
                        [1, 17, 41]
                            .into_iter()
                            .flat_map(|hop| {
                                [
                                    NodeId::from((vertex + hop) % n),
                                    NodeId::from((n + vertex - hop) % n),
                                ]
                            })
                            .collect()
                    })
                    .collect(),
            );
            let graph = BrandesGraph::new(&fixture, node_ids(n)).unwrap();
            let baseline = brandes_betweenness_centrality(&fixture).unwrap();
            for workers in [1, 2, 4] {
                let actual = graph.scores(workers).unwrap();
                for (node, value) in actual.into_iter().enumerate() {
                    assert!((value - baseline.score_for_node(NodeId::from(node))).abs() < 1e-8);
                }
            }
            let legacy = median(|| {
                black_box(brandes_betweenness_centrality(&fixture).unwrap());
            });
            let build = median(|| {
                black_box(BrandesGraph::new(&fixture, node_ids(n)).unwrap());
            });
            println!("n={n} legacy={legacy:?} snapshot={build:?}");
            for workers in [1, 2, 4] {
                let elapsed = median(|| {
                    black_box(graph.scores(workers).unwrap());
                });
                println!("n={n} workers={workers} score={elapsed:?}");
            }
        }
    }
}
