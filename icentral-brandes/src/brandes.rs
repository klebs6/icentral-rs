// ---------------- [ File: icentral-brandes/src/brandes.rs ]
crate::ix!();

/**
  | One iteration of Brandes algorithm
  | from source @s
  |
  */
#[tracing::instrument]
pub fn brandes_iter(
    scores:    &mut BetweennessScores,
    component: Arc<Mutex<Component>>,
    source:    NodeId,
    workspace: &mut ICentralWorkspace) 
-> Result<(),BetweennessCentralityError>  
{
    let mut component = component.lock()?;
    let component_len = component.num_nodes();

    debug!("running Brandes iteration from source={}, component_len={}", source, component_len);

    workspace.init_all(component_len);

    bbfs(None, workspace, &component, source)?;
    rbfs(scores, &mut component, source, workspace, Some(RbfsOperation::Addition))?;

    debug!(
        "ending brandes iteration from source {} with scores: {:#?}, workspace: {:#?}", 
        source, 
        scores, 
        workspace
    );

    Ok(())
}

pub fn brandes_block(
    delta_bc_of_vertices: Arc<Mutex<Vec<f64>>>,
    component:                 Arc<Mutex<Component>>,
    source_vec:           Arc<Mutex<Vec<NodeId>>>) -> Result<(),BetweennessCentralityError>
{
    let len = component.lock()?.num_nodes();
    let sources = source_vec.lock()?.clone();
    let mut workspace = ICentralWorkspace::new_init_all(len, "brandes block");
    let mut local = BetweennessScores::new(len, "brandes block scores");
    for source in sources {
        if source.val() >= len {
            return Err(BCError::no_key(source.val()));
        }
        brandes_iter(&mut local, component.clone(), source, &mut workspace)?;
    }
    let mut totals = delta_bc_of_vertices.lock()?;
    if totals.is_empty() {
        totals.resize(len, 0.0);
    }
    if totals.len() != len {
        return Err(BCError::DataMismatch { msg: format!("expected {len} scores, got {}", totals.len()) });
    }
    for (node, score) in totals.iter_mut().enumerate() {
        *score += local.score_for_node(NodeId::from(node));
    }
    Ok(())
}

// The legacy workspaces index by NodeId. For sparse result keys, build one
// compact snapshot per call and add only the requested source contributions.
// The caller applies the undirected factor only for a complete traversal.
fn add_sparse_sources<G: NumNodes + GetNeighborsForNode>(
    graph: &G,
    sources: &[NodeId],
    scores: &mut BetweennessScores,
) -> Result<bool, BetweennessCentralityError> {
    let n = graph.num_nodes();
    if scores.len() != n {
        return Err(BCError::DataMismatch {
            msg: format!("expected {n} score keys, got {}", scores.len()),
        });
    }
    for &source in sources {
        if !scores.contains_node(source) {
            return Err(BCError::no_key(source.val()));
        }
    }
    if sources.is_empty() || (0..n).all(|i| scores.contains_node(NodeId::from(i))) {
        return Ok(false);
    }
    let snapshot = BrandesGraph::new(graph, scores.nodeid_range())?;
    for &source in sources {
        snapshot.add_source(source, scores)?;
    }
    Ok(true)
}

pub fn brandes_betweenness_centrality_iteration<G: NumNodes + GetNeighborsForNode>(
    graph:  &G, 
    id:     NodeId, 
    scores: &mut BetweennessScores) 
-> Result<(),BetweennessCentralityError> 
{
    if add_sparse_sources(graph, &[id], scores)? {
        return Ok(());
    }
    dense_iteration(graph, id, scores)
}

fn dense_iteration<G: NumNodes + GetNeighborsForNode>(
    graph:  &G,
    id:     NodeId,
    scores: &mut BetweennessScores)
-> Result<(),BetweennessCentralityError>
{
    debug!("initiating brandes_betweenness_centrality_iteration from nodeid: {}", id);

    let num_nodes = graph.num_nodes();

    let workspace_name = format!("brandes_betweenness_centrality_iteration_for_{}_workspace", id);

    let mut workspace  = BrandesIterationWorkspace::new(num_nodes,id, &workspace_name);

    workspace.search_neighborhood_and_update_path_counts(graph)?;

    workspace.update_pair_dependencies_and_scores(id, scores)?;

    Ok(())
}

pub fn brandes_betweenness_centrality<G: GetNeighborsForNode + NumNodes + CreateScoresVector>(graph: &G) 
-> Result<BetweennessScores,BetweennessCentralityError> 
{
    debug!("initiating brandes_betweenness_centrality for graph of len {}", graph.num_nodes());

    let mut scores = graph.create_scores_vector();

    let nodes = scores.nodeid_range();
    if !add_sparse_sources(graph, &nodes, &mut scores)? {
        for node in nodes {
            dense_iteration(graph, node, &mut scores)?;
        }
    }

    scores.halve();

    Ok(scores)
}

pub fn brandes_bc<G: NumNodes + GetNeighborsForNode + CreateScoresVector + GetLimitedNodeIdRange>(
    graph:    &mut G,
    max_iter: Option<usize>) 
-> Result<BetweennessScores,BetweennessCentralityError> 
{
    debug!("initiating Brandes BC for graph of len {}", graph.num_nodes());

    let mut scores = graph.create_scores_vector();

    let nodes = graph.limited_nodeid_range(max_iter);
    if !add_sparse_sources(graph, &nodes, &mut scores)? {
        for node in nodes {
            dense_graph_iteration(graph, node, &mut scores)?;
        }
    }

    if max_iter.is_none() {
        scores.halve();
    }

    Ok(scores)
}

// @s_out_vec must have the same size as the graph
//
// increments bc values in @scores, with the pair
// dependency of @s
//
pub fn brandes_iter_with_graph<G: NumNodes + GetNeighborsForNode>(
    graph:  &mut G,
    source: NodeId,
    scores: &mut BetweennessScores) 
-> Result<(), BetweennessCentralityError> 
{
    if add_sparse_sources(graph, &[source], scores)? {
        return Ok(());
    }
    dense_graph_iteration(graph, source, scores)
}

fn dense_graph_iteration<G: NumNodes + GetNeighborsForNode>(
    graph:  &mut G,
    source: NodeId,
    scores: &mut BetweennessScores)
-> Result<(), BetweennessCentralityError>
{
    debug!("initiating Brandes iteration from source: {}", source);

    let num_nodes = graph.num_nodes();

    let mut workspace = BrandesIterWithGraphWorkspace::new(
        num_nodes,
        source,
        "brandes_iter_with_graph_workspace"
    );

    workspace.search_neighborhood_and_update_path_counts(graph)?;

    workspace.update_scores(source, scores)?;

    Ok(())
}

pub fn brandes_bc_hash_out<G: NumNodes + GetNeighborsForNode + MappedNodes + GetLimitedNodeIdRange>(
    graph:    &G,
    max_iter: Option<usize>) 
-> Result<BetweennessScores,BetweennessCentralityError> 
{
    debug!("initiating brandes_bc_hash_out for graph of len {}", graph.num_nodes());

    let mut scores = BetweennessScores::new_from_graph_ref(graph, "brandes_bc_hash_out::scores");

    let nodes = graph.limited_nodeid_range(max_iter);
    if !add_sparse_sources(graph, &nodes, &mut scores)? {
        for node in nodes {
            dense_hash_iteration(graph, node, &mut scores)?;
        }
    }

    if max_iter.is_none() {

        debug!("max_iter.is_none() == true, so we will halve the scores!");

        scores.halve();
    }

    Ok(scores)
}

// increments bc values in @scores, with the pair
// dependency of @s
//
pub fn brandes_iter_hash_out<G: NumNodes + GetNeighborsForNode>(
    graph:  &G,
    source: NodeId,
    scores: &mut BetweennessScores) 
-> Result<(),BetweennessCentralityError> 
{
    if add_sparse_sources(graph, &[source], scores)? {
        return Ok(());
    }
    dense_hash_iteration(graph, source, scores)
}

fn dense_hash_iteration<G: NumNodes + GetNeighborsForNode>(
    graph:  &G,
    source: NodeId,
    scores: &mut BetweennessScores)
-> Result<(),BetweennessCentralityError>
{
    debug!("initiating brandes_iter_hash_out for source node: {}", source);

    let num_nodes = graph.num_nodes();

    let mut workspace = BrandesIterHashWorkspace::new(
        num_nodes,
        source,
        &format!["brandes_iter_hash_out::source{}_workspace", source]
    );

    workspace.search_neighborhood_and_update_path_counts(graph)?;

    workspace.update_pair_dependencies_and_scores(source, scores)?;

    Ok(())
}
