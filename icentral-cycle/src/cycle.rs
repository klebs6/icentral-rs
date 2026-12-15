// ---------------- [ File: icentral-cycle/src/cycle.rs ]
crate::ix!();

/*
 | But in the last days it shall come to pass, that
 | the mountain of the house of the LORD shall be
 | established in the top of the mountains, and it
 | shall be exalted above the hills; and people shall
 | flow unto it.
 |
 | And many nations shall come, and say, Come, and
 | let us go up to the mountain of the LORD, and to
 | the house of the God of Jacob; and he will teach
 | us of his ways, and we will walk in his paths: for
 | the law shall go forth of Zion, and the word of
 | the LORD from Jerusalem.
 |
 | And he shall judge among many people, and rebuke
 | strong nations afar off; and they shall beat their
 | swords into plowshares, and their spears into
 | pruninghooks: nation shall not lift up a sword
 | against nation, neither shall they learn war any
 | more.
 |
 | But they shall sit every man under his vine and
 | under his fig tree; and none shall make them
 | afraid: for the mouth of the LORD of hosts hath
 | spoken it.
 |
 | For all people will walk every one in the name of
 | his god, and we will walk in the name of the LORD
 | our God for ever and ever.
 |
 | -Micah, Ch. 4
 */
#[derive(Clone,Debug)]
pub struct Cycle {
    edges: Vec<Edge>,
}

impl Cycle {
    /// Stores the edges in the order supplied by a cycle enumeration.
    pub fn from_edges(edges: Vec<Edge>) -> Self {
        Self { edges }
    }

    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }
}

impl NumEdges for Cycle {

    fn num_edges(&self) -> usize {
        self.edges.len()
    }
}

impl std::ops::Index<usize> for Cycle {

    type Output = Edge;

    fn index(&self, idx: usize) -> &Self::Output {
        &self.edges[idx]
    }
}

/**
  | minimum cycle basis for a graph is a set
  | of cycles the representation is a vector
  | of edge lists
  |
  */
#[derive(Debug)]
pub struct MinimumCycleBasis {
    cycle_vec: Vec<Cycle>,
}

impl CreateEmpty for MinimumCycleBasis {

    fn empty() -> Self {
        Self {
            cycle_vec: vec![]
        }
    }
}

impl MinimumCycleBasis {

    pub fn from_cycles(cycle_vec: Vec<Cycle>) -> Self {
        Self { cycle_vec }
    }

    pub fn cycles(&self) -> &Vec<Cycle> {
        &self.cycle_vec
    }

    pub fn num_cycles(&self) -> usize {
        self.cycle_vec.len()
    }

    pub fn cycle(&self, idx: NodeId) -> &Cycle {
        &self.cycle_vec[idx.val()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basis_preserves_reported_cycles_and_edge_order() {
        let triangle = vec![
            Edge::new_with_ids(2, 5),
            Edge::new_with_ids(5, 9),
            Edge::new_with_ids(9, 2),
        ];
        let basis = MinimumCycleBasis::from_cycles(vec![Cycle::from_edges(triangle.clone())]);
        assert_eq!(basis.num_cycles(), 1);
        assert_eq!(basis.cycle(NodeId::from(0)).edges(), triangle);
        assert_eq!(basis.cycles()[0].num_edges(), 3);
        assert_eq!(basis.cycles()[0][1], triangle[1]);
        assert_eq!(MinimumCycleBasis::empty().num_cycles(), 0);
    }
}
