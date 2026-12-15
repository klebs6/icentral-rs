// ---------------- [ File: icentral-mindexed-map/src/maybe_indexed_map.rs ]
crate::ix!();

pub trait CreateEmptyIndexed {

    fn empty_indexed(name: &str) -> Self;
}

pub trait CreateEmptyMapped {

    fn empty_mapped(name: &str) -> Self;
}

error_tree!{

    pub enum InitMapError {
        TriedReinitMappedObject,
    }
}

#[derive(Clone)]
pub enum MaybeIndexedMap<T: Clone> {
    Indexed(Vec<T>),
    Mapped(HashMap<NodeId,T>),
}

impl<T: Clone + Debug> fmt::Debug for MaybeIndexedMap<T> {

    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {

        match self {
            MaybeIndexedMap::Indexed(v) => {
                fmt.debug_map()
                    .entries(v.iter().enumerate())
                    .finish()
            }
            MaybeIndexedMap::Mapped(m) => {
                fmt.debug_map()
                    .entries(m.iter())
                    .finish()
            }
        }
    }
}

impl<T: Clone> GetNodeIdRange for MaybeIndexedMap<T> {

    fn nodeid_range(&self)
    -> Vec<NodeId>
    {
        self.keys()
    }
}

impl<T: Clone> GetLimitedNodeIdRange for MaybeIndexedMap<T> {

    fn limited_nodeid_range(&self, cap: Option<usize>) -> Vec<NodeId> {
        let limit = cap.unwrap_or(self.len());
        match self {
            Self::Indexed(values) => (0..limit.min(values.len())).map(NodeId::from).collect(),
            Self::Mapped(values) => values.keys().take(limit).copied().collect(),
        }
    }
}

impl<T: Clone> MaybeIndexedMap<T> {

    pub fn set(&mut self, node: NodeId, rhs: T) {
        match self {
            MaybeIndexedMap::Indexed(v) => {

                if node.val() < v.len() {
                    v[node.val()] = rhs;
                } else {
                    panic!("attempt to set OOB for Indexed Map. NodeId: {}, len: {}", node, v.len());
                }
            }
            MaybeIndexedMap::Mapped(m) => {
                m.insert(node,rhs);
            }
        }
    }

    pub fn empty_indexed() -> Self {
        Self::Indexed(vec![])
    }

    /// Insert or replace a key, switching to sparse storage if the key leaves a gap.
    pub fn insert(&mut self, node: NodeId, value: T) {
        match self {
            Self::Indexed(values) if node.val() < values.len() => values[node.val()] = value,
            Self::Indexed(values) if node.val() == values.len() => values.push(value),
            Self::Indexed(values) => {
                let mut mapped: HashMap<_, _> = std::mem::take(values)
                    .into_iter()
                    .enumerate()
                    .map(|(index, old)| (NodeId::from(index), old))
                    .collect();
                mapped.insert(node, value);
                *self = Self::Mapped(mapped);
            }
            Self::Mapped(values) => {
                values.insert(node, value);
            }
        }
    }

    pub fn empty_mapped() -> Self {
        Self::Mapped(HashMap::new())
    }

    pub fn new(len: usize, val: T) -> Self {
        Self::Indexed(vec![val;len])
    }

    pub fn iter(&self) -> MaybeIndexedMapIterator<'_,T> {
        match self {
            MaybeIndexedMap::Indexed(v) => {
                MaybeIndexedMapIterator::new_indexed(v.iter())
            }
            MaybeIndexedMap::Mapped(m) => {
                MaybeIndexedMapIterator::new_mapped(m.iter())
            }
        }
    }

    pub fn get(&self, node: NodeId) -> Option<&T> {
        match self {
            Self::Indexed(values) => values.get(node.val()),
            Self::Mapped(values) => values.get(&node),
        }
    }

    pub fn get_mut(&mut self, node: NodeId) -> Option<&mut T> {
        match self {
            Self::Indexed(values) => values.get_mut(node.val()),
            Self::Mapped(values) => values.get_mut(&node),
        }
    }

    /// Borrow a contiguous range from the indexed representation.
    pub fn get_range(&self, range: Range<NodeId>) -> Option<&[T]> {
        match self {
            Self::Indexed(values) => values.get(range.start.val()..range.end.val()),
            Self::Mapped(_) => None,
        }
    }

    /// Mutably borrow a contiguous range from the indexed representation.
    pub fn get_range_mut(&mut self, range: Range<NodeId>) -> Option<&mut [T]> {
        match self {
            Self::Indexed(values) => values.get_mut(range.start.val()..range.end.val()),
            Self::Mapped(_) => None,
        }
    }

    /// Copy the entries from `other`, replacing equal keys.
    pub fn extend(&mut self, other: &MaybeIndexedMap<T>) {
        if let Self::Indexed(values) = self {
            match other {
                Self::Indexed(other_values) => {
                    let shared = values.len().min(other_values.len());
                    values[..shared].clone_from_slice(&other_values[..shared]);
                    values.extend_from_slice(&other_values[shared..]);
                    return;
                }
                Self::Mapped(other_values)
                    if other_values.keys().all(|id| id.val() < values.len()) =>
                {
                    for (&id, value) in other_values {
                        values[id.val()] = value.clone();
                    }
                    return;
                }
                Self::Mapped(_) => {}
            }
        }

        if let Self::Indexed(values) = self {
            let mapped = std::mem::take(values)
                .into_iter()
                .enumerate()
                .map(|(index, value)| (NodeId::from(index), value))
                .collect();
            *self = Self::Mapped(mapped);
        }
        if let Self::Mapped(values) = self {
            values.extend(other.iter().map(|(id, value)| (id, value.clone())));
        }
    }

    pub fn contains(&self, node: NodeId) -> bool {
        self.get(node).is_some()
    }

    /// Remove a node without changing the identities of remaining nodes.
    pub fn remove(&mut self, node: NodeId) {
        match self {
            Self::Indexed(values) if node.val() < values.len() => {
                if node.val() == values.len() - 1 {
                    values.pop();
                } else {
                    let remaining = std::mem::take(values)
                        .into_iter()
                        .enumerate()
                        .filter(|&(index, _)| index != node.val())
                        .map(|(index, value)| (NodeId::from(index), value))
                        .collect();
                    *self = Self::Mapped(remaining);
                }
            }
            Self::Indexed(_) => {}
            Self::Mapped(values) => {
                values.remove(&node);
            }
        }
    }

    pub fn fill(&mut self, val: T) {
        match self {
            MaybeIndexedMap::Indexed(v) => {
                v.fill(val);
            }
            MaybeIndexedMap::Mapped(m) => {
                m.values_mut().for_each(|v| *v = val.clone());
            }
        }
    }

    pub fn reserve(&mut self, len: usize) {
        match self {
            MaybeIndexedMap::Indexed(v) => {
                v.reserve(len);
            }
            MaybeIndexedMap::Mapped(m) => {
                m.reserve(len);
            }
        }
    }

    /// Replace the entries with the dense keys `0..len` using the same storage representation.
    pub fn refill(&mut self, len: usize, val: T) {
        match self {
            Self::Indexed(values) => {
                values.clear();
                values.resize(len, val);
            }
            Self::Mapped(values) => {
                values.clear();
                values.reserve(len);
                values.extend((0..len).map(|index| (NodeId::from(index), val.clone())));
            }
        }
    }

    pub fn clear(&mut self) {

        match self {
            MaybeIndexedMap::Indexed(v) => {
                v.clear();
            }
            MaybeIndexedMap::Mapped(m) => {
                m.clear();
            }
        }
    }

    pub fn len(&self) -> usize {
        match self {
            MaybeIndexedMap::Indexed(v) => {
                v.len()
            }
            MaybeIndexedMap::Mapped(m) => {
                m.len()
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn keys(&self) -> Vec<NodeId> 
    {
        match self {
            MaybeIndexedMap::Indexed(v) => (0..v.len()).map(|x| nodeid![x]).collect(),
            MaybeIndexedMap::Mapped(m)  => m.keys().copied().collect(),
        }
    }
}

impl<T: Clone> Default for MaybeIndexedMap<T> {

    fn default() -> Self {
        Self::Mapped(HashMap::new())
    }
}

impl<T: Clone> Index<NodeId> for MaybeIndexedMap<T> {

    type Output = T;

    fn index(&self, idx: NodeId) -> &Self::Output {

        match self {
            MaybeIndexedMap::Indexed(v) => {
                &v[idx.val()]
            }
            MaybeIndexedMap::Mapped(m) => {
                &m[&idx]
            }
        }
    }
}

impl<T: Clone + Default> IndexMut<NodeId> for MaybeIndexedMap<T> {

    fn index_mut(&mut self, idx: NodeId) 
    -> &mut Self::Output 
    {
        match self {
            MaybeIndexedMap::Indexed(ref mut v) => {
                &mut v[idx.val()]
            }
            MaybeIndexedMap::Mapped(ref mut m) => m.entry(idx).or_default(),
        }
    }
}

impl<T: Clone> Index<Range<NodeId>> for MaybeIndexedMap<T> {

    type Output = [T];

    fn index(&self, range: Range<NodeId>) -> &Self::Output {
        self.get_range(range).expect("range indexing requires a valid contiguous range in indexed storage")
    }
}

impl<T: Clone> IndexMut<Range<NodeId>> for MaybeIndexedMap<T> {

    fn index_mut(&mut self, range: Range<NodeId>) -> &mut Self::Output {
        self.get_range_mut(range).expect("range indexing requires a valid contiguous range in indexed storage")
    }
}

impl MaybeIndexedMap<f64> {

    pub fn halve(&mut self) {
        match self {
            MaybeIndexedMap::Indexed(v) => {
                for item in v.iter_mut() {
                    *item /= 2.0;
                }
            }
            MaybeIndexedMap::Mapped(m) => {
                for v in m.values_mut() {
                    *v /= 2.0;
                }
            }
        }
    }
}
