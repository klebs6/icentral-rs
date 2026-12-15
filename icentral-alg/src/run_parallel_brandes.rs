// ---------------- [ File: icentral-alg/src/run_parallel_brandes.rs ]
crate::ix!();

use icentral_brandes::BrandesGraph;
use std::path::Path;

/// Writes one `vertex: score` line per vertex, in ascending vertex ID order.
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

    let graph = Graph::<GraphHash>::try_from_filename(&graph_path)?;
    let scoring = BrandesGraph::new(&graph, graph.nodeid_range())?;
    let scores = scoring.scores(usize::try_from(num_threads)?)?;

    let path = Path::new(&output_path);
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
    output.persist(path).map_err(|error| error.error)?;
    Ok(())
}
