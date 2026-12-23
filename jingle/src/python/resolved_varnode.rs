use crate::varnode::{ResolvedIndirectVarNode, ResolvedVarnode};
use jingle_sleigh::{SleighArchInfo, VarNode};
use pyo3::pyclass;
use std::fmt::{Display, Formatter};

#[derive(Clone)]
pub enum PythonResolvedVarNodeInner {
    Direct(VarNode, SleighArchInfo),
    Indirect(ResolvedIndirectVarNode, SleighArchInfo),
}
#[derive(Clone)]
#[pyclass(unsendable, str, from_py_object, name = "ResolvedVarNode")]
pub struct PythonResolvedVarNode {
    pub inner: ResolvedVarnode,
    info: SleighArchInfo,
}

impl Display for PythonResolvedVarNode {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        Display::fmt(&self.info.display(&self.inner), f)
    }
}

impl PythonResolvedVarNode {
    pub fn new(inner: ResolvedVarnode, info: &SleighArchInfo) -> Self {
        Self {
            inner,
            info: info.clone(),
        }
    }
}
