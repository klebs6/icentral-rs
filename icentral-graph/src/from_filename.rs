// ---------------- [ File: icentral-graph/src/from_filename.rs ]
crate::ix!();

impl<GH: BccGraphHashInterface> Graph<GH> {
    pub fn try_from_filename(filename: &str) -> Result<Self, BetweennessCentralityError> {
        let mut graph = Self::empty(&extract_graph_name(filename));
        graph.read_graph(filename)?;
        Ok(graph)
    }
}

impl<GH: BccGraphHashInterface> FromFilename for Graph<GH> {
    fn from_filename(filename: &str) -> Self {
        Self::try_from_filename(filename).unwrap_or_else(|error| {
            warn!("failed to read graph {filename:?}: {error:?}");
            Self::empty(&extract_graph_name(filename))
        })
    }
}
