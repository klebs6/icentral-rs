// ---------------- [ File: icentral-brandes/src/brandes_incremental.rs ]
crate::ix!();

use crate::brandes_delta::brandes_delta_iter_locked;

pub fn incremental_brandes<G>(
    graph:    Arc<Mutex<G>>,
    src:      NodeId,
    dst:      NodeId,
    scores:   &mut BetweennessScores
) -> Result<(), BetweennessCentralityError> 

where G: NumNodes + VisitMarkersHandle + ResetVisitMarkersAndVisitNode + GetNeighborsForNode + Debug + FindSingleSourceShortestPaths
{
    let mut graph = graph.lock()?;
    let num_nodes = validate_edit(&*graph, src, dst, scores)?;
    let src_distances = graph.find_single_source_shortest_paths(src)?;
    let dst_distances = graph.find_single_source_shortest_paths(dst)?;
    let mut updated = scores.clone();

    for source in NodeIdRange::new(0,num_nodes) {

        let (mut src_distance, mut dst_distance) = (src_distances.distance(source), dst_distances.distance(source));
        if src_distance != dst_distance {
            let (mut from, mut to) = (src, dst);

            brandes_delta_iter_locked(
                &mut *graph,
                source, 
                &mut from,
                &mut to,
                &mut src_distance,
                &mut dst_distance,
                &mut updated
            )?;
        }
    }

    *scores = updated;
    Ok(())
}

pub fn incremental_brandes_experimental<G>(
    graph:    Arc<Mutex<G>>,
    src:      NodeId,
    dst:      NodeId,
    scores:   &mut BetweennessScores,
    time_vec: Arc<Mutex<Vec<Duration>>>,
    cnt_vec:  Arc<Mutex<Vec<usize>>>) 

-> Result<(),BetweennessCentralityError> 
where G: Debug 
       + VisitMarkersHandle 
       + NumNodes 
       + ResetVisitMarkersAndVisitNode 
       + GetNeighborsForNode 
       + FindSingleSourceShortestPaths
{

    let mut graph = graph.lock()?;
    let num_nodes = validate_edit(&*graph, src, dst, scores)?;
    let src_distances = graph.find_single_source_shortest_paths(src)?;
    let dst_distances = graph.find_single_source_shortest_paths(dst)?;
    let mut updated = scores.clone();

    let mut cnt_arr: Vec<usize>    = vec!{0,0,0};
    let mut tot_arr: Vec<Duration> = vec![Duration::default(); 3];

    for source in NodeIdRange::new(0,num_nodes) {

        let mut tm: Timer = Timer::default();

        tm.start();

        let (mut src_distance, mut dst_distance) = (src_distances.distance(source), dst_distances.distance(source));
        if src_distance != dst_distance {
            let (mut from, mut to) = (src, dst);

            brandes_delta_iter_locked(
                &mut *graph,
                source, 
                &mut from,
                &mut to,
                &mut src_distance,
                &mut dst_distance,
                &mut updated
            )?;
        }

        tm.stop();

        let abs_diff = if src_distance == dst_distance {
            0.0
        } else {
            (dst_distance - src_distance).abs()
        };

        match abs_diff {
            0.0  => {
                cnt_arr[0] += 1;
                tot_arr[0] += tm.interval();
            },

            1.0  => {
                cnt_arr[1] += 1;
                tot_arr[1] += tm.interval();
            },

            _  => {
                cnt_arr[2] += 1;
                tot_arr[2] += tm.interval();
            },
        }
    }

    drop(graph);
    let mut counts = cnt_vec.lock()?;
    let mut times = time_vec.lock()?;
    *counts = cnt_arr;
    *times = tot_arr;
    *scores = updated;

    Ok(())
}

fn validate_edit<G: GetNeighborsForNode + NumNodes>(
    graph: &G,
    src: NodeId,
    dst: NodeId,
    scores: &BetweennessScores,
) -> Result<usize, BetweennessCentralityError> {
    let num_nodes = graph.num_nodes();
    for endpoint in [src, dst] {
        if endpoint.val() >= num_nodes {
            return Err(BCError::no_key(endpoint.val()));
        }
    }
    // The incremental workspaces use dense IDs. Reject a sparse score
    // domain before looking up an endpoint that may have no adjacency row.
    for node in NodeIdRange::new(0, num_nodes) {
        if !scores.contains_node(node) {
            return Err(BCError::no_key(node.val()));
        }
    }
    if src == dst || graph.neighbors(src).contains(&dst) {
        return Err(BCError::DataMismatch {
            msg: format!("expected a missing edge between distinct vertices, got ({src}, {dst})"),
        });
    }
    Ok(num_nodes)
}
