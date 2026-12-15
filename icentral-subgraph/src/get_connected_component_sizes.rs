// ---------------- [ File: icentral-subgraph/src/get_connected_component_sizes.rs ]
crate::ix!();

impl GetConnectedComponentSizes for SubGraph {

    /**
      | the vector @out_vec will have sizes
      | of the connected components in the graph
      |
      */
    fn conn_comp_sizes(&self) 
    -> Result<Vec<i32>,BetweennessCentralityError>
    {
        let mut out_vec = vec![];

        let mut visit_markers = VisitMarkers::new(
            self.nodes_map.len(), 
            "conn_comp_sizes.visit_markers"
        );

        for node in NodeIdRange::new(0, self.num_nodes()) {
            if visit_markers.unvisited(node) {
                visit_markers.visit(node);
                out_vec.push(1);
                self.do_bfs_from_source_count_vertices_and_mark_visited(
                    node,
                    &mut visit_markers,
                    &mut out_vec,
                )?;
            }
        }

        Ok(out_vec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_each_connected_component_once() {
        let mut graph = SubGraph::empty("five vertices");
        graph.nodes_map_reinit(5);
        for (left, right) in [(0, 1), (3, 4)] {
            let edge = Edge::new(NodeId::from(left), NodeId::from(right));
            graph.insert_edge(&edge).unwrap();
        }

        assert_eq!(graph.conn_comp_sizes().unwrap(), vec![2, 1, 2]);
    }
}
