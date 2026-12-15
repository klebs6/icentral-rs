// Simple-path enumeration shared by the graph and BCC oracles.
pub(crate) type Pair = (usize, usize);

pub(crate) fn adjacency(n: usize, edges: &[Pair]) -> Vec<Vec<usize>> {
    let mut neighbors = vec![vec![]; n];
    for &(u, v) in edges {
        neighbors[u].push(v);
        neighbors[v].push(u);
    }
    neighbors
}

struct ShortestRoutes<'a> {
    neighbors: &'a [Vec<usize>],
    target: usize,
    best_length: usize,
    count: usize,
    hits: Vec<usize>,
}

impl ShortestRoutes<'_> {
    // Enumerate simple paths. A shortest path in this graph is always simple.
    fn visit(&mut self, vertex: usize, used: usize, length: usize) {
        if vertex == self.target {
            if length < self.best_length {
                self.best_length = length;
                self.count = 0;
                self.hits.fill(0);
            }
            self.count += 1;
            for (v, hits) in self.hits.iter_mut().enumerate() {
                *hits += usize::from(used & (1 << v) != 0);
            }
        } else if length < self.best_length {
            for &next in &self.neighbors[vertex] {
                let bit = 1 << next;
                if used & bit == 0 {
                    self.visit(next, used | bit, length + 1);
                }
            }
        }
    }
}

pub(crate) fn reference_scores(neighbors: &[Vec<usize>]) -> Vec<f64> {
    let n = neighbors.len();
    let mut scores = vec![0.0; n];
    for source in 0..n {
        for target in source + 1..n {
            let mut paths = ShortestRoutes {
                neighbors,
                target,
                best_length: n,
                count: 0,
                hits: vec![0; n],
            };
            paths.visit(source, 1 << source, 0);
            if paths.count > 0 {
                for (vertex, score) in scores.iter_mut().enumerate() {
                    if vertex != source && vertex != target {
                        *score += paths.hits[vertex] as f64 / paths.count as f64;
                    }
                }
            }
        }
    }
    scores
}
