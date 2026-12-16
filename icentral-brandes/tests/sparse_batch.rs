use icentral_brandes::{
    brandes_bc, brandes_bc_hash_out, brandes_betweenness_centrality, brandes_iter_hash_out,
};
use icentral_errors::BetweennessCentralityError;
use icentral_neighbors::{GetNeighborsForNode, Neighbors};
use icentral_nodeid::{GetLimitedNodeIdRange, MappedNodes, NodeId, NumNodes};
use icentral_scores::{BetweennessScores, CreateScoresVector};
use std::cell::Cell;

// Four-cycle 30–4–90–8–30 with a leaf at 30 and an isolated vertex.
const IDS: [usize; 6] = [30, 4, 90, 8, 50, 999];

struct Sparse {
    order: Vec<usize>,
    initial: f64,
    reads: Cell<usize>,
}

impl Sparse {
    fn new(order: &[usize]) -> Self {
        Self { order: order.to_vec(), initial: 0.0, reads: Cell::new(0) }
    }
}

impl NumNodes for Sparse {
    fn num_nodes(&self) -> usize {
        IDS.len()
    }
}

impl MappedNodes for Sparse {
    fn mapped_nodes(&self) -> Vec<NodeId> {
        IDS.map(NodeId::from).to_vec()
    }
}

impl GetLimitedNodeIdRange for Sparse {
    fn limited_nodeid_range(&self, cap: Option<usize>) -> Vec<NodeId> {
        self.order.iter().take(cap.unwrap_or(self.order.len())).copied().map(NodeId::from).collect()
    }
}

impl CreateScoresVector for Sparse {
    fn create_scores_vector(&self) -> BetweennessScores {
        let mut scores = BetweennessScores::new_from_graph_ref(self, "sparse batch");
        scores.set_score_for_node(NodeId::from(30), self.initial);
        scores
    }
}

impl GetNeighborsForNode for Sparse {
    fn neighbors(&self, id: NodeId) -> Neighbors {
        self.reads.set(self.reads.get() + 1);
        let row: &[usize] = match id.val() {
            30 => &[4, 8, 50],
            4 | 8 => &[30, 90],
            90 => &[4, 8],
            50 => &[30],
            999 => &[],
            _ => panic!("unexpected vertex {id}"),
        };
        row.iter().copied().map(NodeId::from).collect()
    }
}

fn values(scores: &BetweennessScores) -> [f64; 6] {
    assert_eq!(scores.len(), IDS.len());
    IDS.map(|i| scores.score_for_node(NodeId::from(i)))
}

#[test]
fn only_the_uncapped_traversal_halves_the_tied_paths() {
    let mut g = Sparse::new(&IDS);
    let expected = [3.5, 1.0, 0.5, 1.0, 0.0, 0.0];
    assert_eq!(values(&brandes_betweenness_centrality(&g).unwrap()), expected);
    assert_eq!(values(&brandes_bc(&mut g, None).unwrap()), expected);
    assert_eq!(values(&brandes_bc_hash_out(&g, None).unwrap()), expected);
    let raw = values(&brandes_bc(&mut g, Some(IDS.len())).unwrap());
    assert_eq!(raw, expected.map(|x| x * 2.0));
}

#[test]
fn every_sparse_prefix_including_repeats_matches_individual_sources() {
    let order = [90, 999, 4, 90, 50, 30];
    let mut g = Sparse::new(&order);
    let mut reference = g.create_scores_vector();
    for k in 0..=order.len() {
        if k > 0 {
            brandes_iter_hash_out(&g, NodeId::from(order[k - 1]), &mut reference).unwrap();
        }
        g.reads.set(0);
        let got = brandes_bc(&mut g, Some(k)).unwrap();
        assert_eq!(g.reads.get(), if k == 0 { 0 } else { IDS.len() });
        assert_eq!(values(&got), values(&reference), "prefix {k}");
        let mapped = brandes_bc_hash_out(&g, Some(k)).unwrap();
        assert_eq!(values(&mapped), values(&reference), "mapped prefix {k}");
    }
}

#[test]
fn sparse_batch_adds_to_existing_scores_in_requested_order() {
    // At vertex 30, sources 90 and 4 contribute 1 and 1.5 respectively.
    // At 2^53 the spacing is 2. Sorting or summing before adding the seed
    // changes at least one of these round-to-nearest-even results.
    let seed = (1_u64 << 53) as f64;
    for (order, increment) in [([90, 4], 2.0), ([4, 90], 4.0), ([90, 90], 0.0)] {
        let mut g = Sparse::new(&order);
        g.initial = seed;
        let scores = brandes_bc(&mut g, Some(2)).unwrap();
        assert_eq!(scores.score_for_node(NodeId::from(30)), seed + increment);
    }
}

#[test]
fn invalid_late_source_is_rejected_before_neighbor_access() {
    let mut g = Sparse::new(&[90, 2]);
    assert!(matches!(
        brandes_bc(&mut g, Some(2)),
        Err(BetweennessCentralityError::NoKey { key: 2 })
    ));
    assert_eq!(g.reads.get(), 0);
}
