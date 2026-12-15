use std::borrow::Cow;

use icentral_articulation_point::FindArticulationPoints;
use icentral_neighbors::{GetNeighborsForNode, Neighbors};
use icentral_nodeid::{NodeId, NumNodes};
use named_item::Named;

struct Adjacent(Vec<Neighbors>);

impl NumNodes for Adjacent {
    fn num_nodes(&self) -> usize {
        self.0.len()
    }
}

impl GetNeighborsForNode for Adjacent {
    fn neighbors(&self, node: NodeId) -> Neighbors {
        self.0[node.val()].clone()
    }
}

impl Named for Adjacent {
    fn name(&self) -> Cow<'_, str> {
        "adjacency fixture".into()
    }
}

fn component_count(graph: &Adjacent, excluded: Option<usize>) -> usize {
    let mut seen = vec![false; graph.num_nodes()];
    if let Some(node) = excluded {
        seen[node] = true;
    }
    let mut pending = Vec::new();
    let mut components = 0;
    for root in 0..graph.num_nodes() {
        if seen[root] {
            continue;
        }
        components += 1;
        pending.push(root);
        seen[root] = true;
        while let Some(node) = pending.pop() {
            for adjacent in &graph.0[node] {
                if !seen[adjacent.val()] {
                    seen[adjacent.val()] = true;
                    pending.push(adjacent.val());
                }
            }
        }
    }
    components
}

#[test]
fn agrees_with_vertex_removal_on_every_five_vertex_graph() {
    const N: usize = 5;
    let possible_edges: Vec<_> = (0..N)
        .flat_map(|a| (a + 1..N).map(move |b| (a, b)))
        .collect();
    for mask in 0..(1 << possible_edges.len()) {
        let mut graph = Adjacent(vec![vec![]; N]);
        for (i, &(a, b)) in possible_edges.iter().enumerate() {
            if mask & (1 << i) != 0 {
                graph.0[a].push(NodeId::from(b));
                graph.0[b].push(NodeId::from(a));
            }
        }
        let count = component_count(&graph, None);
        let expected: Vec<_> = (0..N)
            .filter(|&node| component_count(&graph, Some(node)) > count)
            .map(NodeId::from)
            .collect();
        let mut actual = Vec::new();
        graph.find_articulation_points(&mut actual);
        assert_eq!(actual, expected, "edge mask {mask}");
    }
}

#[test]
fn handles_empty_graph_and_deep_path() {
    let mut actual = Vec::new();
    Adjacent(vec![]).find_articulation_points(&mut actual);
    assert!(actual.is_empty());

    const N: usize = 20_000;
    let mut path = Adjacent(vec![vec![]; N]);
    for node in 1..N {
        path.0[node - 1].push(NodeId::from(node));
        path.0[node].push(NodeId::from(node - 1));
    }
    path.find_articulation_points(&mut actual);
    assert!(actual.into_iter().eq((1..N - 1).map(NodeId::from)));
}
