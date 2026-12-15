// ---------------- [ File: icentral-subgraph/src/update_with_src_dst.rs ]
crate::ix!();

impl UpdateWithSrcDst for SubGraph {

    fn update(&mut self, src: NodeId, dst: NodeId)
    {
        self.enqueue(dst);

        self.set_distance_one_step_away(dst,src);

        // Every shortest path to src contributes a new path through this edge.
        self.inc_path_counts_set_path_count_for_node(dst, self.path_count_for_node(src));
        self.visit(dst);
    }
}
