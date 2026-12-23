pub mod branch;
mod op;
pub mod op_ref;
pub(crate) mod parse;
pub use op::{BinaryOp, UnaryOp};
pub use op_ref::PcodeOpRef;

use crate::context::CallInfo;
use crate::pcode::PcodeOperation::{
    Binary, Branch, BranchInd, CBranch, CPoolRef, Call, CallInd, CallOther, Copy, Extract,
    Fallthrough, Insert, Load, New, PtrAdd, Return, Store, SubPiece, Unary,
};

use crate::GeneralizedVarNode;
use crate::ffi::instruction::bridge::RawPcodeOp;
pub use crate::ffi::opcode::OpCode;
use crate::varnode::{IndirectVarNode, VarNode};
use serde::{Deserialize, Serialize};
use std::fmt::{Debug, Display, Formatter, LowerHex};

#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum PcodeOperation {
    Copy {
        input: VarNode,
        output: VarNode,
    },
    Load {
        input: IndirectVarNode,
        output: VarNode,
    },
    Store {
        output: IndirectVarNode,
        input: VarNode,
    },
    Branch {
        input: VarNode,
    },
    /// An alias for [PcodeOperation::Branch] indicating
    /// instruction fall-through
    Fallthrough {
        input: VarNode,
    },
    CBranch {
        /// The Branch Destination
        input0: VarNode,
        /// A Boolean [VarNode] indicating whether to take the branch
        input1: VarNode,
    },
    BranchInd {
        input: IndirectVarNode,
    },
    Call {
        dest: VarNode,
        call_info: Option<Box<CallInfo>>,
    },
    /// We're only dealing with raw pcode so this can only have one input
    CallInd {
        input: IndirectVarNode,
    },
    CallOther {
        output: Option<VarNode>,
        inputs: Vec<VarNode>,
        call_info: Option<Box<CallInfo>>,
    },
    Return {
        input: IndirectVarNode,
    },
    /// An operation computing `output` from the value of a single input
    Unary {
        op: UnaryOp,
        output: VarNode,
        input: VarNode,
    },
    /// An operation computing `output` from the values of two inputs
    Binary {
        op: BinaryOp,
        output: VarNode,
        input0: VarNode,
        input1: VarNode,
    },
    /// Drops the low `input1` bytes of `input0`
    SubPiece {
        output: VarNode,
        input0: VarNode,
        /// Must be a constant
        input1: VarNode,
    },
    PtrAdd {
        output: VarNode,
        input0: VarNode,
        input1: VarNode,
        /// Must be a constant
        input2: u16,
    },
    CPoolRef {
        input0: VarNode,
        input1: VarNode,
        inputs: Vec<VarNode>,
        output: VarNode,
    },
    New {
        output: VarNode,
        input: VarNode,
        size: Option<VarNode>,
    },
    Insert {
        output: VarNode,
        input0: VarNode,
        input1: VarNode,
        /// Must be a constant
        position: u8,
        /// Must be a constant
        size: u8,
    },
    Extract {
        output: VarNode,
        input0: VarNode,
        /// Must be a constant
        position: u8,
        /// Must be a constant
        size: u8,
    },
}

impl PcodeOperation {
    pub fn opcode(&self) -> OpCode {
        OpCode::from(self)
    }
    pub fn terminates_block(&self) -> bool {
        matches!(
            self,
            Call { .. }
                | CallOther { .. }
                | CallInd { .. }
                | Return { .. }
                | Branch { .. }
                | BranchInd { .. }
                | CBranch { .. }
        )
    }

    pub fn has_fallthrough(&self) -> bool {
        !matches!(self, Return { .. } | Branch { .. } | BranchInd { .. })
    }

    pub fn inputs(&self) -> Vec<GeneralizedVarNode> {
        match self {
            Copy { input, .. } => {
                vec![input.into()]
            }
            Load { input, .. } => {
                vec![input.into()]
            }
            Store { input, .. } => {
                vec![input.into()]
            }
            Branch { input, .. } => {
                vec![input.into()]
            }
            Fallthrough { input, .. } => {
                vec![input.into()]
            }
            CBranch { input0, input1, .. } => {
                vec![input0.into(), input1.into()]
            }
            BranchInd { input, .. } => {
                vec![input.into()]
            }
            Call { dest, .. } => {
                let b = vec![GeneralizedVarNode::from(dest)];
                b
            }
            CallInd { input, .. } => {
                vec![input.into()]
            }
            CallOther { inputs, .. } => {
                let args: Vec<_> = inputs.iter().map(|i| i.into()).collect();

                args
            }
            Return { input, .. } => {
                vec![input.into()]
            }
            Unary { input, .. } => {
                vec![input.into()]
            }
            Binary { input0, input1, .. } => {
                vec![input0.into(), input1.into()]
            }
            SubPiece { input0, input1, .. } => {
                vec![input0.into(), input1.into()]
            }
            PtrAdd { input0, input1, .. } => {
                vec![input0.into(), input1.into()]
            }
            CPoolRef { input0, input1, .. } => {
                vec![input0.into(), input1.into()]
            }
            New { input, .. } => {
                vec![input.into()]
            }
            Insert { input0, input1, .. } => {
                vec![input0.into(), input1.into()]
            }
            Extract { input0, .. } => {
                vec![input0.into()]
            }
        }
    }
    pub fn output(&self) -> Option<GeneralizedVarNode> {
        match self {
            Copy { output, .. } => Some(GeneralizedVarNode::from(output)),
            Load { output, .. } => Some(GeneralizedVarNode::from(output)),
            Store { output, .. } => Some(GeneralizedVarNode::from(output)),
            Branch { .. } => None,
            Fallthrough { .. } => None,
            CBranch { .. } => None,
            BranchInd { .. } => None,
            Call { .. } => None,
            CallInd { .. } => None,
            CallOther { output, .. } => (*output).map(GeneralizedVarNode::from),
            Return { .. } => None,
            Unary { output, .. } => Some(GeneralizedVarNode::from(output)),
            Binary { output, .. } => Some(GeneralizedVarNode::from(output)),
            SubPiece { output, .. } => Some(GeneralizedVarNode::from(output)),
            PtrAdd { output, .. } => Some(GeneralizedVarNode::from(output)),
            CPoolRef { output, .. } => Some(GeneralizedVarNode::from(output)),
            New { output, .. } => Some(GeneralizedVarNode::from(output)),
            Insert { output, .. } => Some(GeneralizedVarNode::from(output)),
            Extract { output, .. } => Some(GeneralizedVarNode::from(output)),
        }
    }
}

impl TryFrom<RawPcodeOp> for PcodeOperation {
    type Error = ();
    fn try_from(value: RawPcodeOp) -> Result<Self, Self::Error> {
        macro_rules! one_in {
            ($op:tt) => {
                $op {
                    input: VarNode::from(&value.inputs[0]),
                }
            };
        }

        macro_rules! one_in_indirect {
            ($op:tt) => {
                $op {
                    input: IndirectVarNode::new(
                        VarNode::from(&value.inputs[0]),
                        value.space.getAddrSize(),
                        value.space.getIndex(),
                    ),
                }
            };
        }

        macro_rules! two_in {
            ($op:tt) => {
                $op {
                    input0: VarNode::from(&value.inputs[0]),
                    input1: VarNode::from(&value.inputs[1]),
                }
            };
        }
        macro_rules! one_in_one_out {
            ($op:tt) => {
                $op {
                    output: VarNode::from(value.output),
                    input: VarNode::from(&value.inputs[0]),
                }
            };
        }
        macro_rules! two_in_one_out {
            ($op:tt) => {
                $op {
                    output: VarNode::from(value.output),
                    input0: VarNode::from(&value.inputs[0]),
                    input1: VarNode::from(&value.inputs[1]),
                }
            };
        }
        let o = match value.op {
            OpCode::CPUI_COPY => one_in_one_out!(Copy),
            OpCode::CPUI_LOAD => {
                let space_id = value.inputs[0].offset;
                let space = value.inputs[0]
                    .space
                    .getManager()
                    .getSpaceFromPointer(space_id);
                let output = VarNode::from(&value.output);
                Load {
                    input: IndirectVarNode::new(
                        VarNode::from(&value.inputs[1]),
                        output.size(),
                        space.getIndex(),
                    ),
                    output: value.output.into(),
                }
            }
            OpCode::CPUI_STORE => {
                let space_id = value.inputs[0].offset;
                let space = value.inputs[0]
                    .space
                    .getManager()
                    .getSpaceFromPointer(space_id);
                let input = VarNode::from(&value.inputs[2]);
                Store {
                    output: IndirectVarNode::new(
                        VarNode::from(&value.inputs[1]),
                        input.size(),
                        space.getIndex(),
                    ),
                    input,
                }
            }
            OpCode::CPUI_BRANCH => one_in!(Branch),
            OpCode::CPUI_CBRANCH => two_in!(CBranch),
            OpCode::CPUI_BRANCHIND => one_in_indirect!(BranchInd),
            OpCode::CPUI_CALL => Call {
                dest: VarNode::from(&value.inputs[0]),
                call_info: None,
            },
            OpCode::CPUI_CALLIND => one_in_indirect!(CallInd),
            OpCode::CPUI_CALLOTHER => {
                let output = match value.has_output {
                    true => Some(value.output.into()),
                    false => None,
                };
                //let inputs: Vec<VarNode> = Vec::with_capacity(value.inputs.len());
                let inputs: Vec<VarNode> = value.inputs.iter().map(|i| i.into()).collect();
                CallOther {
                    inputs,
                    output,
                    call_info: None,
                }
            }
            OpCode::CPUI_RETURN => one_in_indirect!(Return),
            OpCode::CPUI_SUBPIECE => two_in_one_out!(SubPiece),
            OpCode::CPUI_PTRADD => PtrAdd {
                output: VarNode::from(value.output),
                input0: VarNode::from(&value.inputs[0]),
                input1: VarNode::from(&value.inputs[1]),
                input2: value.inputs[2].offset as u16,
            },
            OpCode::CPUI_CPOOLREF => CPoolRef {
                output: VarNode::from(value.output),
                input0: VarNode::from(&value.inputs[0]),
                input1: VarNode::from(&value.inputs[1]),
                // todo: actually parse out extra args. This never happens in raw pcode so punting for now.
                inputs: Vec::new(),
            },
            OpCode::CPUI_NEW => New {
                output: VarNode::from(value.output),
                input: VarNode::from(&value.inputs[0]),
                size: value.inputs.get(1).map(VarNode::from),
            },
            OpCode::CPUI_INSERT => Insert {
                output: VarNode::from(value.output),
                input0: VarNode::from(&value.inputs[0]),
                input1: VarNode::from(&value.inputs[1]),
                position: value.inputs[2].offset as u8,
                size: value.inputs[3].offset as u8,
            },
            OpCode::CPUI_ZPULL => Extract {
                output: VarNode::from(value.output),
                input0: VarNode::from(&value.inputs[0]),
                position: value.inputs[1].offset as u8,
                size: value.inputs[2].offset as u8,
            },
            opcode => {
                if let Some(op) = UnaryOp::from_opcode(opcode) {
                    Unary {
                        op,
                        output: VarNode::from(value.output),
                        input: VarNode::from(&value.inputs[0]),
                    }
                } else if let Some(op) = BinaryOp::from_opcode(opcode) {
                    Binary {
                        op,
                        output: VarNode::from(value.output),
                        input0: VarNode::from(&value.inputs[0]),
                        input1: VarNode::from(&value.inputs[1]),
                    }
                } else {
                    // Sleigh should not be emitting any other values.
                    unreachable!()
                }
            }
        };
        Ok(o)
    }
}

impl From<&PcodeOperation> for OpCode {
    fn from(value: &PcodeOperation) -> Self {
        match value {
            Copy { .. } => OpCode::CPUI_COPY,
            Load { .. } => OpCode::CPUI_LOAD,
            Store { .. } => OpCode::CPUI_STORE,
            Branch { .. } => OpCode::CPUI_BRANCH,
            // Fallthrough is not a "true" pcode operation
            // it is our own pseudo operation used to flag
            // certain extra branch instructions we emit
            // as instruction fallthrough
            Fallthrough { .. } => OpCode::CPUI_BRANCH,
            CBranch { .. } => OpCode::CPUI_CBRANCH,
            BranchInd { .. } => OpCode::CPUI_BRANCHIND,
            Call { .. } => OpCode::CPUI_CALL,
            CallInd { .. } => OpCode::CPUI_CALLIND,
            CallOther { .. } => OpCode::CPUI_CALLOTHER,
            Return { .. } => OpCode::CPUI_RETURN,
            Unary { op, .. } => (*op).into(),
            Binary { op, .. } => (*op).into(),
            SubPiece { .. } => OpCode::CPUI_SUBPIECE,
            PtrAdd { .. } => OpCode::CPUI_PTRADD,
            CPoolRef { .. } => OpCode::CPUI_CPOOLREF,
            New { .. } => OpCode::CPUI_NEW,
            Insert { .. } => OpCode::CPUI_INSERT,
            Extract { .. } => OpCode::CPUI_ZPULL,
        }
    }
}

impl Display for PcodeOperation {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        if let Some(out) = self.output() {
            write!(f, "{out} = ")?;
        }
        write!(f, "{} ", self.opcode())?;
        let i: Vec<_> = self.inputs().iter().map(|ff| format!("{ff}")).collect();
        write!(f, "{}", i.join(", "))
    }
}

impl LowerHex for PcodeOperation {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        if let Some(out) = self.output() {
            write!(f, "{out:x} = ")?;
        }
        write!(f, "{} ", self.opcode())?;
        let i: Vec<_> = self.inputs().iter().map(|ff| format!("{ff:x}")).collect();
        write!(f, "{}", i.join(", "))
    }
}

impl Display for OpCode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let s = format!("{self:?}");
        write!(f, "{}", s.as_str().get(5..).unwrap())
    }
}
