// ---------------- [ File: icentral-graph/src/build_graph_hash_mapping_for_conn_vertex.rs ]
crate::ix!();

impl<GH> BuildGraphHashMappingForConnVertex<GH> for Graph<GH> 
where GH: InsertNode + InsertEdge + CreateNamedEmpty
{
    fn build_graphhash_mapping_for_conn_vertex_step(
        &self, 
        gh:         &mut GH,
        bfs_source: NodeId,
        conn_vert:  NodeId,
        _item:      (NodeId, &Vec<NodeId>),
        _muc_id:    MinimumUnionCycleId,
    ) -> Result<(), BetweennessCentralityError> {
        let mut visited = HashSet::from([bfs_source, conn_vert]);
        let mut pending = vec![bfs_source];
        gh.insert_node(bfs_source);
        while let Some(node) = pending.pop() {
            for neighbor in self.neighbors(node) {
                if visited.insert(neighbor) {
                    gh.insert_edge(&Edge::new(node, neighbor))?;
                    pending.push(neighbor);
                }
            }
        }
        Ok(())
    }

    fn build_graphhash_mapping_for_conn_vertex(
        &self, 
        item:   (NodeId, &Vec<NodeId>),
        muc_id: MinimumUnionCycleId) 
    -> Result<(NodeId, Arc<GH>),BetweennessCentralityError> 
    {
        let conn_vert: NodeId = item.0;

        let gh_name = name![
            self.name(), 
            "build_graphhash_mapping_for_conn_vertex::gh"
        ];

        let mut gh: GH = GH::empty(gh_name);

        for &bfs_source in item.1.iter() {

            self.build_graphhash_mapping_for_conn_vertex_step(
                &mut gh, 
                bfs_source,
                conn_vert,
                item, 
                muc_id
            )?;
        }

        Ok((conn_vert,Arc::new(gh)))
    }
}

