// ---------------- [ File: icentral-alg/src/do_paper_exp_inc_qube.rs ]
crate::ix!();

pub fn maybe_do_paper_exp_inc_qube<GH>(
    brandes_time_vec: &[Duration],
    edge_vec2: &[Vec<Edge>],
    num_iter: Option<usize>,
    max_time: Duration,
    path_vec: &[String],
    do_qube: bool,
) -> Result<(), BetweennessCentralityError>
where
    Graph<GH>: GetLimitedNodeIdRange + MappedNodes,
    GH: ClearMucs
        + CreateNamedEmpty
        + HasMapForNode
        + Debug
        + InsertNode
        + MappedNodes
        + BccGraphHashInterface
        + InsertEdgeUpdateMuc
        + RemoveBridges
        + NewFromGraphRef<Graph<GH>>
        + GetNeighborsForNode
        + NewFromCycleVec
        + FindConnectedComponents<GH, Error = BetweennessCentralityError>
        + GetNodeIdRange
        + IsValid
        + GetConnectedComponentSizes
        + ExtendWith<GH, Error = BetweennessCentralityError>,
{
    if do_qube {
        info!("Starting QUBE");

        if brandes_time_vec.len() != path_vec.len() || edge_vec2.len() != path_vec.len() {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: "expected one baseline time and edge list per graph".into(),
            });
        }

        for ((path, &brandes_time), edges) in path_vec.iter().zip(brandes_time_vec).zip(edge_vec2) {
            let mut graph = Graph::<GH>::try_from_filename(path)?;
            let mut loc_num_iter: Option<usize> = num_iter;

            if num_iter.is_some() && brandes_time < max_time {
                loc_num_iter = None;
            }

            exp_qube_p(&mut graph, loc_num_iter, edges, brandes_time)?;
        }
    }

    Ok(())
}
