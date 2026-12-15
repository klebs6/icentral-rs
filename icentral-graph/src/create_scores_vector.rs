// ---------------- [ File: icentral-graph/src/create_scores_vector.rs ]
crate::ix!();

impl<GH> CreateScoresVector for Graph<GH> {

    fn create_scores_vector(&self) -> BetweennessScores
    {
        debug!("in {}, creating scores vector", self.name());

        let name = name![self.name(), "create_scores_vector::scores"];

        let nodes = self.nodes_map.mapped_nodes();
        if nodes.iter().all(|node| node.val() < nodes.len()) {
            BetweennessScores::new(nodes.len(), name)
        } else {
            BetweennessScores::new_from_nodeids(nodes, name)
        }
    }
}
