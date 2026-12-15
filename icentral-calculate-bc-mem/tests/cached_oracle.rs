use icentral_bc_mem::BcMemWorkspace;
use icentral_calculate_bc_mem::update_bc_mem;
use icentral_component::Component;
use icentral_edge::Edge;
use icentral_edges::InsertEdge;
use icentral_graph::Graph;
use icentral_graph_hash::GraphHash;
use icentral_nodeid::NodeId;
use icentral_scores::BetweennessScores;
use icentral_workspace_map::WorkspaceMap;
use renew_traits::{CreateNamedEmpty, InitWithSize};

const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];

fn reference_scores(mask: usize) -> [f64; 4] {
    let mut joined = [[false; 4]; 4];
    for (index, (a, b)) in EDGES.into_iter().enumerate() {
        joined[a][b] = mask & (1 << index) != 0;
        joined[b][a] = joined[a][b];
    }
    let mut scores = [0.0; 4];
    for (a, b) in EDGES {
        if joined[a][b] {
            continue;
        }
        let [c, d] = [0, 1, 2, 3]
            .into_iter()
            .filter(|&v| v != a && v != b)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let through_c = joined[a][c] && joined[c][b];
        let through_d = joined[a][d] && joined[d][b];
        match (through_c, through_d) {
            (true, true) => {
                scores[c] += 0.5;
                scores[d] += 0.5;
            }
            (true, false) => scores[c] += 1.0,
            (false, true) => scores[d] += 1.0,
            (false, false)
                if joined[c][d]
                    && ((joined[a][c] && joined[d][b]) || (joined[a][d] && joined[c][b])) =>
            {
                scores[c] += 1.0;
                scores[d] += 1.0;
            }
            (false, false) => {}
        }
    }
    scores
}

#[test]
fn cached_scores_match_all_two_insertion_sequences_on_four_vertices() {
    let mut checked = 0;
    for initial in 0..(1 << EDGES.len()) {
        let missing: Vec<_> = (0..EDGES.len())
            .filter(|&i| initial & (1 << i) == 0)
            .collect();
        for &first in &missing {
            for &second in &missing {
                if first == second {
                    continue;
                }
                let mut graph = Graph::<GraphHash>::empty("oracle graph");
                graph.init_size(4);
                for (index, (a, b)) in EDGES.into_iter().enumerate() {
                    if initial & (1 << index) != 0 {
                        graph.insert_edge(&Edge::new_with_ids(a, b)).unwrap();
                    }
                }
                let component = Component::new_from_graph_ref(&graph, "oracle component");
                let mut snapshots = WorkspaceMap::new(4, "oracle snapshots");
                snapshots.try_bbfs(None, &component).unwrap();
                let mut scratch = BcMemWorkspace::empty("oracle scratch");
                let mut scores = BetweennessScores::new(4, "oracle scores");
                for (vertex, score) in reference_scores(initial).into_iter().enumerate() {
                    scores.set_score_for_node(NodeId::from(vertex), score);
                }
                let mut mask = initial;
                for index in [first, second] {
                    let (a, b) = EDGES[index];
                    let edge = Edge::new_with_ids(a, b);
                    update_bc_mem(&mut scratch, &mut scores, &graph, edge, &mut snapshots).unwrap();
                    graph.insert_edge(&edge).unwrap();
                    mask |= 1 << index;
                    assert_eq!(
                        [0, 1, 2, 3].map(|v| scores.score_for_node(NodeId::from(v))),
                        reference_scores(mask),
                        "graph mask {initial:06b}, edits {first} and {second}, current mask {mask:06b}",
                    );
                }
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 480);
}
