// ---------------- [ File: icentral-largest-bcc/src/lbcc.rs ]
crate::ix!();

pub struct LargestBiconnectedComponents<'g,'v,GH> 
where GH: BccGraphHashInterface
{
    graph: &'g Graph<GH>,

    bcc_vec: &'v [GH],

    /// index of the lbcc, # of nodes
    lbcc_i: usize,

    /// index of the lbcc, # of edges
    lbcc_j: usize,

    /// highest # of nodes
    lbcc_n: usize,

    /// highest # of edges
    lbcc_m: usize,
}

impl<'g,'v,GH> fmt::Debug for LargestBiconnectedComponents<'g,'v,GH> 
where GH: BccGraphHashInterface
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        let mut builder = f.debug_struct("LargestBiconnectedComponents");

        if self.lbcc_i != self.lbcc_j {
            builder.field("warning", &"different blocks maximize node count and edge count");
        }

        builder.field("num_nodes", &self.num_nodes());
        builder.field("num_edges", &self.num_edges());
        builder.field("max_block_edges", &self.lbcc_m);
        builder.field("frac_nodes", &self.frac_nodes());
        builder.field("frac_edges", &self.frac_edges());

        builder.finish()
    }
}

impl<'g,'v,GH> NumNodes for LargestBiconnectedComponents<'g,'v,GH> 
where GH: BccGraphHashInterface
{
    fn num_nodes(&self) -> usize {
        self.lbcc_n
    }
}

impl<'g,'v,GH> NumEdges for LargestBiconnectedComponents<'g,'v,GH> 
where GH: BccGraphHashInterface
{

    fn num_edges(&self) -> usize {
        self.bcc_vec.get(self.lbcc_i).map_or(0, NumEdges::num_edges)
    }
}

impl<'g,'v,GH> LargestBiconnectedComponents<'g,'v,GH> 
where GH: BccGraphHashInterface
{
    pub fn new(bcc_vec: &'v [GH], graph: &'g Graph<GH>) -> Self {

        let mut lbcc_i: usize = 0; // index of the lbcc, # of nodes
        let mut lbcc_j: usize = 0; // index of the lbcc, # of edges
        let mut lbcc_n: usize = 0; // highest # of nodes
        let mut lbcc_m: usize = 0; // highest # of edges

        for (index, block) in bcc_vec.iter().enumerate() {
            if block.num_nodes() > lbcc_n {
                lbcc_n = block.num_nodes();
                lbcc_i = index;
            }
            if block.num_edges() > lbcc_m {
                lbcc_m = block.num_edges();
                lbcc_j = index;
            }
        }

        Self {
            graph,
            bcc_vec,
            lbcc_i,
            lbcc_j,
            lbcc_n,
            lbcc_m,
        }
    }

    pub fn frac_nodes(&self) -> f64 {
        fraction(self.num_nodes(), self.graph.num_nodes())
    }

    pub fn frac_edges(&self) -> f64 {
        fraction(self.num_edges(), self.graph.num_edges())
    }
}

fn fraction(count: usize, total: usize) -> f64 {
    if total == 0 { 0.0 } else { count as f64 / total as f64 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use renew_traits::{CreateNamedEmpty, InitWithSize};

    #[test]
    fn edge_fraction_uses_the_block_with_the_most_vertices() {
        let mut graph = Graph::<GraphHash>::empty("five-cycle and four-clique sharing vertex zero");
        graph.init_size(8);
        for (u, v) in [
            (0, 1), (1, 2), (2, 3), (3, 4), (4, 0),
            (0, 5), (0, 6), (0, 7), (5, 6), (5, 7), (6, 7),
        ] {
            graph.connect_nodeids(NodeId::from(u), NodeId::from(v)).unwrap();
        }
        let mut blocks = Vec::<GraphHash>::new();
        graph.find_bicon_component(&mut blocks);
        let summary = LargestBiconnectedComponents::new(&blocks, &graph);
        assert_eq!((summary.num_nodes(), summary.num_edges()), (5, 5));
        assert_eq!(summary.lbcc_m, 6);
        assert_eq!(summary.frac_edges(), 5.0 / 11.0);
    }

    #[test]
    fn empty_and_single_block_have_defined_fractions() {
        let mut graph = Graph::<GraphHash>::empty("empty");
        let summary = LargestBiconnectedComponents::new(&[], &graph);
        assert_eq!((summary.frac_nodes(), summary.frac_edges()), (0.0, 0.0));

        graph.init_size(3);
        for (u, v) in [(0, 1), (1, 2), (2, 0)] {
            graph.connect_nodeids(NodeId::from(u), NodeId::from(v)).unwrap();
        }
        let mut blocks = Vec::<GraphHash>::new();
        graph.find_bicon_component(&mut blocks);
        assert_eq!(blocks.len(), 1);
        let summary = LargestBiconnectedComponents::new(&blocks, &graph);
        assert_eq!((summary.num_nodes(), summary.num_edges()), (3, 3));
        assert_eq!((summary.frac_nodes(), summary.frac_edges()), (1.0, 1.0));
    }
}

/**
  | finds the fraction of nodes and edges
  | in the largest bcc, largest bcc in terms
  | of number of nodes
  |
  */
pub fn lbcc_stat<GH>(graph: &mut Graph<GH>) 
-> Result<(),BetweennessCentralityError>  
where GH: BccGraphHashInterface 
{
    graph.print_header();

    let mut bcc_vec: Vec<GH> = vec![];

    graph.find_bicon_component(&mut bcc_vec);

    let stat = LargestBiconnectedComponents::new(&bcc_vec,&graph);

    debug!("{:#?}", stat);

    Ok(())
}
