#[path = "support/connected.rs"]
mod oracle;
use oracle::{adjacency, agrees, bcc_expected_delta, connected_edits, reachable, Pair};

use icentral_alg::icentral_serial;
use icentral_bcc::FindEdgeBccSubgraph;
use icentral_component::Component;
use icentral_edge::Edge;
use icentral_edges::{GetEdges, InsertEdge, RemoveEdge};
use icentral_graph::Graph;
use icentral_graph_hash::GraphHash;
use icentral_graph_interface::InsertNode;
use icentral_nodeid::NodeId;
use icentral_operation::Operation;
use icentral_scores::BetweennessScores;
use renew_traits::CreateNamedEmpty;

// Every simple u–v path closes a cycle with the edited edge. The union
// of these cycles is the affected biconnected edge block.
fn cycle_vertices(
    neighbors: &[Vec<usize>],
    vertex: usize,
    target: usize,
    path: usize,
    block: &mut usize,
) {
    let path = path | (1 << vertex);
    if vertex == target {
        *block |= path;
        return;
    }
    for &next in &neighbors[vertex] {
        if path & (1 << next) == 0 {
            cycle_vertices(neighbors, next, target, path, block);
        }
    }
}

fn bcc_fixture_delta(
    n: usize,
    old_edges: &[Pair],
    edited: Pair,
    op: Operation,
    include_attachments: bool,
) -> Vec<f64> {
    let base_edges: Vec<_> = old_edges
        .iter()
        .copied()
        .filter(|&edge| edge != edited)
        .collect();
    let base = adjacency(n, &base_edges);
    let mut block = 0;
    cycle_vertices(&base, edited.0, edited.1, 0, &mut block);
    assert_ne!(block, 0, "the edit must have an alternate endpoint path");
    let vertices: Vec<_> = (0..n).filter(|&v| block & (1 << v) != 0).collect();
    let mut global_to_local = vec![None; n];
    let mut graph = GraphHash::empty("independent dense block");
    for (local, &global) in vertices.iter().enumerate() {
        graph.insert_node(NodeId::from(local));
        global_to_local[global] = Some(local);
    }
    for &(u, v) in old_edges {
        if let (Some(u), Some(v)) = (global_to_local[u], global_to_local[v]) {
            graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
        }
    }

    let mut component = Component::new_biconnected("oracle-selected block");
    component.reset_subgraph_with(&mut graph);
    if include_attachments {
        let mut assigned = block;
        for (local, &global) in vertices.iter().enumerate() {
            let mut seen = block;
            let mut sizes = Vec::new();
            for &neighbor in &base[global] {
                let before = seen;
                reachable(&base, neighbor, &mut seen);
                let attachment = seen & !before;
                if attachment != 0 {
                    assert_eq!(attachment & assigned, 0);
                    assigned |= attachment;
                    sizes.push(attachment.count_ones() as usize);
                }
            }
            if !sizes.is_empty() {
                component.map_articulation_point(NodeId::from(local), &sizes);
            }
        }
        assert_eq!(assigned, (1 << n) - 1);
    }

    let edited = Edge::new_with_ids(
        global_to_local[edited.0].unwrap(),
        global_to_local[edited.1].unwrap(),
    );
    let mut delta = BetweennessScores::new(vertices.len(), "bcc delta");
    icentral_serial(&mut delta, &mut component, edited, op).unwrap();
    let mut result = vec![0.0; n];
    for (local, &global) in vertices.iter().enumerate() {
        result[global] = delta.score_for_node(NodeId::from(local));
    }
    result
}

#[test]
fn bcc_independent_boundary_matrix() {
    let mut checked = [0; 2];
    let mut mismatches = [0; 2];
    connected_edits(|n, old, edited, op| {
        let bin = usize::from(op.is_deletion());
        checked[bin] += 1;
        let expected = bcc_expected_delta(n, old, edited, op);
        let actual = bcc_fixture_delta(n, old, edited, op, true);
        if !agrees(&actual, &expected) {
            mismatches[bin] += 1;
            if mismatches[bin] <= 3 {
                println!("{op:?} {edited:?} in {old:?}: actual={actual:?}, oracle={expected:?}");
            }
        }
    });
    println!("[insertions, deletions] checked={checked:?} mismatches={mismatches:?}");
    assert_eq!(checked, [3_227, 3_227]);
    assert_eq!(mismatches, [0, 0]);
}

#[test]
fn bcc_attachment_controls() {
    let one_side = [(0, 1), (1, 2), (2, 3)];
    let both_sides = [(0, 1), (1, 2), (2, 3), (3, 4)];
    for (n, edges, edit) in [
        (4, one_side.as_slice(), (0, 2)),
        (5, both_sides.as_slice(), (1, 3)),
    ] {
        let op = Operation::Insertion;
        let expected = bcc_expected_delta(n, edges, edit, op);
        let with = bcc_fixture_delta(n, edges, edit, op, true);
        let without = bcc_fixture_delta(n, edges, edit, op, false);
        println!("{edit:?} in {edges:?}: with={with:?}, without={without:?}, oracle={expected:?}");
        assert!(agrees(&with, &expected));
        assert!(!agrees(&without, &expected));
    }
}

fn post_insertion_graph(n: usize, old_edges: &[Pair], edited: Pair) -> Graph<GraphHash> {
    let mut graph = Graph::<GraphHash>::empty("production extraction input");
    for v in 0..n {
        graph.set_neighbors(NodeId::from(v), Vec::new());
    }
    for &(u, v) in old_edges {
        graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
    }
    graph
        .insert_edge(&Edge::new_with_ids(edited.0, edited.1))
        .unwrap();
    graph
}

#[test]
fn bcc_production_extracts_only_the_edge_block() {
    let triangle = [(0, 1), (1, 2)];
    let tail = [(0, 1), (1, 2), (2, 3)];
    for (n, edges, edited) in [
        (3, triangle.as_slice(), (0, 2)),
        (4, tail.as_slice(), (0, 2)),
        (4, tail.as_slice(), (1, 3)),
    ] {
        let mut graph = post_insertion_graph(n, edges, edited);
        let edge = Edge::new_with_ids(edited.0, edited.1);
        let mut raw = GraphHash::empty("production-selected edges");
        graph.find_edge_bcc_subgraph(&mut raw, &edge).unwrap();
        let mut actual: Vec<_> = raw
            .edges()
            .iter()
            .map(|e| {
                let (u, v) = (e.src.val(), e.dst.val());
                (u.min(v), u.max(v))
            })
            .collect();
        actual.sort_unstable();
        let mut block = 0;
        cycle_vertices(&adjacency(n, edges), edited.0, edited.1, 0, &mut block);
        let mut expected: Vec<_> = edges
            .iter()
            .copied()
            .filter(|&(u, v)| block & (1 << u) != 0 && block & (1 << v) != 0)
            .collect();
        expected.push(edited);
        expected.sort_unstable();
        assert_eq!(actual, expected, "insert {edited:?} in {edges:?}");
        raw.remove_edge(&edge).unwrap();
        check_production_relabel(&mut raw);
    }
}

fn check_production_relabel(graph: &mut GraphHash) {
    let mut expected: Vec<_> = graph.nodeid_range().iter().map(NodeId::val).collect();
    expected.sort_unstable();
    let mut component = Component::new_biconnected("production relabel output");
    component.reset_subgraph_with(graph);
    assert_eq!(component.num_nodes(), expected.len());
    for (local, original) in expected.into_iter().enumerate() {
        let local = NodeId::from(local);
        let original = NodeId::from(original);
        assert_eq!(component.label_map_inout(local), original);
        assert_eq!(component.label_map_outin(original), local);
    }
}

#[test]
fn bcc_production_relabel_round_trips_sparse_ids() {
    for (a, b, c) in [(0, 1, 2), (1, 17, 42)] {
        let mut component = GraphHash::empty("known component before insertion");
        component.insert_edge(&Edge::new_with_ids(a, b)).unwrap();
        component.insert_edge(&Edge::new_with_ids(b, c)).unwrap();
        check_production_relabel(&mut component);
    }
}
