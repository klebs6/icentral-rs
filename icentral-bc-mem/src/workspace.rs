// ---------------- [ File: icentral-bc-mem/src/workspace.rs ]
crate::ix!();

pub struct BcMemWorkspace {
    name:        String,
    new_parents: ParentsMap,
    new_sigmas:  SigmaMap,
    level_vec:   Vec<Vec<NodeId>>,
    stack_buffer: Vec<NodeId>,
}

impl Named for BcMemWorkspace {
    fn name(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.name)
    }
}

impl CreateNamedEmpty for BcMemWorkspace {

    fn empty(name: &str) -> Self {

        let new_parents_name = name![name, "new_parents"];
        let new_sigmas_name  = name![name, "new_sigmas"];

        Self {
            name:        name.to_owned(),
            new_parents: ParentsMap::empty_mapped(new_parents_name),
            new_sigmas:  SigmaMap::empty_mapped(new_sigmas_name),
            level_vec:   vec![],
            stack_buffer: Vec::new(),
        }
    }
}

impl BcMemWorkspace {

    pub fn stack_buffer_mut(&mut self) -> &mut Vec<NodeId> {
        &mut self.stack_buffer
    }

    pub fn push_level(&mut self, lvl: Vec<NodeId>) {
        self.level_vec.push(lvl);
    }

    pub fn level_push(&mut self, idx: usize, id: NodeId) {
        self.level_vec[idx].push(id);
    }

    pub fn level_pop(&mut self, idx: usize) 
        -> Option<NodeId> 
    {
        self.level_vec[idx].pop()
    }

    pub fn level_vec_len(&self) -> usize {
        self.level_vec.len()
    }

    pub fn level_vec_resize_default(&mut self,n: usize) {
        self.level_vec.resize(n,default!());
    }

    pub fn set_new_sigmas_from(&mut self, other: &SigmaMap) {
        self.new_sigmas = other.clone();
    }

    pub fn new_sigmas(&self) -> &SigmaMap {
        &self.new_sigmas
    }
}

delegate_to_sigmas!{BcMemWorkspace; new_sigmas}
delegate_to_parents!{BcMemWorkspace; new_parents}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_buckets_and_reverse_order_are_independent() {
        let mut workspace = BcMemWorkspace::empty("reuse");
        let node = NodeId::from(8);
        workspace.level_vec_resize_default(3);
        workspace.level_push(2, node);
        workspace.stack_buffer_mut().push(node);

        assert_eq!(workspace.level_pop(2), Some(node));
        assert_eq!(workspace.level_pop(2), None);
        workspace.level_vec_resize_default(1);
        workspace.level_vec_resize_default(3);
        assert_eq!(workspace.level_pop(2), None);
        assert_eq!(workspace.stack_buffer_mut().as_slice(), &[node]);
    }
}
