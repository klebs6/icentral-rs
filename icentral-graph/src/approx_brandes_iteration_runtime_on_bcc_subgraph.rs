// ---------------- [ File: icentral-graph/src/approx_brandes_iteration_runtime_on_bcc_subgraph.rs ]
crate::ix!();

impl<GH> ApproxBrandesIterationRuntimeOnBccSubgraph for Graph<GH>
where
    GH: CreateNamedEmpty
        + DebugIterationStep
        + FindPruningCounts
        + GetEdges
        + GetNeighborsForNode
        + GetNodeIdRange
        + GetSigmaValueForNode
        + HasEdge
        + InitDebugIteration
        + InsertEdge
        + MappedNodes
        + NumEdges
        + NumNodes
        + PairDependencyForNode
        + ParentsForNode
        + RemoveEdge
        + BccGraphHashInterface,
{
    /**
    | approximates the runtime of Brandes
    | iteration on a bcc subgraph by doing
    | @num_iter iteration and taking the average
    | if @num_iter is -1 the number of iteration
    | is just going to be the number of nodes in
    | the graph
    |
    */
    fn approx_bcc_iter_tm(
        &mut self,
        src: NodeId,
        dst: NodeId,
        avg_iter_time: &mut Duration,
        num_iter: Option<usize>,
    ) -> Result<(), BetweennessCentralityError> {
        let bcc_name = name![self.name(), "approx_bcc_iter_tm::bcc"];
        let mut bcc = BiconnectedComponentsScratch::empty(bcc_name);
        self.find_edge_bcc_with_scratch(&mut bcc, &Edge::new(src, dst))?;

        let block_size = bcc.bcc_subgraph_num_nodes();
        let num_iter = num_iter.unwrap_or(block_size).min(block_size);
        if num_iter == 0 {
            *avg_iter_time = Duration::ZERO;
            return Ok(());
        }
        let mut scores = BetweennessScores::new_from_nodeids(
            bcc.bcc_subgraph_mapped_nodes(),
            "BCC timing scores",
        );
        let start = std::time::Instant::now();
        bcc.compute_bc(&mut scores, Some(num_iter))?;
        *avg_iter_time = start.elapsed().div_f64(num_iter as f64);

        Ok(())
    }
}
