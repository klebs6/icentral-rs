// ---------------- [ File: icentral-label-map/src/label_map.rs ]
crate::ix!();

#[derive(Debug)]
pub struct LabelMap {

    name:   String,

    /**
      | maps original node id to id in the the
      | subgraph maps internal labels to original
      |
      */
    in_out: Vec<NodeId>,

    /**
      | original labels to internal
      |
      */
    out_in: HashMap<NodeId,NodeId>,
}

impl Clear for LabelMap {

    fn clear(&mut self) {

        debug!("clearing LabelMap of len: {}", self.len());

        self.in_out.clear();
        self.out_in.clear();
    }
}

impl CreateNamedEmpty for LabelMap {

    fn empty(name: &str) -> Self {

        debug!("creating new empty LabelMap named {}", name);

        Self {
            name:   name.to_owned(),
            in_out: vec![],
            out_in: HashMap::new(),
        }
    }
}

impl LabelMap {

    pub fn new_with_len(len: usize, name: &str) -> Self {
        Self::from_nodes(NodeIdRange::new(0, len).into_iter().collect(), name)
    }

    pub fn from_nodes(mut nodes: Vec<NodeId>, name: &str) -> Self {
        nodes.sort_unstable();
        nodes.dedup();
        let out_in = nodes.iter().copied().enumerate()
            .map(|(local, original)| (original, NodeId::from(local)))
            .collect();
        Self { name: name.to_owned(), in_out: nodes, out_in }
    }

    pub fn len(&self) -> usize {

        assert!(self.in_out.len() == self.out_in.len());

        self.in_out.len()
    }

    pub fn inout(&self, node: NodeId) -> NodeId {
        self.in_out[node.val()]
    }

    pub fn outin(&self, node: NodeId) -> NodeId {
        self.out_in[&node]
    }

    pub fn mapped_edge(&self, theirs: &Edge) -> Edge {

        let src: NodeId = self.out_in[&theirs.src];
        let dst: NodeId = self.out_in[&theirs.dst];

        let mine = Edge::new(src, dst);

        debug!("remapping edge {} into map: {}", theirs, mine);

        mine
    }

    pub fn projected_edge(&self, mine: &Edge) -> Edge {

        let their_src = self.inout(mine.src);
        let their_dst = self.inout(mine.dst);

        let theirs = Edge::new(their_src, their_dst);

        debug!("projecting edge {} into their space: {}", mine, theirs);

        theirs
    }

    pub fn insert_outin(&mut self, src: NodeId, dst: NodeId) {
        self.out_in.insert(src,dst);
    }

    pub fn resize_inout(&mut self, len: usize, default: NodeId) {

        debug!("resizing LabelMap {} to len {}", self.name, len);

        self.in_out.resize(len,default);
    }

    pub fn new_from_graph_ref<GH: NumNodes + MappedNodes>(
        gh:   &GH, 
        name: &str

    ) -> Self {

        Self::from_nodes(gh.mapped_nodes(), name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dense_labels_are_stable_and_project_edges_back() {
        let [a, b, c] = [5, 17, 120].map(NodeId::from);
        let labels = LabelMap::from_nodes(vec![c, b, a, c], "sparse labels");
        assert_eq!(labels.len(), 3);
        for (local, original) in [a, b, c].into_iter().enumerate() {
            assert_eq!(labels.outin(original), NodeId::from(local));
            assert_eq!(labels.inout(NodeId::from(local)), original);
        }
        let edge = Edge::new(c, b);
        assert_eq!(labels.mapped_edge(&edge), Edge::new_with_ids(2, 1));
        assert_eq!(labels.projected_edge(&labels.mapped_edge(&edge)), edge);
    }
}
