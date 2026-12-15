// ---------------- [ File: icentral-graph/src/find_all_muc_subgraphs.rs ]
crate::ix!();

impl<GH> Graph<GH>
where
    Self: FindMucSubgraphs,
{
    pub(crate) fn try_find_all_muc_subgraphs(&mut self) -> Result<(), BetweennessCentralityError> {
        for index in 0..self.mucs.len() {
            if let Err(error) = self.find_muc_subgraphs(mucid![index]) {
                self.muc_index_current = false;
                return Err(error);
            }
        }
        Ok(())
    }
}

impl<GH> FindAllMucSubgraphs for Graph<GH>
where
    Self: FindMucSubgraphs,
{
    fn find_all_muc_subgraphs(&mut self) {
        if let Err(error) = self.try_find_all_muc_subgraphs() {
            error!("could not prepare minimum-union-cycle attachments: {error:?}");
        }
    }
}
