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

#[test]
fn output_aliases_cannot_replace_the_input_graph() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let input = b"4 2\n0 1\n1 2\n";
    fs::write(dir.join("graph.txt"), input).unwrap();
    fs::hard_link(dir.join("graph.txt"), dir.join("hard-link")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("graph.txt", dir.join("symbolic-link")).unwrap();

    for output in [
        "graph.txt",
        "./graph.txt",
        "hard-link",
        #[cfg(unix)]
        "symbolic-link",
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_icentral"))
            .current_dir(dir)
            .args(["graph.txt", output, "1"])
            .output()
            .unwrap();
        assert!(!result.status.success(), "{output}: {result:?}");
        assert!(String::from_utf8_lossy(&result.stderr).contains("different files"));
        assert_eq!(fs::read(dir.join("graph.txt")).unwrap(), input);
        assert_eq!(fs::read(dir.join(output)).unwrap(), input);
    }
}

#[test]
fn valid_graph_can_replace_separate_existing_scores() {
    let temp = tempfile::tempdir().unwrap();
    let input = b"3 2\n0 1\n1 2\n";
    let graph = temp.path().join("graph.txt");
    let scores = temp.path().join("scores.txt");
    fs::write(&graph, input).unwrap();
    fs::write(&scores, "previous run\n").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_icentral"))
        .args([&graph, &scores])
        .arg("1")
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(fs::read(graph).unwrap(), input);
    assert_eq!(fs::read_to_string(scores).unwrap(), "0: 0\n1: 1\n2: 0\n");
}
