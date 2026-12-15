// ---------------- [ File: icentral-naive/src/naive.rs ]
crate::ix!();

pub struct NaiveBetweennessCentrality {
    scores: BetweennessScores,
    all_pairs_distances: AllPairsDistances,
    all_pairs_shortest_path_counts: AllPairsShortestPathCounts,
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
                    paths[(src, dst)] = 1;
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
                let to_via = paths[(src, via)];
                if to_via == 0 {
                    continue;
                }
                for dst in NodeIdRange::new(0, n) {
                    if distances[(src, dst)] == distances[(src, via)] + distances[(via, dst)] {
                        paths[(src, dst)] += to_via * paths[(via, dst)];
                    }
                }
            }
        }

        // Graph edges are undirected, so each connected endpoint pair contributes once.
        for src in NodeIdRange::new(0, n) {
            for dst in NodeIdRange::new(src.val() + 1, n - src.val() - 1) {
                let path_count = paths[(src, dst)];
                if path_count == 0 {
                    continue;
                }
                for (index, &label) in labels.iter().enumerate() {
                    let via = NodeId::from(index);
                    if via != src
                        && via != dst
                        && distances[(src, dst)] == distances[(src, via)] + distances[(via, dst)]
                    {
                        let through_via = paths[(src, via)] as f64 * paths[(via, dst)] as f64;
                        self.scores
                            .increase_score_for_node(label, through_via / path_count as f64);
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
            all_pairs_shortest_path_counts: AllPairsShortestPathCounts::new(
                n,
                "naive_betweenness_centrality.path_counts",
            ),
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
