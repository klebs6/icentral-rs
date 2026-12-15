use icentral_edge::Edge;
use icentral_label_map::LabelMap;
use icentral_nodeid::{MappedNodes, NodeId, NumNodes};

struct Sparse([usize; 3]);

impl MappedNodes for Sparse {
    fn mapped_nodes(&self) -> Vec<NodeId> {
        self.0.map(NodeId::from).to_vec()
    }
}

impl NumNodes for Sparse {
    fn num_nodes(&self) -> usize {
        self.0.len()
    }
}

#[test]
fn both_orientations_round_trip_independent_of_graph_iteration_order() {
    let graph = Sparse([98, 7, 501]);
    let labels = LabelMap::new_from_graph_ref(&graph, "labels");
    let permuted = LabelMap::new_from_graph_ref(&Sparse([501, 98, 7]), "permuted");
    for src in graph.0 {
        for dst in graph.0 {
            let edge = Edge::new_with_ids(src, dst);
            let mapped = labels.mapped_edge(&edge);
            assert_eq!(labels.projected_edge(&mapped), edge);
            assert_eq!(labels.mapped_edge(&edge.reversed()), mapped.reversed());
            assert_eq!(permuted.mapped_edge(&edge), mapped);
        }
    }
}
