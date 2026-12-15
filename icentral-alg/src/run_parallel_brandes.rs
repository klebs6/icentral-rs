// ---------------- [ File: icentral-alg/src/run_parallel_brandes.rs ]
crate::ix!();

use icentral_brandes::BrandesGraph;
use std::path::Path;

fn check_destination(graph: &Path, scores: &Path) -> Result<(), BetweennessCentralityError> {
    match scores.metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.into()),
        Ok(meta) if !meta.is_file() => {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: "scores destination must be a regular file".into(),
            });
        }
        Ok(_) => {}
    }
    if same_file::is_same_file(graph, scores)? {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: "graph and scores must be different files".into(),
        });
    }
    Ok(())
}

/// Writes one `vertex: score` line per vertex, in ascending vertex ID order.
/// The destination may replace an existing scores file. An alias of the
/// input graph, including a hard link or symbolic link, is rejected.
pub fn run_parallel_brandes(
    graph_path: String,
    output_path: String,
    num_threads: i32,
) -> Result<(), BetweennessCentralityError> {
    if num_threads <= 0 {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: "Brandes requires at least one worker".into(),
        });
    }

    let path = Path::new(&output_path);
    check_destination(Path::new(&graph_path), path)?;
    let graph = Graph::<GraphHash>::try_from_filename(&graph_path)?;
    let scoring = BrandesGraph::new(&graph, graph.nodeid_range())?;
    let scores = scoring.scores(usize::try_from(num_threads)?)?;

    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut output = tempfile::NamedTempFile::new_in(parent)?;
    {
        let mut writer = BufWriter::new(output.as_file_mut());
        for (node, score) in scoring.nodes().iter().zip(scores) {
            writeln!(writer, "{}: {score}", node.val())?;
        }
        writer.flush()?;
    }
    // The destination could have changed while scoring a large graph.
    check_destination(Path::new(&graph_path), path)?;
    output.persist(path).map_err(|error| error.error)?;
    Ok(())
}
