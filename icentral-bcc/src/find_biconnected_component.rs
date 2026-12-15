// ---------------- [ File: icentral-bcc/src/find_biconnected_component.rs ]
crate::ix!();

pub trait FindBiconnectedComponent {

    /// Enumerate edge blocks of a graph with node IDs in `0..num_nodes()`.
    fn find_bicon_component<GH: BccGraphHashInterface>(&mut self, out_vec: &mut Vec<GH>);
}

impl<T> FindBiconnectedComponent for T 
where T: Sized + NumNodes + Named + GetNeighborsForNode
{
    fn find_bicon_component<GH: BccGraphHashInterface>(&mut self, out_vec: &mut Vec<GH>) {
        let mut blocks = Vec::new();
        let mut result = Ok(());
        crate::bcc_dfs_visitor::walk_edge_blocks(self, NodeIdRange::new(0, self.num_nodes()), None, |edges| {
            let mut block = GH::empty("bcc");
            for edge in edges {
                if let Err(error) = block.insert_edge(edge) {
                    result = Err(error);
                    return true;
                }
            }
            blocks.push(block);
            false
        });
        match result {
            Ok(()) => out_vec.extend(blocks),
            Err(error) => error!("could not construct biconnected components: {error:?}"),
        }
    }
}
