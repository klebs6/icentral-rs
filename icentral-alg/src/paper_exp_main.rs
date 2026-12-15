// ---------------- [ File: icentral-alg/src/paper_exp_main.rs ]
crate::ix!();

pub fn paper_exp_main<GH>() -> Result<(), BetweennessCentralityError>
where
    GH: BccGraphHashInterface
        + ClearMucs
        + GetSigmaValueForNode
        + HasMapForNode
        + InsertNode
        + InsertEdgeUpdateMuc
        + IsValid
        + MappedNodes
        + NewFromCycleVec
        + NewFromGraphRef<Graph<GH>>
        + PairDependencyForNode
        + ParentsForNode
        + PathCountForNode
        + RemoveBridges
        + InitDebugIteration
        + RemoveEdge
        + ResetWith<GH>
        + HasEdge
        + SetPairDependencyForNode
        + SetSigmaValueForNode
        + CreateNamedEmpty
        + Debug
        + DebugIterationStep
        + GetNodeIdRange
        + ExtendWith<GH, Error = BetweennessCentralityError>
        + FindConnectedComponents<GH, Error = BetweennessCentralityError>
        + FindPruningCounts
        + FindSingleSourceShortestPaths
        + GetConnectedComponentSizes
        + GetNeighborsForNode,
    Graph<GH>: HasEdge + MappedNodes + GetLimitedNodeIdRange,
{
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [config_path] = args.as_slice() else {
        return Err(BetweennessCentralityError::DataMismatch {
            msg: "expected one path to the experiment configuration".into(),
        });
    };
    let config = std::fs::read_to_string(config_path)?;
    let mut lines = config.lines().filter(|line| !line.trim().is_empty());
    let [num_edges, num_iter, max_time, rand_seed] = config_fields(lines.next())?;
    let [inc_brandes, qube, inc_qube, fuad] = config_fields(lines.next())?;
    let paths = lines
        .flat_map(str::split_whitespace)
        .map(str::to_owned)
        .collect();
    do_paper_exp::<GH>(
        num_edges.parse()?,
        Some(num_iter.parse()?),
        Duration::from_secs(max_time.parse()?),
        rand_seed.parse()?,
        paths,
        inc_brandes.parse::<i32>()? != 0,
        qube.parse::<i32>()? != 0,
        inc_qube.parse::<i32>()? != 0,
        fuad.parse::<i32>()? != 0,
    )
}

fn config_fields(line: Option<&str>) -> Result<[&str; 4], BetweennessCentralityError> {
    line.into_iter()
        .flat_map(|line| line.split(',').map(str::trim))
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| BetweennessCentralityError::DataMismatch {
            msg: "expected four comma-separated fields in each configuration header line".into(),
        })
}
