// ---------------- [ File: icentral-workspace-map/src/workspace_map.rs ]
crate::ix!();

#[derive(Clone,Debug)]
pub struct WorkspaceMap {
    name: String,
    data: MaybeIndexedMap<ICentralWorkspace>,
}

impl Default for WorkspaceMap {

    fn default() -> Self {
        Self::empty_indexed("default_workspace_map")
    }
}

impl WorkspaceMap {

    pub fn empty_indexed(name: &str) -> Self {

        Self {
            name: name.to_owned(),
            data: MaybeIndexedMap::empty_indexed()
        }
    }

    pub fn empty_mapped(name: &str) -> Self {

        Self {
            name: name.to_owned(),
            data: MaybeIndexedMap::empty_mapped()
        }
    }

    pub fn new(graph_len: usize, name: &str) -> Self {
        let workspaces = (0..graph_len).map(|idx| {
            let name = format!("{name}::source_{idx}");
            ICentralWorkspace::new_init_all(graph_len, &name)
        });

        Self { 
            name: name.to_owned(),
            data: MaybeIndexedMap::Indexed(workspaces.collect()),
        }
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn has_workspace(&self, node: NodeId) -> bool {
        self.data.contains(node)
    }

    pub fn workspace_ref(&self, node: NodeId)
    -> &ICentralWorkspace 
    {
        &self.data[node]
    }

    pub fn workspace_mut(&mut self, node: NodeId)
    -> &mut ICentralWorkspace 
    {
        &mut self.data[node]
    }

    pub fn set_workspace_for_node(&mut self, node: NodeId, val: ICentralWorkspace) {
        self.data.set(node, val);
    }

    pub fn bbfs(&mut self, 
        config:    Option<BBFSConfig>, 
        component: &Component)
    {
        self.try_bbfs(config, component).expect("workspace forward traversal failed");
    }

    pub fn try_bbfs(&mut self, config: Option<BBFSConfig>, component: &Component)
        -> Result<(), BetweennessCentralityError>
    {
        debug!("running forward traversals for {} sources in {}", self.len(), self.name);
        for node in self.data.nodeid_range() {
            let workspace = self.workspace_mut(node);
            workspace.init_all(component.num_nodes());
            workspace.init_new(component.num_nodes());
            bbfs(source_config(config.as_ref()), workspace, component, node)?;
        }
        Ok(())
    }

    /// this could possibly be parallelized in the
    /// future
    ///
    pub fn bbfs_rbfs(&mut self, 
        scores:    &mut BetweennessScores,
        config:    Option<BBFSConfig>, 
        component: &mut Component)
    {
        self.try_bbfs_rbfs(scores, config, component).expect("workspace reverse traversal failed");
    }

    pub fn try_bbfs_rbfs(
        &mut self,
        scores: &mut BetweennessScores,
        config: Option<BBFSConfig>,
        component: &mut Component,
    ) -> Result<(), BetweennessCentralityError> {
        self.try_bbfs(config, component)?;
        for node in self.data.nodeid_range() {
            rbfs(
                scores,
                component,
                node,
                self.workspace_mut(node),
                Some(RbfsOperation::Addition),
            )?;
        }
        Ok(())
    }
}

fn source_config(config: Option<&BBFSConfig>) -> Option<BBFSConfig> {
    config.filter(|config| config.handle_new_sigmas())
        .map(|config| BBFSConfig::new_rbfs_d1(config.edge()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use icentral_edge::Edge;
    use icentral_edges::InsertEdge;
    use icentral_graph_hash::GraphHash;
    use renew_traits::CreateNamedEmpty;

    #[test]
    fn dense_workspaces_reuse_forward_traversal_and_accumulate_scores() {
        let mut graph = GraphHash::empty("path");
        graph.insert_edge(&Edge::new_with_ids(0, 1)).unwrap();
        graph.insert_edge(&Edge::new_with_ids(1, 2)).unwrap();
        let mut component = Component::new_from_graph_ref(&graph, "path");
        let mut workspaces = WorkspaceMap::new(3, "test");
        let middle = NodeId::from(1);

        assert!(workspaces.has_workspace(middle));
        for _ in 0..2 {
            workspaces.try_bbfs(None, &component).unwrap();
            assert_eq!(workspaces.workspace_ref(middle).stack_len(), 3);
            assert_eq!(workspaces.workspace_ref(middle).distance(NodeId::from(0)), 1.0);
        }
        let mut scores = BetweennessScores::new(3, "test");
        workspaces.try_bbfs_rbfs(&mut scores, None, &mut component).unwrap();
        assert_eq!([0, 1, 2].map(|v| scores.score_for_node(NodeId::from(v))), [0.0, 1.0, 0.0]);
    }
}
