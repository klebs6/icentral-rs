crate::ix!();

/// Compact adjacency shared by Brandes workers. The caller supplies the graph's
/// vertex IDs, which may be sparse.
pub struct BrandesGraph {
    nodes: Vec<NodeId>,
    outgoing: Vec<Vec<usize>>,
    incoming: Vec<Vec<usize>>,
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
        let mut outgoing = Vec::with_capacity(nodes.len());
        let mut incoming = vec![Vec::new(); nodes.len()];
        for (source, &node) in nodes.iter().enumerate() {
            let neighbors = graph.neighbors(node);
            let mut row = Vec::with_capacity(neighbors.len());
            for neighbor in neighbors {
                let target = *indices
                    .get(&neighbor)
                    .ok_or_else(|| BCError::no_key(neighbor.val()))?;
                row.push(target);
                incoming[target].push(source);
            }
            outgoing.push(row);
        }
        Ok(Self {
            nodes,
            outgoing,
            incoming,
        })
    }

    pub fn nodes(&self) -> &[NodeId] {
        &self.nodes
    }

    /// Return unordered-pair betweenness for an undirected graph. Each worker
    /// owns its traversal buffers and partial scores. Reduction follows source
    /// chunk order, regardless of worker completion order.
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
                let chunk = n.div_ceil(workers);
                let mut handles = Vec::with_capacity(workers);
                for start in (0..n).step_by(chunk) {
                    let end = start.saturating_add(chunk).min(n);
                    handles.push(
                        std::thread::Builder::new()
                            .spawn_scoped(scope, move || self.accumulate(start..end))?,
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

    /// Accumulate a single source without the final undirected division.
    pub(crate) fn add_source(
        &self,
        source: NodeId,
        scores: &mut BetweennessScores,
    ) -> Result<(), BetweennessCentralityError> {
        let i = self.nodes.binary_search(&source).map_err(|_| BCError::no_key(source.val()))?;
        for (&id, contribution) in self.nodes.iter().zip(self.accumulate(i..i + 1)) {
            scores.increase_score_for_node(id, contribution);
        }
        Ok(())
    }

    fn accumulate(&self, sources: Range<usize>) -> Vec<f64> {
        let n = self.nodes.len();
        let mut scores = vec![0.0; n];
        let mut distance = vec![usize::MAX; n];
        let mut count = vec![0.0f64; n];
        let mut dependency = vec![0.0; n];
        let mut queue = Vec::with_capacity(n);

        for source in sources {
            distance[source] = 0;
            count[source] = 1.0;
            queue.push(source);
            let mut cursor = 0;
            while cursor < queue.len() {
                let vertex = queue[cursor];
                cursor += 1;
                let next_distance = distance[vertex] + 1;
                for &neighbor in &self.outgoing[vertex] {
                    if distance[neighbor] == usize::MAX {
                        distance[neighbor] = next_distance;
                        queue.push(neighbor);
                    }
                    if distance[neighbor] == next_distance {
                        count[neighbor] += count[vertex];
                    }
                }
            }

            // A layered graph can have exponentially many shortest paths.
            // Use log counts only for sources that exhaust the linear range.
            let logarithmic = queue.iter().any(|&vertex| !count[vertex].is_finite());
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

            // Reverse BFS order visits every successor before its predecessors.
            for &vertex in queue.iter().rev() {
                if vertex == source {
                    continue;
                }
                let previous_distance = distance[vertex] - 1;
                for &parent in &self.incoming[vertex] {
                    if distance[parent] == previous_distance {
                        let share = if logarithmic {
                            (count[parent] - count[vertex]).exp()
                        } else {
                            count[parent] / count[vertex]
                        };
                        dependency[parent] += share * (1.0 + dependency[vertex]);
                    }
                }
                scores[vertex] += dependency[vertex];
            }

            for &vertex in &queue {
                distance[vertex] = usize::MAX;
                count[vertex] = 0.0;
                dependency[vertex] = 0.0;
            }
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
