// ---------------- [ File: icentral-timing-update/src/timing_update_bc_graph.rs ]
crate::ix!();

pub struct TimingUpdateConfig {

    /// None means do all sources, not approx
    ///
    pub limit_sources: Option<usize>,

    /*algo flag*/

    pub do_brandes:    bool,

    /* brandes time */

    pub num_threads:   usize,

    /// in case the edges are already in the graph
    ///
    pub del_edge:      bool,

    pub op:            Operation,
}

impl Default for TimingUpdateConfig {

    fn default() -> Self {
        Self {
            limit_sources: None,
            do_brandes:    true,
            num_threads:   1,
            del_edge:      false,
            op:            Operation::Insertion,
        }
    }
}

/// The distributed benchmark requires MPI, which this build does not provide.
pub fn timing_update_bc_graph<GH>(
    _graph: &mut Graph<GH>,
    _edges: &mut Vec<Edge>,
    _component: &CompType,
    _brandes_time: Option<Duration>,
    _config: TimingUpdateConfig,
) -> Result<(), BetweennessCentralityError> {
    Err(BetweennessCentralityError::NoMPI)
}
