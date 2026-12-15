// ---------------- [ File: icentral-graph/src/init_internals.rs ]
crate::ix!();

impl<GH> Graph<GH> {
    // InitWithSize is infallible. Share the state reset with InitInternals
    // without manufacturing a Result that a size-only caller cannot return.
    pub(crate) fn reset_traversal_state(&mut self, markers: VisitMarkers) {
        self.visit_markers = markers;
        self.bc_computed = false;
        self.muc_index_current = false;
    }
}

impl<GH> InitInternals for Graph<GH> {
    type Error = BetweennessCentralityError;

    fn init_internals(&mut self) -> Result<(), Self::Error> {
        let name = format!("{}.visit_markers", self.name());
        let ids = self.mapped_nodes();
        let markers = if ids.iter().all(|id| id.val() < ids.len()) {
            VisitMarkers::new(ids.len(), &name)
        } else {
            VisitMarkers::new_from_nodes(ids, &name)
        };
        self.reset_traversal_state(markers);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resetting_preserves_sparse_ids_and_resizing_clears_old_state() {
        let mut graph = Graph::<()>::empty("reused");
        let [a, b] = [11, 29].map(NodeId::from);
        graph.insert_edge(&Edge::new(a, b)).unwrap();
        graph.init_internals().unwrap();
        assert!(graph.visit_markers.unvisited(a) && graph.visit_markers.unvisited(b));
        graph.visit_markers.visit(a);
        graph.bc_computed = true;
        graph.muc_index_current = true;
        graph.init_size(3);
        assert_eq!(graph.visit_markers.len(), 3);
        assert!((0..3).all(|i| graph.visit_markers.unvisited(NodeId::from(i))));
        assert_eq!(graph.num_edges(), 0);
        assert!(!graph.bc_computed && !graph.muc_index_current);
    }
}
