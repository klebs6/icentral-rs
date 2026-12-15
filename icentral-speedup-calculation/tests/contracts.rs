use icentral_edge::Edge;
use icentral_edges::HasEdge;
use icentral_errors::BetweennessCentralityError;
use icentral_muc::{FindMucs, GetNumMucs};
use icentral_nodeid::NumNodes;
use icentral_speedup_calculation::{fuad_ideal_speedup, generate_random_edges, time_find_mucs};

#[test]
fn reductions_in_affected_sources_component_size_and_bfs_time_compose() {
    assert_eq!(fuad_ideal_speedup(1.0, 10.0, 20.0, 10.0, 20.0, 100.0), 1.0);
    assert_eq!(fuad_ideal_speedup(0.5, 5.0, 10.0, 10.0, 20.0, 50.0), 16.0);
}

struct EmptyGraph;

impl FindMucs for EmptyGraph {
    fn find_mucs_fast(&mut self) -> Result<(), BetweennessCentralityError> {
        Err(BetweennessCentralityError::DataMismatch {
            msg: "injected failure".into(),
        })
    }

    fn find_mucs(&mut self) {
        panic!("timing must use fallible MUC discovery")
    }
}

impl GetNumMucs for EmptyGraph {
    fn get_num_mucs(&mut self) -> usize {
        panic!("a failed discovery has no usable index")
    }
}

#[test]
fn failed_muc_discovery_is_not_a_timing_sample() {
    assert!(matches!(
        time_find_mucs(&mut EmptyGraph),
        Err(BetweennessCentralityError::DataMismatch { msg }) if msg == "injected failure"
    ));
}

impl NumNodes for EmptyGraph {
    fn num_nodes(&self) -> usize {
        0
    }
}

impl HasEdge for EmptyGraph {
    fn has_edge(&self, _: &Edge) -> bool {
        false
    }
}

#[test]
fn supplied_edges_are_replayed_in_input_order() {
    let edges = vec![Edge::new_with_ids(3, 2), Edge::new_with_ids(0, 1)];
    assert_eq!(
        generate_random_edges(&EmptyGraph, Some(edges.clone()), 100).unwrap(),
        edges
    );
}
