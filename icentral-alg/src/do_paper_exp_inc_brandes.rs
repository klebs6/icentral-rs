// ---------------- [ File: icentral-alg/src/do_paper_exp_inc_brandes.rs ]
crate::ix!();

pub fn maybe_do_paper_exp_inc_brandes<GH>(
    brandes_time_vec: &[Duration],
    edge_vec2: &[Vec<Edge>],
    num_iter: Option<usize>,
    path_vec: &[String],
    do_inc_brandes: bool,
) -> Result<(), BetweennessCentralityError>
where
    GH: BccGraphHashInterface,
{
    if do_inc_brandes {
        info!("Starting Incremental Brandes");

        if brandes_time_vec.len() != path_vec.len() || edge_vec2.len() != path_vec.len() {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: "expected one baseline time and edge list per graph".into(),
            });
        }

        for ((path, &brandes_time), edges) in path_vec.iter().zip(brandes_time_vec).zip(edge_vec2) {
            let graph = arcmut![Graph::<GH>::try_from_filename(path)?];
            exp_inc_brandes_p(graph, num_iter, edges, brandes_time)?;
        }
    }

    Ok(())
}
