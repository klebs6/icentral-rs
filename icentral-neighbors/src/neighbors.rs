// ---------------- [ File: icentral-neighbors/src/neighbors.rs ]
crate::ix!();

pub const ISOLATED: Vec<NodeId> = vec![];

pub type Neighbors = Vec<NodeId>;

pub trait GetNeighborsForNode {

    fn neighbors(&self, node: NodeId) -> Neighbors;
}

/// Put the destination first for a traversal that must examine its edge first.
pub fn move_destination_edge_to_front(
    nbrs_vec: &mut Vec<NodeId>, 
    dst:      NodeId) 
{
    if let Some(index) = nbrs_vec.iter().position(|&neighbor| neighbor == dst) {
        nbrs_vec.swap(0, index);
    }
}
