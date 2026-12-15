// ---------------- [ File: icentral-bcc/src/bcc_dfs_visitor.rs ]
crate::ix!();

pub trait BccGraphHashInterface
: NumNodes 
+ NumEdges 
+ GetEdges 
+ InsertEdge 
+ CreateNamedEmpty
{ }

impl<T> BccGraphHashInterface for T
where T: NumNodes + NumEdges + GetEdges + InsertEdge + CreateNamedEmpty {}

struct Frame {
    vertex: NodeId,
    discovery: usize,
    low: usize,
    parent: Option<NodeId>,
    block_start: usize,
    neighbors: std::vec::IntoIter<NodeId>,
}

pub(crate) fn walk_edge_blocks<G, I, F>(
    graph: &G,
    roots: I,
    first_edge: Option<Edge>,
    mut visit: F,
) -> bool
where
    G: GetNeighborsForNode,
    I: IntoIterator<Item = NodeId>,
    F: FnMut(&[Edge]) -> bool,
{
    let mut discovered = HashMap::new();
    let mut stack: Vec<Frame> = Vec::new();
    let mut edges = Vec::new();
    for root in roots {
        if discovered.contains_key(&root) {
            continue;
        }

        let discovery = discovered.len();
        discovered.insert(root, discovery);
        let mut neighbors = graph.neighbors(root);
        if let Some(edge) = first_edge {
            if let Some(index) = neighbors.iter().position(|&v| v == edge.dst) {
                neighbors.swap(0, index);
            }
        }
        stack.push(Frame {
            vertex: root,
            discovery,
            low: discovery,
            parent: None,
            block_start: 0,
            neighbors: neighbors.into_iter(),
        });

        while let Some(frame) = stack.last_mut() {
            if let Some(next) = frame.neighbors.next() {
                let from = frame.vertex;
                if let Some(&discovery) = discovered.get(&next) {
                    if Some(next) != frame.parent && discovery < frame.discovery {
                        frame.low = frame.low.min(discovery);
                        edges.push(Edge::new(from, next));
                    }
                } else {
                    let block_start = edges.len();
                    edges.push(Edge::new(from, next));
                    let discovery = discovered.len();
                    discovered.insert(next, discovery);
                    stack.push(Frame {
                        vertex: next,
                        discovery,
                        low: discovery,
                        parent: Some(from),
                        block_start,
                        neighbors: graph.neighbors(next).into_iter(),
                    });
                }
                continue;
            }

            let child = stack.pop().expect("finished DFS frame");
            if let Some(parent) = stack.last_mut() {
                parent.low = parent.low.min(child.low);
                if child.low >= parent.discovery {
                    if visit(&edges[child.block_start..]) {
                        return true;
                    }
                    edges.truncate(child.block_start);
                }
            }
        }
    }
    false
}

/// Find bridges in the components reached from `roots` in a simple undirected graph.
/// Roots and neighbors may use arbitrary node IDs.
pub fn find_bridge_edges_from_roots<G, I>(graph: &G, roots: I) -> Vec<Edge>
where
    G: GetNeighborsForNode,
    I: IntoIterator<Item = NodeId>,
{
    let mut bridges = Vec::new();
    walk_edge_blocks(graph, roots, None, |block| {
        if let [edge] = block {
            bridges.push(*edge);
        }
        false
    });
    bridges
}

pub fn bcc_dfs_visitor<'a,G,GH>(
    graph:      &G, 
    u:          NodeId,
    ctx:        &mut BccDfsVisitorContext<'a>,
    bcc_vec:    &mut Vec<GH>

) -> Result<(),BetweennessCentralityError> 
where G: GetNeighborsForNode, GH: BccGraphHashInterface
{
    debug!("Graph::initiating bcc_dfs_visitor");

    // 1 means grey
    ctx.set_color_for_node_grey(u);
    ctx.step_time_and_update_distances_for_node(u);

    let nbr_vec = graph.neighbors(u);

    let mut tree_edge_cnt: i32 = 0;

    for i in 0..nbr_vec.len() {

        let v: NodeId = nbr_vec[i];

        //  (u, v) is a tree edge
        if ctx.color_for_node(v) == Color::None {

            bcc_dfs_visitor_step_tree_edge(
                graph,
                v,
                u,
                ctx,
                bcc_vec,
                &mut tree_edge_cnt
            )?;

        } else {

            ctx.bcc_dfs_visitor_step_colored(
                v,
                u,
            )?;
        }
    }

    Ok(())
}

fn bcc_dfs_visitor_step_tree_edge<'a,G,GH>(
    graph:         &G, 
    v:             NodeId,
    u:             NodeId,
    ctx:           &mut BccDfsVisitorContext<'a>,
    bcc_vec:       &mut Vec<GH>,
    tree_edge_cnt: &mut i32

) -> Result<(),BetweennessCentralityError> 
where G: GetNeighborsForNode, GH: BccGraphHashInterface
{
    ctx.edge_stack.push(Edge::new(u,v));

    ctx.pred_vec.set_predecessor_for_node(v, u);

    *tree_edge_cnt += 1;

    bcc_dfs_visitor(graph, v, ctx, bcc_vec)?;

    ctx.low_vec.set_distance_for_node(
        u, 
        min(
            FloatOrd(ctx.low_vec.distance(u)),
            FloatOrd(ctx.low_vec.distance(v))
        ).0
    );

    if ctx.low_vec.distance(v) >= ctx.distances.distance(u) {

        //  u is an articulation point, ready to output a bcc
        let last_edge = Edge::new(u,v);

        let mut bcc = GH::empty("bcc");

        loop {

            let e: Edge = ctx.edge_stack.pop().unwrap();

            bcc.insert_edge(&e)?;

            if e == last_edge {
                break;
            }
        }

        bcc_vec.push(bcc);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walker_separates_blocks_at_shared_vertices_and_handles_disconnected_roots() {
        let mut graph = NeighborsMap::new(8, "edge blocks");
        for (u, v) in [(0, 1), (1, 2), (2, 0), (2, 3), (3, 4), (4, 2), (4, 5), (6, 7)] {
            graph.add_edge(&Edge::new_with_ids(u, v));
        }
        let mut blocks = Vec::new();
        assert!(!walk_edge_blocks(&graph, NodeIdRange::new(0, 8), None, |block| {
            let mut members: Vec<_> = block.iter().map(|edge| {
                let (u, v) = (edge.src.val(), edge.dst.val());
                (u.min(v), u.max(v))
            }).collect();
            members.sort_unstable();
            blocks.push(members);
            false
        }));
        blocks.sort_unstable();
        assert_eq!(blocks, vec![
            vec![(0, 1), (0, 2), (1, 2)], vec![(2, 3), (2, 4), (3, 4)],
            vec![(4, 5)], vec![(6, 7)],
        ]);
    }
}
