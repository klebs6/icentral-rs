// ---------------- [ File: icentral-mock/src/mock_data.rs ]
crate::ix!();

#[derive(Debug)]
pub enum GraphMock {
    PaperZero,
    Paper,
    Basic,
}

const PAPER_ZERO_EDGES: &[(usize, usize)] = &[
    (0, 1),
    (0, 3),
    (1, 2),
    (2, 3),
    (2, 4),
    (2, 7),
    (3, 5),
    (5, 6),
];

const PAPER_EDGES: &[(usize, usize)] = &[
    (0, 0),
    (1, 2),
    (1, 4),
    (2, 3),
    (3, 4),
    (3, 5),
    (3, 8),
    (4, 6),
    (6, 7),
];

const BASIC_EDGES: &[(usize, usize)] = &[
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 0),
    (0, 4),
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 8),
    (8, 4),
    (5, 9),
    (9, 8),
    (3, 10),
    (10, 11),
    (11, 12),
    (12, 13),
    (13, 14),
    (14, 15),
    (15, 10),
    (2, 16),
    (16, 17),
    (17, 18),
    (2, 19),
];

pub fn paper_edges_for_dachshund() -> Vec<(usize, usize)> {
    PAPER_ZERO_EDGES.to_vec()
}

impl Named for GraphMock {
    fn name(&self) -> Cow<'_, str> {
        match self {
            Self::PaperZero => "paper-zero",
            Self::Paper => "paper",
            Self::Basic => "basic",
        }
        .into()
    }
}

impl GraphMock {
    /// Return the number of vertices and the edges of the fixture.
    pub fn nodes_and_edges(&self) -> (usize, &'static [(usize, usize)]) {
        match self {
            Self::PaperZero => (8, PAPER_ZERO_EDGES),
            Self::Paper => (9, PAPER_EDGES),
            Self::Basic => (20, BASIC_EDGES),
        }
    }

    /// Fill a graph with the fixture, returning the first rejected edge's error.
    /// Earlier successful insertions are retained if an insertion fails.
    pub fn fill<G: ConnectNodeIds + InitWithSize>(
        &self,
        graph: &mut G,
    ) -> Result<(), BetweennessCentralityError> {
        debug!("filling graph from GraphMock::{self:?}");
        let (num_nodes, edges) = self.nodes_and_edges();
        graph.init_size(num_nodes);
        for &(src, dst) in edges {
            graph.connect_nodeids(NodeId::from(src), NodeId::from(dst))?;
        }
        Ok(())
    }
}
