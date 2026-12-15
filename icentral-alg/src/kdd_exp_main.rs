// ---------------- [ File: icentral-alg/src/kdd_exp_main.rs ]
crate::ix!();

type Error = BetweennessCentralityError;

fn invalid(msg: impl Into<String>) -> Error {
    Error::DataMismatch { msg: msg.into() }
}

fn fields<const N: usize>(line: Option<&str>) -> Result<[&str; N], Error> {
    line.into_iter()
        .flat_map(|s| s.split(',').map(str::trim))
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| invalid(format!("expected {N} fields in the KDD header")))
}

fn flag(s: &str) -> Result<bool, Error> {
    match s {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(invalid(format!("expected 0 or 1, got {s:?}"))),
    }
}

/// Each rank reads the same configuration and immutable graph files. Seeded
/// samples are identical on each rank, so edit i belongs to rank i % size.
/// No rank waits for a message if a peer encounters an I/O or scoring error.
pub fn kdd_exp_main<GH>(rank: i32, size: i32, world: &dyn Communicator) -> Result<(), Error>
where
    GH: BccGraphHashInterface + GetNodeIdRange + GetNeighborsForNode + RemoveEdge,
{
    if rank != world.rank() || size != world.size() {
        return Err(invalid("rank or size does not match the MPI communicator"));
    }
    if mpi::environment::threading_support() == mpi::Threading::Single {
        return Err(invalid(
            "KDD worker threads require at least MPI_THREAD_FUNNELED",
        ));
    }
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [path] = args.as_slice() else {
        return Err(invalid("expected one KDD configuration path"));
    };
    let config = std::fs::read_to_string(path)?;
    run::<GH>(
        &config,
        rank.try_into()?,
        size.try_into()?,
        |path, index, edge, mode, elapsed| {
            println!(
                "rank={rank} graph={path:?} edit={index} edge={edge:?} mode={mode} elapsed_ns={}",
                elapsed.as_nanos()
            );
        },
    )
}

fn run<GH>(
    config: &str,
    rank: usize,
    size: usize,
    mut report: impl FnMut(&str, usize, Edge, &str, Duration),
) -> Result<(), Error>
where
    GH: BccGraphHashInterface + GetNodeIdRange + GetNeighborsForNode + RemoveEdge,
{
    let mut lines = config.lines().map(str::trim).filter(|s| !s.is_empty());
    let [deletion] = fields(lines.next())?;
    let op = if flag(deletion)? {
        Operation::Deletion
    } else {
        Operation::Insertion
    };
    let [count, workers, seed] = fields(lines.next())?;
    let count: usize = count.parse()?;
    let workers: usize = workers.parse()?;
    let mut rng = WyRand::new_seed(i64::from(seed.parse::<i32>()?) as u64);
    let [ext, full, block] = fields(lines.next())?;
    let (ext, full, block) = (flag(ext)?, flag(full)?, flag(block)?);
    if fields::<4>(lines.next())? != ["0"; 4] || !(full || block) {
        return Err(invalid(
            "select graph or BCC iCentral and disable the four legacy baselines",
        ));
    }
    if count == 0 || workers == 0 || rank >= size {
        return Err(invalid("invalid edit count, worker count or rank"));
    }
    let mut paths = lines.flat_map(str::split_whitespace).peekable();
    if paths.peek().is_none() {
        return Err(invalid("expected at least one graph path"));
    }
    for path in paths {
        let mut graph = Graph::<GH>::try_from_filename(path)?;
        let edges = if ext {
            let text = std::fs::read_to_string(format!("{path}.edges"))?;
            let mut edges = Vec::new();
            for line in text.lines().filter(|s| !s.trim().is_empty()) {
                let mut ids = line.split_whitespace();
                let (Some(u), Some(v), None) = (ids.next(), ids.next(), ids.next()) else {
                    return Err(invalid(format!("expected two endpoints in {line:?}")));
                };
                let edge = Edge::new_with_ids(u.parse()?, v.parse()?);
                if edge.src == edge.dst || !graph.edges().connects(edge.src, edge.dst) {
                    return Err(invalid(format!(
                        "expected an existing non-loop edge, got {edge:?}"
                    )));
                }
                edges.push(edge);
            }
            edges
        } else if op.is_deletion() {
            gen_rand_edges_deletions_with_rng::<_, GH>(&mut rng, count, &mut graph)
        } else {
            gen_rand_edges(&mut rng, count, &graph)?
        };
        if edges.len() != count {
            return Err(invalid(format!(
                "{path} supplied {} edits, expected {count}",
                edges.len()
            )));
        }
        for (i, edge) in edges.into_iter().enumerate().skip(rank).step_by(size) {
            // External insertion replays an existing edge. Restore it before
            // processing the next independent sample on the same topology.
            let replay = ext && op.is_insertion();
            if replay {
                graph.remove_edge(&edge)?;
            }
            let mut reference: Option<Vec<f64>> = None;
            for (enabled, mode) in [(full, "graph"), (block, "bcc")] {
                if !enabled {
                    continue;
                }
                let start = Instant::now();
                let delta = score(&mut graph, edge, op, workers, mode == "bcc")?;
                let elapsed = start.elapsed();
                if !delta.iter().all(|x| x.is_finite()) {
                    return Err(invalid(format!(
                        "nonfinite {mode} score change for {edge:?}"
                    )));
                }
                // Exclude verification and reporting from the timed section.
                if let Some(expected) = &reference {
                    for (v, (&x, &y)) in expected.iter().zip(&delta).enumerate() {
                        if (x - y).abs() > 1e-8 * x.abs().max(y.abs()).max(1.0) {
                            return Err(invalid(format!(
                                "graph and block deltas diverged for {edge:?} at vertex {v}: {x} vs {y}"
                            )));
                        }
                    }
                } else if full && block {
                    reference = Some(delta);
                }
                report(path, i, edge, mode, elapsed);
            }
            if replay {
                graph.insert_edge(&edge)?;
            }
        }
    }
    Ok(())
}

// Time component construction and incremental scoring. A bridge joins or
// splits two sides whose scores cannot be recovered from a two-node block.
fn score<GH>(
    graph: &mut Graph<GH>,
    edge: Edge,
    op: Operation,
    workers: usize,
    bcc: bool,
) -> Result<Vec<f64>, Error>
where
    GH: BccGraphHashInterface + GetNodeIdRange + GetNeighborsForNode + RemoveEdge,
{
    let mut component = Component::new_biconnected("KDD block");
    if bcc {
        match op {
            Operation::Insertion => graph.find_edge_bcc_with_component(&mut component, &edge)?,
            Operation::Deletion => graph.prepare_edge_bcc(&mut component, &edge, true)?,
        }
    }
    if !bcc || component.num_nodes() == 2 {
        component = Component::new_from_graph_ref(graph, "KDD graph");
    }
    let local = Edge::new(
        component.label_map_outin(edge.src),
        component.label_map_outin(edge.dst),
    );
    let mut delta = BetweennessScores::new(component.num_nodes(), "KDD change");
    let component = arcmut![component];
    icentral(workers, &mut delta, component.clone(), local, Some(op))?;
    let component = component.lock()?;
    let mut output = vec![0.0; graph.num_nodes()];
    for node in delta.nodeid_range() {
        output[component.label_map_inout(node).val()] = delta.score_for_node(node);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_modes_agree_on_the_triangle_tail_and_its_inverse() {
        let mut graph = Graph::<GraphHash>::empty("path");
        for u in 0..3 {
            graph.insert_edge(&Edge::new_with_ids(u, u + 1)).unwrap();
        }
        let shortcut = Edge::new_with_ids(0, 2);
        for bcc in [false, true] {
            assert_eq!(
                score(&mut graph, shortcut, Operation::Insertion, 2, bcc).unwrap(),
                [0.0, -2.0, 0.0, 0.0]
            );
        }
        graph.insert_edge(&shortcut).unwrap();
        for bcc in [false, true] {
            assert_eq!(
                score(&mut graph, shortcut, Operation::Deletion, 2, bcc).unwrap(),
                [0.0, 2.0, 0.0, 0.0]
            );
        }
    }

    #[test]
    fn seeded_deletions_split_once_and_bad_external_input_fails() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cycle");
        let name = path.to_str().unwrap();
        std::fs::write(&path, "4 4 0 1 1 2 2 3 3 0").unwrap();
        let config = format!("1\n4,1,6\n0,0,1\n0,0,0,0\n{name}");
        let sample = |rank, size| {
            let mut edits = Vec::new();
            run::<GraphHash>(&config, rank, size, |_, i, e, _, _| edits.push((i, e))).unwrap();
            edits
        };
        let mut split = sample(0, 2);
        split.extend(sample(1, 2));
        split.sort_unstable_by_key(|e| e.0);
        assert_eq!(split, sample(0, 1));
        assert_eq!(split.len(), 4);
        let replay = format!("0\n1,1,6\n1,1,1\n0,0,0,0\n{name}");
        std::fs::write(format!("{name}.edges"), "2 0").unwrap();
        assert!(run::<GraphHash>(&replay, 0, 1, |_, _, _, _, _| panic!(
            "unexpected result for absent edge"
        ))
        .is_err());
        std::fs::write(format!("{name}.edges"), "1  0").unwrap();
        let mut reports = 0;
        run::<GraphHash>(&replay, 0, 1, |_, _, _, _, _| reports += 1).unwrap();
        assert_eq!(reports, 2);
    }
}
