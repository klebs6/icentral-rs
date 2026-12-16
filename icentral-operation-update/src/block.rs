//! Score a nonbridge edit on the extracted block. Its partition of the
//! original graph into groups attached at block vertices stays fixed.
use crate::imports::*;

pub(crate) fn score_block(
    component: &Component,
    edge: Edge,
    op: Operation,
    workers: usize,
) -> Result<BetweennessScores, BCError> {
    let block = Block::new(component, edge, op)?;
    let source = edge.src.val();
    let target = edge.dst.val();
    let n = component.num_nodes();
    // A shortest path from an equidistant source cannot use this edge,
    // even as one of several ties. Test both distances without the edge.
    let from_source = block.distances(source)?;
    let from_target = block.distances(target)?;
    let active: Vec<_> = (0..n)
        .filter(|&i| from_source[i] != from_target[i])
        .collect();
    let workers = workers.min(active.len());
    let changes = if workers == 1 {
        block.changes(&active)
    } else {
        block.parallel_changes(&active, workers)?
    };

    // Ordered pairs were counted in both directions. We always compute
    // with-edge minus without-edge, so reverse the sign for deletion.
    let factor = if op.is_insertion() { 0.5 } else { -0.5 };
    let mut result = BetweennessScores::new(n, "biconnected score delta");
    for (i, value) in changes.into_iter().enumerate() {
        result.set_score_for_node(NodeId::from(i), value * factor);
    }
    Ok(result)
}

struct Block {
    rows: Vec<Vec<usize>>,
    weight: Vec<f64>,
    ends: [usize; 2],
}

impl Block {
    fn new(component: &Component, edge: Edge, op: Operation) -> Result<Self, BCError> {
        if component.subgraph().edges().connects(edge.src, edge.dst) != op.is_deletion() {
            return Err(BCError::DataMismatch {
                msg: "Extracted block has the wrong edge state".into(),
            });
        }
        let n = component.num_nodes();
        let mut rows = Vec::with_capacity(n);
        let mut weight = Vec::with_capacity(n);
        for i in 0..n {
            let node = NodeId::from(i);
            let mut row: Vec<_> = component
                .neighbors(node)
                .into_iter()
                .map(|v| v.val())
                .collect();
            // Store the edited arc last at each end. The prefix exposes
            // the same snapshot without the edge for either operation.
            if node == edge.src || node == edge.dst {
                let other = if node == edge.src { edge.dst } else { edge.src };
                let degree = row.len();
                row.retain(|&v| v != other.val());
                if degree - row.len() != usize::from(op.is_deletion()) {
                    return Err(BCError::DataMismatch {
                        msg: "Extracted block adjacency disagrees with the edited edge".into(),
                    });
                }
                row.push(other.val());
            }
            rows.push(row);
            weight.push(1.0 + component.subgraph_micentraltude_through_articulation_point(node));
        }
        Ok(Self {
            rows,
            weight,
            ends: [edge.src.val(), edge.dst.val()],
        })
    }

    fn neighbors(&self, u: usize, joined: bool) -> &[usize] {
        let row = &self.rows[u];
        if !joined && self.ends.contains(&u) {
            &row[..row.len() - 1]
        } else {
            row
        }
    }

    fn distances(&self, start: usize) -> Result<Vec<usize>, BCError> {
        let mut depth = vec![usize::MAX; self.rows.len()];
        let mut queue = vec![start];
        depth[start] = 0;
        let mut pos = 0;
        while pos < queue.len() {
            let u = queue[pos];
            for &v in self.neighbors(u, false) {
                if depth[v] == usize::MAX {
                    depth[v] = depth[u] + 1;
                    queue.push(v);
                }
            }
            pos += 1;
        }
        if queue.len() != depth.len() {
            return Err(BCError::DataMismatch {
                msg: "Disconnected nonbridge block".into(),
            });
        }
        Ok(depth)
    }

    fn changes(&self, sources: &[usize]) -> Vec<f64> {
        let n = self.rows.len();
        let mut total = vec![0.0; n];
        let mut scratch = Search::new(n);
        let mut without = vec![0.0; n];
        for &s in sources {
            scratch.run(self, s, false);
            std::mem::swap(&mut without, &mut scratch.dependency);
            scratch.run(self, s, true);
            // A pair of distinct groups has w(s)*w(t) endpoint choices.
            // Attachment vertices on their own group's paths contribute
            // equally in both states. Only interior dependencies change.
            for i in 0..n {
                total[i] += self.weight[s] * (scratch.dependency[i] - without[i]);
            }
        }
        total
    }

    fn parallel_changes(&self, active: &[usize], workers: usize) -> Result<Vec<f64>, BCError> {
        std::thread::scope(|scope| {
            let mut handles = Vec::with_capacity(workers);
            let mut start = 0;
            let mut error = None;
            for i in 0..workers {
                let end = start + active.len() / workers + usize::from(i < active.len() % workers);
                let part = &active[start..end];
                match std::thread::Builder::new().spawn_scoped(scope, move || self.changes(part)) {
                    Ok(handle) => handles.push(handle),
                    Err(e) => {
                        error = Some(e.into());
                        break;
                    }
                }
                start = end;
            }
            // Always join every started worker, reducing in source order.
            let mut total = vec![0.0; self.rows.len()];
            for handle in handles {
                match handle.join() {
                    Ok(part) => {
                        for (v, add) in total.iter_mut().zip(part) {
                            *v += add;
                        }
                    }
                    Err(_) => {
                        error.get_or_insert_with(|| BCError::DataMismatch {
                            msg: "Block score worker panicked".into(),
                        });
                    }
                }
            }
            error.map_or(Ok(total), Err)
        })
    }
}

// The undirected rows double as predecessor lists when filtered by depth.
// Scratch space is linear in block vertices, per worker.
struct Search {
    queue: Vec<usize>,
    depth: Vec<usize>,
    paths: Vec<f64>,
    dependency: Vec<f64>,
}

impl Search {
    fn new(n: usize) -> Self {
        Self {
            queue: Vec::with_capacity(n),
            depth: vec![0; n],
            paths: vec![0.0; n],
            dependency: vec![0.0; n],
        }
    }

    fn run(&mut self, block: &Block, source: usize, joined: bool) {
        self.queue.clear();
        self.queue.push(source);
        self.depth.fill(usize::MAX);
        self.depth[source] = 0;
        self.paths.fill(0.0);
        self.paths[source] = 1.0;
        self.dependency.fill(0.0);
        let mut pos = 0;
        while pos < self.queue.len() {
            let u = self.queue[pos];
            let next = self.depth[u] + 1;
            for &v in block.neighbors(u, joined) {
                if self.depth[v] == usize::MAX {
                    self.depth[v] = next;
                    self.queue.push(v);
                }
                if self.depth[v] == next {
                    self.paths[v] += self.paths[u];
                }
            }
            pos += 1;
        }

        let logarithmic = self.paths.iter().any(|x| !x.is_finite());
        if logarithmic {
            self.recount(block, source, joined);
        }
        for &v in self.queue.iter().rev() {
            // Never credit the source. At depth one it is the only parent.
            if self.depth[v] <= 1 {
                break;
            }
            let demand = block.weight[v] + self.dependency[v];
            for &u in block.neighbors(v, joined) {
                if self.depth[u] + 1 == self.depth[v] {
                    let share = if logarithmic {
                        (self.paths[u] - self.paths[v]).exp2()
                    } else {
                        self.paths[u] / self.paths[v]
                    };
                    self.dependency[u] += share * demand;
                }
            }
        }
    }

    // Replay the shortest-path DAG in log space when a route count overflows.
    fn recount(&mut self, block: &Block, source: usize, joined: bool) {
        self.paths.fill(f64::NEG_INFINITY);
        self.paths[source] = 0.0;
        for &u in &self.queue {
            for &v in block.neighbors(u, joined) {
                if self.depth[u] + 1 == self.depth[v] {
                    let hi = self.paths[u].max(self.paths[v]);
                    let lo = self.paths[u].min(self.paths[v]);
                    self.paths[v] = hi + (lo - hi).exp2().ln_1p() * std::f64::consts::LOG2_E;
                }
            }
        }
    }
}
