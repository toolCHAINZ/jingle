use crate::sleigh::Instruction;
use crate::sleigh::context::loaded::LoadedSleighContext;
use jingle_sleigh::SleighArchInfo;
use pyo3::{pyclass, pymethods};
use std::fmt::{Display, Formatter};

#[pyclass(str, name = "Instruction")]
/// An assembly instruction parsed by SLEIGH
pub struct PythonInstruction {
    instruction: Instruction,
    info: SleighArchInfo,
}

impl PythonInstruction {
    pub fn new(instruction: &Instruction, info: &SleighArchInfo) -> Self {
        Self {
            instruction: instruction.clone(),
            info: info.clone(),
        }
    }
    pub fn instruction(&self) -> &Instruction {
        &self.instruction
    }
    pub fn read_from_ctx(ctx: &LoadedSleighContext, offset: u64) -> Option<Self> {
        ctx.instruction_at(offset)
            .map(|instruction| PythonInstruction {
                instruction,
                info: ctx.arch_info().clone(),
            })
    }
}

impl Display for PythonInstruction {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        Display::fmt(&self.info.display(&self.instruction), f)
    }
}

#[pymethods]
impl PythonInstruction {
    #[getter]
    fn disassembly(&self) -> String {
        format!(
            "{} {}",
            self.instruction.disassembly.mnemonic, self.instruction.disassembly.args
        )
    }
}
