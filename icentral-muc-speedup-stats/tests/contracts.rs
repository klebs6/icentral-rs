use icentral_muc_speedup_stats::MucSpeedupStats;
use std::time::Duration;

#[test]
fn diagnostic_reports_component_fractions_and_elapsed_time() {
    let stats = MucSpeedupStats {
        muc_num_nodes: 3,
        muc_num_edges: 5,
        graph_len: 12,
        graph_num_edges: 10,
        ideal_speedup: 8.0,
        edge_ins_time: Duration::from_millis(13),
    };
    let output = format!("{stats:?}");

    for field in [
        "muc_num_nodes: 3",
        "G_n: 0.25",
        "muc_num_edges: 5",
        "G_M: 0.5",
        "speedup_ideal: 8.0",
        "time_to_update: 13ms",
    ] {
        assert!(output.contains(field), "{output}");
    }
}
