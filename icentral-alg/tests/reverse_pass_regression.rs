use icentral_3p::{tracing, EnvFilter, FmtSubscriber};
use icentral_alg::icentral_serial;
use icentral_component::Component;
use icentral_edge::Edge;
use icentral_edges::InsertEdge;
use icentral_graph_hash::GraphHash;
use icentral_nodeid::NodeId;
use icentral_operation::Operation;
use icentral_scores::BetweennessScores;
use renew_traits::CreateNamedEmpty;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

struct VisitLog(Arc<Mutex<Vec<u8>>>);

impl Write for VisitLog {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn triangle_tail_insertion_visits_and_scores() {
    let mut graph = GraphHash::empty("four_node_path");
    for (u, v) in [(0, 1), (1, 2), (2, 3)] {
        graph.insert_edge(&Edge::new_with_ids(u, v)).unwrap();
    }
    let mut component = Component::new_from_graph_ref(&graph, "four_node_component");
    let mut delta = BetweennessScores::new(4, "insertion_delta");

    // Count events emitted at the actual reverse-loop body, including the source.
    let log = Arc::new(Mutex::new(Vec::new()));
    let writer_log = Arc::clone(&log);
    let subscriber = FmtSubscriber::builder()
        .with_env_filter(EnvFilter::new("icentral_rbfs::rbfs_graph=debug"))
        .with_writer(move || VisitLog(Arc::clone(&writer_log)))
        .with_ansi(false)
        .without_time()
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        icentral_serial(
            &mut delta,
            &mut component,
            Edge::new_with_ids(0, 2),
            Operation::Insertion,
        )
    })
    .unwrap();

    let log = log.lock().unwrap();
    let mut visits = [[0; 4]; 2];
    let mut by_vertex = [[[0; 4]; 4]; 2];
    let mut pass = None;
    for line in std::str::from_utf8(&log).unwrap().lines() {
        if let Some((_, header)) = line.split_once("running rbfs from source: Node") {
            let (source, operation) = header.split_once(", op: ").unwrap();
            let phase = match operation {
                "Some(Subtraction)" => 0,
                "Some(Addition)" => 1,
                _ => panic!("unexpected reverse pass: {operation}"),
            };
            pass = Some((phase, source.parse::<usize>().unwrap()));
        } else if let Some((_, id)) = line.split_once("rbfs_graph, processing item from stack, Node") {
            let (phase, source) = pass.expect("reverse visit without a pass header");
            visits[phase][source] += 1;
            by_vertex[phase][source][id.parse::<usize>().unwrap()] += 1;
        }
    }

    // Hand-derived unordered-pair betweenness on the original path.
    let baseline = [0.0, 2.0, 2.0, 0.0];
    let scores = std::array::from_fn(|i| baseline[i] + delta.score_for_node(NodeId::from(i)));
    let expected_visits = [[4, 0, 4, 4]; 2];
    let expected_scores = [0.0, 0.0, 2.0, 0.0];
    assert_eq!(
        (visits, scores),
        (expected_visits, expected_scores),
        "reverse visits [subtraction, addition] and final scores, in node order 0..3"
    );
    // Matching totals alone could hide a duplicate visit and an omitted vertex.
    assert_eq!(by_vertex, [[[1; 4], [0; 4], [1; 4], [1; 4]]; 2]);
}
