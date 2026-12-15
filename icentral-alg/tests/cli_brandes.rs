use std::fs;
use std::process::Command;

#[test]
fn cli_writes_scores_including_isolated_vertices() {
    let temp = tempfile::tempdir().unwrap();
    let graph = temp.path().join("graph.txt");
    let scores = temp.path().join("scores.txt");
    fs::write(&graph, "4 2\n0 1\n1 2\n").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_icentral"))
        .args([&graph, &scores])
        .arg("2")
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        fs::read_to_string(scores).unwrap(),
        "0: 0\n1: 1\n2: 0\n3: 0\n"
    );
}

#[test]
fn malformed_graph_does_not_replace_existing_scores() {
    let temp = tempfile::tempdir().unwrap();
    let graph = temp.path().join("graph.txt");
    let scores = temp.path().join("scores.txt");
    fs::write(&scores, "previous run\n").unwrap();
    for bad_input in ["3 1\n1 3\n", "3 1\n1\n", "3 1\n1 z\n", "3 0\n0 1\n"] {
        fs::write(&graph, bad_input).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_icentral"))
            .args([&graph, &scores])
            .output()
            .unwrap();
        assert!(!result.status.success(), "{bad_input:?}");
        assert_eq!(fs::read_to_string(&scores).unwrap(), "previous run\n");
    }
}
