// ---------------- [ File: icentral-naive/src/naive.rs ]
crate::ix!();

// Keep exact machine-word counts on the usual path. A count at or above
// usize::MAX uses that value as a marker and stores its natural logarithm
// separately. The final score needs only the ratio of two positive counts.
struct RouteCounts {
    exact: AllPairsShortestPathCounts,
    logs: HashMap<(NodeId, NodeId), f64>,
}

impl RouteCounts {
    fn log_count(&self, pair: (NodeId, NodeId)) -> f64 {
        match self.exact[pair] {
            usize::MAX => self.logs[&pair],
            count => (count as f64).ln(),
        }
    }

    fn add_through(&mut self, src: NodeId, via: NodeId, dst: NodeId) {
        let left = self.exact[(src, via)];
        let right = self.exact[(via, dst)];
        if left == 0 || right == 0 {
            return;
        }
        let pair = (src, dst);
        if let Some(count) = left
            .checked_mul(right)
            .and_then(|product| product.checked_add(self.exact[pair]))
            .filter(|&sum| sum < usize::MAX)
        {
            self.exact[pair] = count;
            return;
        }
        // log(exp(a) + exp(b)), with a = -infinity for an empty subtotal.
        // b is finite, and shifting by the larger term prevents overflow.
        let a = self.log_count(pair);
        let b = self.log_count((src, via)) + self.log_count((via, dst));
        let sum = a.max(b) + (-(a - b).abs()).exp().ln_1p();
        self.exact[pair] = usize::MAX;
        self.logs.insert(pair, sum);
    }

    fn fraction_through(&self, src: NodeId, via: NodeId, dst: NodeId) -> f64 {
        let total = self.exact[(src, dst)];
        if total == usize::MAX {
            let log_fraction = self.log_count((src, via)) + self.log_count((via, dst))
                - self.log_count((src, dst));
            return log_fraction.min(0.0).exp();
        }
        self.exact[(src, via)] as f64 * self.exact[(via, dst)] as f64 / total as f64
    }
}

pub struct NaiveBetweennessCentrality {
    scores: BetweennessScores,
    all_pairs_distances: AllPairsDistances,
    all_pairs_shortest_path_counts: RouteCounts,
}

impl NaiveBetweennessCentrality {
    pub fn scores(&self) -> BetweennessScores {
        self.scores.clone()
    }

    pub fn scores_ref(&self) -> &BetweennessScores {
        &self.scores
    }

    fn compute(&mut self, graph: &Graph<GraphHash>, labels: &[NodeId]) {
        let n = labels.len();
        let indices: HashMap<_, _> = labels
            .iter()
            .copied()
            .enumerate()
            .map(|(index, label)| (label, NodeId::from(index)))
            .collect();
        let distances = &mut self.all_pairs_distances;
        let paths = &mut self.all_pairs_shortest_path_counts;
        for (index, &label) in labels.iter().enumerate() {
            let src = NodeId::from(index);
            distances[(src, src)] = 0.0;
            for neighbor in graph.neighbors(label) {
                if neighbor != label {
                    let dst = indices[&neighbor];
                    distances[(src, dst)] = 1.0;
                    paths.exact[(src, dst)] = 1;
                }
            }
        }

        // Floyd-Warshall first computes the final distances for all pairs.
        for via in NodeIdRange::new(0, n) {
            for src in NodeIdRange::new(0, n) {
                let to_via = distances[(src, via)];
                for dst in NodeIdRange::new(0, n) {
                    let through_via = to_via + distances[(via, dst)];
                    if through_via < distances[(src, dst)] {
                        distances[(src, dst)] = through_via;
                    }
                }
            }
        }

        // Count shortest paths by their highest-index internal vertex. Zero
        // diagonal counts prevent using either endpoint as an internal vertex.
        for via in NodeIdRange::new(0, n) {
            for src in NodeIdRange::new(0, n) {
                if paths.exact[(src, via)] == 0 {
                    continue;
                }
                for dst in NodeIdRange::new(0, n) {
                    if distances[(src, dst)] == distances[(src, via)] + distances[(via, dst)] {
                        paths.add_through(src, via, dst);
                    }
                }
            }
        }

        // Graph edges are undirected, so each connected endpoint pair contributes once.
        for src in NodeIdRange::new(0, n) {
            for dst in NodeIdRange::new(src.val() + 1, n - src.val() - 1) {
                if paths.exact[(src, dst)] == 0 {
                    continue;
                }
                for (index, &label) in labels.iter().enumerate() {
                    let via = NodeId::from(index);
                    if via != src
                        && via != dst
                        && distances[(src, dst)] == distances[(src, via)] + distances[(via, dst)]
                    {
                        self.scores
                            .increase_score_for_node(label, paths.fraction_through(src, via, dst));
                    }
                }
            }
        }
    }
}

impl From<&MutexGuard<'_, Graph<GraphHash>>> for NaiveBetweennessCentrality {
    fn from(graph: &MutexGuard<'_, Graph<GraphHash>>) -> Self {
        let mut labels = graph.nodeid_range();
        labels.sort_unstable();
        let n = labels.len();
        let scores = if labels.iter().copied().eq(NodeIdRange::new(0, n)) {
            BetweennessScores::new(n, "naive_betweenness_centrality.scores")
        } else {
            BetweennessScores::new_from_nodeids(
                labels.clone(),
                "naive_betweenness_centrality.scores",
            )
        };
        let mut result = Self {
            scores,
            all_pairs_distances: AllPairsDistances::new(
                n,
                "naive_betweenness_centrality.distances",
            ),
            all_pairs_shortest_path_counts: RouteCounts {
                exact: AllPairsShortestPathCounts::new(
                    n,
                    "naive_betweenness_centrality.path_counts",
                ),
                logs: HashMap::new(),
            },
        };
        result.compute(graph, &labels);
        result
    }
}

pub fn naive_betweenness_centrality(
    graph: Arc<Mutex<Graph<GraphHash>>>,
) -> Result<BetweennessScores, BetweennessCentralityError> {
    let graph = graph.lock()?;
    let result = NaiveBetweennessCentrality::from(&graph);
    Ok(result.scores)
}
