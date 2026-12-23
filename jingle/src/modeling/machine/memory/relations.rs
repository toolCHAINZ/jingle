use crate::JingleError;
use crate::modeling::machine::memory::MemoryState;
use crate::semantics::eval;
use jingle_sleigh::PcodeOperation;
use jingle_sleigh::context::{ModelingBehavior, SideEffect};

impl MemoryState {
    /// Encodes the effect of `op` on memory: reads the inputs from `self`, computes the result
    /// with [`eval`], and writes it to the output of a new state.
    ///
    /// Only data movement and call side effects are handled here; the meaning of each
    /// value-producing operation is defined by [`eval`].
    pub fn apply(&self, op: &PcodeOperation) -> Result<Self, JingleError> {
        let mut final_state = self.clone();
        match op {
            PcodeOperation::Store { output, input } => {
                final_state.write(output, self.read(input)?)?;
            }
            PcodeOperation::Load { input, output } => {
                final_state.write(output, self.read(input)?)?;
            }
            PcodeOperation::CallOther { call_info, .. }
            | PcodeOperation::Call { call_info, .. } => {
                if let Some(call_info) = call_info {
                    final_state.apply_function_model(&call_info.model_behavior)?;
                }
            }
            // Control flow only affects the program counter
            PcodeOperation::Branch { .. }
            | PcodeOperation::Fallthrough { .. }
            | PcodeOperation::CBranch { .. }
            | PcodeOperation::BranchInd { .. }
            | PcodeOperation::CallInd { .. }
            | PcodeOperation::Return { .. } => {}
            op => match (op.output(), eval(op, |vn| self.read(vn))?) {
                (Some(output), Some(val)) => final_state.write(output, val)?,
                _ => return Err(JingleError::UnmodeledInstruction(Box::new(op.clone()))),
            },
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
