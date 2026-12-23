//! The operational semantics of p-code, independent of how program state is represented.
//!
//! A type of values (e.g. a z3 bit-vector) gives meaning to each operator by implementing
//! [`PcodeValue`]. [`eval`] then computes the result of a [`PcodeOperation`] given only a way to
//! read its operands. Everything else (where operands are read from, where the result is
//! written, memory accesses, control flow) is left to the caller.

use jingle_sleigh::{BinaryOp, PcodeOperation, UnaryOp, VarNode};

/// A domain of values over which p-code operators can be evaluated.
///
/// All sizes are in bytes. Methods return `None` for operators the domain does not model.
pub trait PcodeValue: Sized {
    fn unary(op: UnaryOp, a: &Self, out_size: usize) -> Option<Self>;

    fn binary(op: BinaryOp, a: &Self, b: &Self, out_size: usize) -> Option<Self>;

    /// Drops the low `low_bytes` bytes of `a`, then truncates or zero-extends to `out_size`
    fn subpiece(a: &Self, low_bytes: usize, out_size: usize) -> Option<Self>;
}

/// Evaluates the value that `op` writes to its output, obtaining operands (in order) from `read`.
///
/// Yields `Ok(None)` if `op` does not compute a value from its direct inputs (loads, stores,
/// calls and control flow) or if `V` does not model it. Errors from `read` are passed through.
pub fn eval<V: PcodeValue, E>(
    op: &PcodeOperation,
    mut read: impl FnMut(&VarNode) -> Result<V, E>,
) -> Result<Option<V>, E> {
    Ok(match op {
        PcodeOperation::Copy { input, .. } => Some(read(input)?),
        PcodeOperation::Unary { op, output, input } => V::unary(*op, &read(input)?, output.size()),
        PcodeOperation::Binary {
            op,
            output,
            input0,
            input1,
        } => {
            let a = read(input0)?;
            let b = read(input1)?;
            V::binary(*op, &a, &b, output.size())
        }
        // sleigh asserts that input1 is a constant
        PcodeOperation::SubPiece {
            output,
            input0,
            input1,
        } => V::subpiece(&read(input0)?, input1.offset() as usize, output.size()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::valuation::Value;
    use crate::modeling::machine::memory::MemoryState;
    use jingle_sleigh::{IndirectVarNode, SleighArchInfo, SleighEndianness, SpaceInfo, SpaceType};
    use std::rc::Rc;
    use z3::ast::{Ast, BV};
    use z3::{SatResult, Solver};

    fn arch() -> SleighArchInfo {
        let space = |name: &str, index, _type| SpaceInfo {
            name: name.to_string(),
            index,
            index_size_bytes: 8,
            word_size_bytes: 1,
            _type,
            endianness: SleighEndianness::Little,
        };
        SleighArchInfo::new(
            "test:LE:64:default".to_string(),
            std::iter::empty(),
            vec![
                space("const", 0, SpaceType::IPTR_CONSTANT),
                space("ram", 1, SpaceType::IPTR_PROCESSOR),
                space("register", 2, SpaceType::IPTR_PROCESSOR),
            ]
            .into_iter(),
            1,
            vec![],
        )
    }

    fn reg(offset: u64, size: usize) -> VarNode {
        VarNode::new(offset, size, 2u32)
    }

    fn unary_out_size(op: UnaryOp) -> usize {
        match op {
            UnaryOp::IntZExt | UnaryOp::IntSExt => 4,
            UnaryOp::PopCount | UnaryOp::LzCount => 1,
            _ => 2,
        }
    }

    fn binary_out_size(op: BinaryOp) -> usize {
        use BinaryOp::*;
        match op {
            IntEqual | IntNotEqual | IntLess | IntLessEqual | IntSignedLess
            | IntSignedLessEqual | IntCarry | IntSignedCarry | IntSignedBorrow => 1,
            Piece => 4,
            _ => 2,
        }
    }

    /// One instance of every operation with direct inputs and output
    fn direct_ops() -> Vec<PcodeOperation> {
        let (a, b) = (reg(0, 2), reg(8, 2));
        let unary = UnaryOp::ALL.iter().map(|&op| PcodeOperation::Unary {
            op,
            output: reg(0x40, unary_out_size(op)),
            input: a,
        });
        let binary = BinaryOp::ALL.iter().map(|&op| PcodeOperation::Binary {
            op,
            output: reg(0x40, binary_out_size(op)),
            input0: a,
            input1: b,
        });
        unary
            .chain(binary)
            .chain([
                PcodeOperation::Copy {
                    input: a,
                    output: reg(0x40, 2),
                },
                PcodeOperation::SubPiece {
                    output: reg(0x40, 1),
                    input0: a,
                    input1: VarNode::new_const(1, 4u32),
                },
            ])
            .collect()
    }

    fn assert_equivalent(op: &PcodeOperation, a: &BV, b: &BV) {
        let solver = Solver::new();
        solver.assert(a.eq(b).not());
        assert_eq!(solver.check(), SatResult::Unsat, "encoding differs: {op}");
    }

    #[test]
    fn memory_state_encodes_eval() {
        let init = MemoryState::fresh(arch());
        for op in direct_ops() {
            let Some(expected) = eval::<BV, _>(&op, |vn| init.read(vn)).unwrap() else {
                assert!(init.apply(&op).is_err(), "should be unmodeled: {op}");
                continue;
            };
            let actual = init.apply(&op).unwrap().read(op.output().unwrap());
            assert_equivalent(&op, &expected, &actual.unwrap());
        }
    }

    #[test]
    fn memory_state_moves_data_for_load_and_store() {
        let mem = IndirectVarNode::new(reg(0x10, 8), 2u32, 1u32);
        let load = PcodeOperation::Load {
            input: mem.clone(),
            output: reg(0x40, 2),
        };
        let store = PcodeOperation::Store {
            output: mem,
            input: reg(0, 2),
        };
        for op in [load, store] {
            let init = MemoryState::fresh(arch());
            let end = init.apply(&op).unwrap();
            let input = init.read(op.inputs().remove(0)).unwrap();
            assert_equivalent(&op, &input, &end.read(op.output().unwrap()).unwrap());
        }
    }

    /// Wherever the valuation domain folds an operation on constants to a constant, it must be
    /// the same constant that the SMT semantics give.
    #[test]
    fn valuation_agrees_with_smt_on_constants() {
        let mut folded = std::collections::HashSet::new();
        let mut mismatches = vec![];
        for op in direct_ops() {
            let samples: &[u64] = match op {
                PcodeOperation::Unary {
                    op: UnaryOp::BoolNegate,
                    ..
                }
                | PcodeOperation::Binary {
                    op: BinaryOp::BoolAnd | BinaryOp::BoolOr | BinaryOp::BoolXor,
                    ..
                } => &[0, 1],
                _ => &[0, 1, 5, 17, 0x7fff, 0x8000, 0xff80, 0xffff],
            };
            for &x in samples {
                for &y in samples {
                    let pick = |vn: &VarNode| if vn.offset() == 0 { x } else { y };
                    let bv = eval(&op, |vn| {
                        Ok::<_, ()>(BV::from_u64(pick(vn), vn.size() as u32 * 8))
                    });
                    let value = eval(&op, |vn| {
                        Ok::<_, ()>(Rc::new(Value::const_(pick(vn) as i64, vn.size())))
                    });
                    let (Some(bv), Some(value)) = (bv.unwrap(), value.unwrap()) else {
                        continue;
                    };
                    let Some(actual) = value.simplify().as_const_value() else {
                        continue;
                    };
                    folded.insert(op.opcode().to_string());
                    let bits = bv.get_size();
                    let actual = actual as u64 & (u64::MAX >> (64 - bits));
                    let expected = bv.simplify().as_u64().unwrap();
                    if actual != expected {
                        mismatches.push(format!(
                            "{op} on {x:#x}, {y:#x}: smt {expected:#x}, valuation {actual:#x}"
                        ));
                    }
                }
            }
        }
        assert!(folded.len() > 15, "too few folded: {folded:?}");
        assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    }
}
