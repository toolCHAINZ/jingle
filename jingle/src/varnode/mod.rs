use jingle_sleigh::{SleighArchInfo, VarNode};
use std::fmt::{Display, Formatter};
use std::hash::Hash;
use z3::ast::{Ast, BV};
use z3::{Context, Translate};

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct ResolvedIndirectVarNode {
    pub pointer_space_idx: usize,
    pub pointer: BV,
    pub pointer_location: VarNode,
    pub access_size_bytes: usize,
}

unsafe impl Translate for ResolvedIndirectVarNode {
    fn translate(&self, dest: &Context) -> Self {
        Self {
            pointer_location: self.pointer_location,
            pointer_space_idx: self.pointer_space_idx,
            access_size_bytes: self.access_size_bytes,
            pointer: self.pointer.translate(dest),
        }
    }
}
/// This represents a general varnode that has been evaluated in a sequence of instructions.
/// What distinguishes this from a regular VarNode is that, in the case of indirect varnodes,
/// the pointer value has been already evaluated
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub enum ResolvedVarnode {
    Direct(VarNode),
    Indirect(ResolvedIndirectVarNode),
}

impl Display for ResolvedIndirectVarNode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let arch = SleighArchInfo::current();
        let pointer = self.pointer.simplify();
        match arch
            .as_ref()
            .and_then(|a| a.get_space(self.pointer_space_idx))
        {
            Some(space) => write!(f, "{}({pointer})", space.name),
            None => write!(
                f,
                "*{}[ {pointer} ]:{}",
                self.pointer_space_idx, self.access_size_bytes
            ),
        }
    }
}

impl Display for ResolvedVarnode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ResolvedVarnode::Direct(d) => Display::fmt(d, f),
            ResolvedVarnode::Indirect(i) => Display::fmt(i, f),
        }
    }
}

impl From<VarNode> for ResolvedVarnode {
    fn from(value: VarNode) -> Self {
        Self::Direct(value)
    }
}

unsafe impl Translate for ResolvedVarnode {
    fn translate(&self, dest: &Context) -> Self {
        match self {
            ResolvedVarnode::Direct(a) => ResolvedVarnode::Direct(*a),
            ResolvedVarnode::Indirect(i) => ResolvedVarnode::Indirect(i.translate(dest)),
        }
    }
}
