// ---------------- [ File: icentral-alg/src/main.rs ]
use std::ffi::OsString;
use std::process::ExitCode;

const USAGE: &str = "Usage: icentral <graph-file> <scores-file> [worker-count]";

fn run(mut args: impl Iterator<Item = OsString>) -> Result<(), String> {
    let graph = args.next().ok_or_else(|| USAGE.to_owned())?;
    if graph == "-h" || graph == "--help" {
        println!("{USAGE}");
        return Ok(());
    }
    let output = args.next().ok_or_else(|| USAGE.to_owned())?;
    let workers = match args.next() {
        Some(value) => value
            .into_string()
            .ok()
            .and_then(|value| value.parse::<i32>().ok())
            .filter(|&value| value > 0)
            .ok_or_else(|| "worker count must be a positive integer".to_owned())?,
        None => std::thread::available_parallelism()
            .ok()
            .and_then(|available| i32::try_from(available.get()).ok())
            .unwrap_or(1),
    };
    if args.next().is_some() {
        return Err(USAGE.to_owned());
    }
    let graph = graph
        .into_string()
        .map_err(|_| "graph path must be valid UTF-8".to_owned())?;
    let output = output
        .into_string()
        .map_err(|_| "scores path must be valid UTF-8".to_owned())?;
    icentral_alg::run_parallel_brandes(graph, output, workers).map_err(|error| format!("{error:?}"))
}

fn main() -> ExitCode {
    match run(std::env::args_os().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
