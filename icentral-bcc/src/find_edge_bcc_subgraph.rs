// ---------------- [ File: icentral-bcc/src/find_edge_bcc_subgraph.rs ]
crate::ix!();

pub trait FindEdgeBccSubgraph {

    fn find_edge_bcc_subgraph<GH: BccGraphHashInterface>(
        &mut self, 
        bcc:  &mut GH,
        edge: &Edge
    ) -> Result<(),BetweennessCentralityError>;
}

impl<T> FindEdgeBccSubgraph for T 
where T: Sized + Named + NumNodes + GetNeighborsForNode
{
    /// Extract the edge block containing an existing undirected edge.
    fn find_edge_bcc_subgraph<GH: BccGraphHashInterface>(
        &mut self,
        bcc: &mut GH,
        edge: &Edge,
    ) -> Result<(), BetweennessCentralityError> {
        let mut result = Ok(());
        let found = crate::bcc_dfs_visitor::walk_edge_blocks(self, [edge.src], Some(*edge), |block| {
            if !block.iter().any(|candidate| candidate == edge || candidate.reversed() == *edge) {
                return false;
            }
            for member in block {
                if let Err(error) = bcc.insert_edge(member) {
                    result = Err(error);
                    break;
                }
            }
            true
        });
        if !found {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: format!("edge {edge:?} is absent from the graph"),
            });
        }
        result
    }
}
