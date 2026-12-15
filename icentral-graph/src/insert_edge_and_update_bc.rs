// ---------------- [ File: icentral-graph/src/insert_edge_and_update_bc.rs ]
crate::ix!();

impl<GH> InsertEdgeUpdateBc for Graph<GH>
where
    GH: GraphHashMucInterface
        + ResetWith<GH>
        + RemoveEdge
        + CreateNamedEmpty
        + FindSingleSourceShortestPaths
        + GetNodeIdRange
        + GetNeighborsForNode
        + ParentsForNode
        + InitDebugIteration
        + DebugIterationStep
        + FindPruningCounts
        + HasEdge
        + PathCountForNode
        + PairDependencyForNode
        + SetPairDependencyForNode
        + SetSigmaValueForNode
        + GetSigmaValueForNode
        + BccGraphHashInterface,
{
    // incremental bc with bcc stuff
    //
    fn insert_edge_update_bc_experimental(
        &mut self,
        edge: &Edge,
        bcc_stat: &mut BiconnectedComponentsStat,
        max_iter_d1: Option<usize>,
        max_iter_d2: Option<usize>,
    ) -> Result<(), BetweennessCentralityError> {
        if edge.src == edge.dst || self.has_edge(edge) || self.has_edge(&edge.reversed()) {
            return Err(BetweennessCentralityError::DataMismatch {
                msg: format!("expected a missing edge between distinct vertices: {edge}"),
            });
        }
        for node in [edge.src, edge.dst] {
            if !self.nodes_map.has_map_for_node(node) {
                return Err(BetweennessCentralityError::no_key(node.val()));
            }
        }

        let mut scores = if self.bc_computed {
            self.scores.clone()
        } else {
            brandes_bc_hash_out(self, None)?
        };
        let previously_computed = self.bc_computed;
        let mut stats = BiconnectedComponentsStat::default();
        self.insert_edge(edge)?;

        let measured = (|| {
            let mut bcc = BiconnectedComponentsDelta::empty("FUAD affected block");
            let started = std::time::Instant::now();
            self.find_edge_bcc_with_delta(&mut bcc, edge)?;
            stats.bcc_find_time = started.elapsed();
            stats.bcc_num_nodes = bcc.bcc_subgraph_num_nodes();
            stats.bcc_num_edges = bcc.bcc_subgraph_num_edges();

            let started = std::time::Instant::now();
            if max_iter_d1.is_some() || max_iter_d2.is_some() {
                bcc.compute_bc_maxiter_exp(
                    &mut scores,
                    edge.src,
                    edge.dst,
                    &mut stats,
                    max_iter_d1,
                    max_iter_d2,
                )?;
            } else {
                bcc.compute_bc_exp(&mut scores, edge.src, edge.dst, &mut stats, None, None)?;
            }
            stats.bc_update_time = started.elapsed();

            let (d0, d1, d2) = bcc.bcc_subgraph_find_pruning_counts_exp(edge.src, edge.dst)?;
            stats.tot_d0_iter = d0;
            stats.tot_d1_iter = d1;
            stats.tot_d2_iter = d2;
            Ok::<_, BetweennessCentralityError>(())
        })();
        if let Err(error) = measured {
            self.remove_edge(edge)?;
            self.bc_computed = previously_computed;
            return Err(error);
        }

        if max_iter_d1.is_none() && max_iter_d2.is_none() {
            self.scores = scores;
            self.bc_computed = true;
        } else {
            self.bc_computed = false;
        }
        *bcc_stat = stats;

        Ok(())
    }
}
