// ---------------- [ File: icentral-bridge-edges/src/bridge_edges.rs ]
crate::ix!();

pub trait FindBridgeEdges {

    fn find_bridge_edges<GH: BccGraphHashInterface>(&mut self) -> Vec<Edge>;
}

impl<G: FindBiconnectedComponent> 
FindBridgeEdges for G {

    fn find_bridge_edges<GH: BccGraphHashInterface>(&mut self) -> Vec<Edge> {
        let mut blocks = Vec::<GH>::new();
        self.find_bicon_component(&mut blocks);
        blocks
            .into_iter()
            .filter(|block| block.num_nodes() == 2 && block.num_edges() == 1)
            .filter_map(|block| block.edges().iter().next().copied())
            .collect()
    }
}
