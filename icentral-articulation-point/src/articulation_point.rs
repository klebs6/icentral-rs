// ---------------- [ File: icentral-articulation-point/src/articulation_point.rs ]
crate::ix!();

pub trait FindArticulationPoints {

    /// Append each cut vertex once, in node-ID order, for a graph with dense IDs.
    fn find_articulation_points(&self, out_vec: &mut Vec<NodeId>);

    fn articulation_point_dfs_visitor<'a>(
        &self, 
        u:                      NodeId,
        ctx:                    &mut ArticulationPointFinderContext<'a>,
        articulation_point_vec: &mut Vec<NodeId>) 
    -> Result<(),BetweennessCentralityError>;

    fn articulation_point_dfs_visitor_step_tree_edge<'a>(
        &self, 
        v:                      NodeId,
        u:                      NodeId,
        ctx:                    &mut ArticulationPointFinderContext<'a>,
        articulation_point_vec: &mut Vec<NodeId>,
        tree_edge_cnt:          &mut i32) 
    -> Result<(),BetweennessCentralityError>;
}

impl<G> FindArticulationPoints for G 

where G
: NumNodes
+ GetNeighborsForNode
+ Named
{
    fn find_articulation_points(&self, out_vec: &mut Vec<NodeId>) {
        struct Frame {
            vertex: NodeId,
            discovery: usize,
            low: usize,
            children: usize,
            parent: Option<NodeId>,
            neighbors: std::vec::IntoIter<NodeId>,
        }

        let node_count = self.num_nodes();
        let mut discovery = vec![usize::MAX; node_count];
        let mut cut_vertices = vec![false; node_count];
        let mut stack: Vec<Frame> = Vec::new();
        let mut next_time = 0;
        for root in NodeIdRange::new(0, node_count) {
            if discovery[root.val()] != usize::MAX {
                continue;
            }

            discovery[root.val()] = next_time;
            stack.push(Frame {
                vertex: root,
                discovery: next_time,
                low: next_time,
                children: 0,
                parent: None,
                neighbors: self.neighbors(root).into_iter(),
            });
            next_time += 1;

            while let Some(frame) = stack.last_mut() {
                if let Some(neighbor) = frame.neighbors.next() {
                    let neighbor_time = discovery[neighbor.val()];
                    if neighbor_time == usize::MAX {
                        frame.children += 1;
                        let parent = frame.vertex;
                        discovery[neighbor.val()] = next_time;
                        stack.push(Frame {
                            vertex: neighbor,
                            discovery: next_time,
                            low: next_time,
                            children: 0,
                            parent: Some(parent),
                            neighbors: self.neighbors(neighbor).into_iter(),
                        });
                        next_time += 1;
                    } else if frame.parent != Some(neighbor) {
                        frame.low = frame.low.min(neighbor_time);
                    }
                    continue;
                }

                let frame = stack.pop().expect("finished DFS frame");
                let parent_is_root = stack.len() == 1;
                if let Some(parent) = stack.last_mut() {
                    parent.low = parent.low.min(frame.low);
                    if !parent_is_root && frame.low >= parent.discovery {
                        cut_vertices[parent.vertex.val()] = true;
                    }
                } else if frame.children > 1 {
                    cut_vertices[frame.vertex.val()] = true;
                }
            }
        }
        out_vec.extend(
            cut_vertices
                .into_iter()
                .enumerate()
                .filter_map(|(node, is_cut)| is_cut.then(|| NodeId::from(node))),
        );
    }

    fn articulation_point_dfs_visitor<'a>(
        &self, 
        u:                      NodeId,
        ctx:                    &mut ArticulationPointFinderContext<'a>,
        articulation_point_vec: &mut Vec<NodeId>) 
    -> Result<(),BetweennessCentralityError>
    {
        ctx.color_vec.set_color_for_node_grey(u);

        debug!("stepping time {} by one", *ctx.time);

        *ctx.time += 1.0;

        ctx.distances.set_distance_for_node(u, *ctx.time);

        ctx.low_vec.set_distance_for_node(u, ctx.distances.distance(u));

        let mut tree_edge_cnt: i32 = 0;

        let nbr_vec = self.neighbors(u);

        for &v in nbr_vec.iter() {

            let neighbor_color = ctx.color_vec.color_for_node(v);

            //  (u, v) is a tree edge
            if neighbor_color == Color::None {

                debug!("processing uncolored neighbor v={} -- supposedly (u={},v={}) is a tree edge", v, u, v);

                self.articulation_point_dfs_visitor_step_tree_edge(
                    v, 
                    u, 
                    ctx,
                    articulation_point_vec, 
                    &mut tree_edge_cnt
                )?;

            } else {

                debug!("processing colored neighbor v={}, of color={} -- supposedly (u={},v={}) is a back edge", v, neighbor_color, u, v);

                ctx.articulation_point_dfs_visitor_step_back_edge(v, u)?;
            }
        }

        Ok(())
    }

    fn articulation_point_dfs_visitor_step_tree_edge<'a>(
        &self, 
        v:                      NodeId,
        u:                      NodeId,
        ctx:                    &mut ArticulationPointFinderContext<'a>,
        articulation_point_vec: &mut Vec<NodeId>,
        tree_edge_cnt:          &mut i32) 
    -> Result<(),BetweennessCentralityError>
    {
        debug!("articulation_point_dfs_visitor_step_tree_edge");

        ctx.pred_vec.set_predecessor_for_node(v, u);

        *tree_edge_cnt += 1;

        debug!("incremented tree_edge_cnt to {}", *tree_edge_cnt);

        self.articulation_point_dfs_visitor(
            v, 
            ctx,
            articulation_point_vec
        )?;

        ctx.low_vec.set_distance_for_node(
            u, 
            min(
                FloatOrd(ctx.low_vec.distance(u)),
                FloatOrd(ctx.low_vec.distance(v))
            ).0
        );

        // this is the root of the tree
        //
        if ctx.pred_vec.is_tree_root(u) {

            debug!("u={} is the root of the tree", u);

            // if v is u's second child
            // then u is art vertex
            //
            if *tree_edge_cnt == 2 {
                articulation_point_vec.push(u);
            }

        } else {

            debug!("u={} is not the root of the tree", u);

            if ctx.low_vec.distance(v) >= ctx.distances.distance(u)
                && !articulation_point_vec.contains(&u)
            {

                debug!("we have found an articulation point! the low_vec distance to v={} is greater than or equal to the low_vec distance to u={}", v, u);

                articulation_point_vec.push(u);
            }
        }

        Ok(())
    }
}
