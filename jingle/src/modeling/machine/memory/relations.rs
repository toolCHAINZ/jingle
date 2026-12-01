use crate::JingleError;
use crate::modeling::expression::{
    ShiftKind, bool_to_bv, int_carry, int_notequal, int_sborrow, int_scarry, lzcount, popcount,
    shift, subpiece,
};
use crate::modeling::machine::memory::MemoryState;
use jingle_sleigh::PcodeOperation;
use jingle_sleigh::context::{ModelingBehavior, SideEffect};
use z3::ast::BV;

impl MemoryState {
    pub fn apply(&self, op: &PcodeOperation) -> Result<Self, JingleError> {
        let mut final_state = self.clone();
        match &op {
            PcodeOperation::Copy { input, output } => {
                let val = self.read(input)?;
                final_state.write(output, val)?;
            }
            PcodeOperation::IntZExt { input, output } => {
                let diff = (output.size() - input.size()) as u32;
                let val = self.read(input)?;
                let zext = val.zero_ext(diff * 8);
                final_state.write(output, zext)?;
            }
            PcodeOperation::IntSExt { input, output } => {
                let diff = (output.size() - input.size()) as u32;
                let val = self.read(input)?;
                let zext = val.sign_ext(diff * 8);
                final_state.write(output, zext)?;
            }
            PcodeOperation::Store { output, input } => {
                // read the input we need to STORE
                let bv = self.read(input)?;
                // write the input to the proper space, at the offset we read
                final_state.write(output, bv)?;
            }
            PcodeOperation::Load { input, output } => {
                // read the input we need to LOAD
                let bv = self.read(input)?;
                // read the stored offset for the LOAD destination
                // write the loaded input to the output
                final_state.write(output, bv)?;
            }
            PcodeOperation::IntAdd {
                input0,
                input1,
                output,
            } => {
                let bv1 = self.read(input0)?;
                let bv2 = self.read(input1)?;
                let add = bv1 + bv2;
                final_state.write(output, add)?;
            }
            PcodeOperation::IntSub {
                input0,
                input1,
                output,
            } => {
                let bv1 = self.read(input0)?;
                let bv2 = self.read(input1)?;
                let sub = bv1 - bv2;
                final_state.write(output, sub)?;
            }
            PcodeOperation::IntAnd {
                input0,
                input1,
                output,
            } => {
                let bv1 = self.read(input0)?;
                let bv2 = self.read(input1)?;
                let and = bv1.bvand(&bv2);
                final_state.write(output, and)?;
            }
            PcodeOperation::IntXor {
                input0,
                input1,
                output,
            } => {
                let bv1 = self.read(input0)?;
                let bv2 = self.read(input1)?;
                let and = bv1.bvxor(&bv2);
                final_state.write(output, and)?;
            }
            PcodeOperation::IntOr {
                input0,
                input1,
                output,
            } => {
                let bv1 = self.read(input0)?;
                let bv2 = self.read(input1)?;
                let or = bv1.bvor(&bv2);
                final_state.write(output, or)?;
            }
            PcodeOperation::IntNegate { input, output } => {
                let a = self.read(input)?;
                final_state.write(output, a.bvnot())?;
            }
            PcodeOperation::IntMult {
                input0,
                input1,
                output,
            } => {
                let bv1 = self.read(input0)?;
                let bv2 = self.read(input1)?;
                let mul = bv1.bvmul(&bv2);
                final_state.write(output, mul)?;
            }
            PcodeOperation::IntDiv {
                input0,
                input1,
                output,
            } => {
                let bv1 = self.read(input0)?;
                let bv2 = self.read(input1)?;
                let mul = bv1.bvudiv(&bv2);
                final_state.write(output, mul)?;
            }
            PcodeOperation::IntSignedDiv {
                input0,
                input1,
                output,
            } => {
                let bv1 = self.read(input0)?;
                let bv2 = self.read(input1)?;
                let mul = bv1.bvsdiv(&bv2);
                final_state.write(output, mul)?;
            }
            PcodeOperation::IntRem {
                input0,
                input1,
                output,
            } => {
                let bv1 = self.read(input0)?;
                let bv2 = self.read(input1)?;
                let mul = bv1.bvurem(&bv2);
                final_state.write(output, mul)?;
            }
            PcodeOperation::IntSignedRem {
                input0,
                input1,
                output,
            } => {
                let bv1 = self.read(input0)?;
                let bv2 = self.read(input1)?;
                let mul = bv1.bvsrem(&bv2);
                final_state.write(output, mul)?;
            }
            PcodeOperation::IntRightShift {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(output, shift(&a, &b, ShiftKind::LogicalRight))?;
            }
            PcodeOperation::IntSignedRightShift {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(output, shift(&a, &b, ShiftKind::ArithmeticRight))?;
            }
            PcodeOperation::IntLeftShift {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(output, shift(&a, &b, ShiftKind::Left))?;
            }
            PcodeOperation::IntCarry {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(
                    output,
                    bool_to_bv(&int_carry(&a, &b), output.size() as u32 * 8),
                )?;
            }
            PcodeOperation::IntSignedCarry {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(
                    output,
                    bool_to_bv(&int_scarry(&a, &b), output.size() as u32 * 8),
                )?;
            }
            PcodeOperation::IntSignedBorrow {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(
                    output,
                    bool_to_bv(&int_sborrow(&a, &b), output.size() as u32 * 8),
                )?;
            }
            PcodeOperation::Int2Comp { input, output } => {
                let a = self.read(input)?;
                final_state.write(output, a.bvneg())?;
            }
            PcodeOperation::IntSignedLess {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(output, bool_to_bv(&a.bvslt(&b), output.size() as u32 * 8))?;
            }
            PcodeOperation::IntSignedLessEqual {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(output, bool_to_bv(&a.bvsle(&b), output.size() as u32 * 8))?;
            }
            PcodeOperation::IntLess {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(output, bool_to_bv(&a.bvult(&b), output.size() as u32 * 8))?;
            }
            PcodeOperation::IntLessEqual {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(output, bool_to_bv(&a.bvule(&b), output.size() as u32 * 8))?;
            }
            PcodeOperation::IntEqual {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(output, bool_to_bv(&a.eq(&b), output.size() as u32 * 8))?;
            }
            PcodeOperation::IntNotEqual {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(
                    output,
                    bool_to_bv(&int_notequal(&a, &b), output.size() as u32 * 8),
                )?;
            }
            PcodeOperation::BoolAnd {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(output, a.bvand(&b))?;
            }
            PcodeOperation::BoolNegate { input, output } => {
                let a = self.read(input)?;
                final_state.write(output, a.bvxor(BV::from_u64(1, a.get_size())))?;
            }
            PcodeOperation::BoolOr {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(output, a.bvor(&b))?;
            }
            PcodeOperation::BoolXor {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(output, a.bvxor(&b))?;
            }
            PcodeOperation::PopCount { input, output } => {
                let a = self.read(input)?;
                final_state.write(output, popcount(&a, output.size() as u32 * 8))?;
            }
            PcodeOperation::Piece {
                input0,
                input1,
                output,
            } => {
                let a = self.read(input0)?;
                let b = self.read(input1)?;
                final_state.write(output, a.concat(&b))?;
            }
            PcodeOperation::LzCount { input, output } => {
                let a = self.read(input)?;
                final_state.write(output, lzcount(&a, output.size() as u32 * 8))?;
            }
            PcodeOperation::SubPiece {
                input0,
                input1,
                output,
            } => {
                // sleigh asserts that input1 is a constant
                let a = self.read(input0)?;
                final_state.write(
                    output,
                    subpiece(&a, input1.offset() as u32, output.size() as u32),
                )?;
            }
            PcodeOperation::CallOther { call_info, .. } => {
                if let Some(call_info) = call_info {
                    final_state.apply_function_model(&call_info.model_behavior)?;
                }
            }
            PcodeOperation::Call { call_info, .. } => {
                if let Some(call_info) = call_info {
                    final_state.apply_function_model(&call_info.model_behavior)?;
                }
            }
            PcodeOperation::Branch { .. } => {}
            PcodeOperation::Fallthrough { .. } => {}
            PcodeOperation::CBranch { .. } => {}
            PcodeOperation::BranchInd { .. }
            | PcodeOperation::CallInd { .. }
            | PcodeOperation::Return { .. } => {}
            v => return Err(JingleError::UnmodeledInstruction(Box::new((*v).clone()))),
        };
        Ok(final_state)
    }

    fn apply_function_model(
        &mut self,
        modeling_behavior: &ModelingBehavior,
    ) -> Result<(), JingleError> {
        if let ModelingBehavior::Summary(model) = modeling_behavior {
            for ele in model {
                match ele {
                    SideEffect::RegisterIncrement(name, amt) => {
                        if let Some(vn) = self.info.register(name).cloned() {
                            let val = self.read(vn)?.bvadd(*amt);
                            self.write(vn, val)?;
                        }
                    }
                    SideEffect::RegisterDecrement(name, amt) => {
                        if let Some(vn) = self.info.register(name).cloned() {
                            let val = self.read(vn)?.bvsub(*amt);
                            self.write(vn, val)?;
                        }
                    }
                    _ => todo!(),
                };
            }
        }
        Ok(())
    }
}
