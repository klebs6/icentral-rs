// ---------------- [ File: icentral-nodeid/src/range.rs ]
crate::ix!();

pub struct NodeIdRange {
    start: usize,
    len:   usize,
}

impl NodeIdRange {

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn range(&self) -> std::ops::Range<NodeId> {
        std::ops::Range {
            start: nodeid![self.start],
            end:   nodeid![self.start + self.len]
        }
    }
}

impl IntoIterator for NodeIdRange {

    type Item     = NodeId;
    type IntoIter = std::iter::Map<std::ops::Range<usize>, fn(usize) -> NodeId>;

    fn into_iter(self) -> Self::IntoIter {

        (self.start..self.start + self.len).map(NodeId::from)
    }
}

impl NodeIdRange {

    pub fn new(start: usize, len: usize) -> Self {
        Self {
            start,
            len,
        }
    }
}
