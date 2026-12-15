// ---------------- [ File: icentral-articulation-point-map/src/articulation_point_map.rs ]
crate::ix!();

pub struct SubGraphMicentraltudeDebugProduct {
    s:    NodeId,
    vg_s: f64,
    n:    NodeId,
    vg_n: f64,
    c_t:  f64,
}

impl fmt::Debug for SubGraphMicentraltudeDebugProduct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SubGraphMicentraltudeDebugProduct")
            .field("source", &self.s)
            .field("source_attachment_size", &self.vg_s)
            .field("target", &self.n)
            .field("target_attachment_size", &self.vg_n)
            .field("cross_pairs", &self.c_t)
            .finish()
    }
}

pub const UNCONNECTED_ARTICULATION_POINT: Vec<usize> = vec![];

// maps articulation points to sizes of subgraphs
// connected to the bcc through them
//
#[derive(Debug)]
pub struct ArticulationPointMap {
    name: String,
    data: MaybeIndexedMap<Vec<usize>>,
}

impl Named for ArticulationPointMap {

    fn name(&self) -> Cow<'_,str> {
        Cow::Borrowed(&self.name)
    }
}

impl ArticulationPointMap {

    pub fn empty_indexed(name: &str) -> Self {

        debug!("creating new indexed ArticulationPoint map named {}", name);

        Self {
            name: name.to_owned(),
            data: MaybeIndexedMap::empty_indexed()
        }
    }

    pub fn empty_mapped(name: &str) -> Self {

        debug!("creating new mapped ArticulationPoint map named {}", name);

        Self {
            name: name.to_owned(),
            data: MaybeIndexedMap::empty_mapped()
        }
    }

    pub fn new(len: usize, name: &str) -> Self {

        debug!("creating new ArticulationPoint map named {} with len: {}", name, len);

        Self {
            name: name.to_owned(),
            data: MaybeIndexedMap::new(len, UNCONNECTED_ARTICULATION_POINT),
        }
    }

    /// Enumerate vertices with at least one outside attachment.
    pub fn iter(&self) -> impl Iterator<Item = (NodeId, &Vec<usize>)> + '_ {
        self.data.iter().filter(|(_, sizes)| !sizes.is_empty())
    }

    pub fn subgraph_micentraltude_through_articulation_point(&self, source: NodeId) -> f64 {

        debug!("computing subgraph_micentraltude through articulation point: {}", source);

        self.data.get(source).map_or(0.0, |sizes| {
            sizes.iter().map(|&size| size as f64).sum()
        })
    }

    pub fn subgraphs_product_through_articulation_points(&self, 
        s: NodeId, 
        n: NodeId) -> f64 
    {
        let vg_s = self.subgraph_micentraltude_through_articulation_point(s);
        let vg_n = self.subgraph_micentraltude_through_articulation_point(n);
        let c_t = vg_s * vg_n;

        debug!(
            "computed product of the subgraph micentraltudes through articulation points {:#?}", 
            SubGraphMicentraltudeDebugProduct {
                s,
                vg_s,
                n,
                vg_n,
                c_t
            }
        );

        c_t
    }

    pub fn has_both_articulation_points(&self, x: NodeId, y: NodeId) -> bool {

        let result = self.has_articulation_point(x) && self.has_articulation_point(y);

        match result {
            true => {
                debug!("our ArticulationPointMap {} has both articulation points, {} and {}", self.name, x, y);
            }
            false => {
                debug!("our ArticulationPointMap {} does not have both articulation points, {} and {}", self.name, x, y);
            }
        }

        result
    }

    pub fn has_either_articulation_point(&self, x: NodeId, y: NodeId) -> bool {

        let result = self.has_articulation_point(x) || self.has_articulation_point(y);

        match result {
            true => {
                debug!("our ArticulationPointMap {} has either articulation point, {} or {}", self.name, x, y);
            }
            false => {
                debug!("our ArticulationPointMap {} does not have either articulation point, {} or {}", self.name, x, y);
            }
        }

        result
    }

    pub fn has_articulation_point(&self, x: NodeId) -> bool {
        self.data.get(x).is_some_and(|sizes| !sizes.is_empty())
    }

    pub fn map_articulation_point(&mut self, 
        x:     NodeId, 
        sizes: &Vec<usize>) 
    {

        debug!("mapping articulation point {} into {}", x, self.name);

        if sizes.is_empty() && matches!(self.data, MaybeIndexedMap::Mapped(_)) {
            self.data.remove(x);
        } else {
            self.data.set(x, sizes.clone());
        }
    }

    pub fn reinit(&mut self, len: usize) {

        debug!("reinitializing ArticulationPointMap {} to len: {}", self.name, len);

        match &mut self.data {
            MaybeIndexedMap::Indexed(_) => self.data.refill(len, UNCONNECTED_ARTICULATION_POINT),
            MaybeIndexedMap::Mapped(values) => {
                values.clear();
                values.reserve(len);
            }
        }
    }

    pub fn clear(&mut self) {

        debug!("clearing ArticulationPointMap {} which contained {} items", self.name, self.len());

        self.data.clear();
    }

    pub fn len(&self) -> usize {
        match &self.data {
            MaybeIndexedMap::Indexed(_) => self.iter().count(),
            MaybeIndexedMap::Mapped(values) => values.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
