use crate::modeling::machine::memory::MemoryState;
use crate::python::instruction::PythonInstruction;
use crate::python::resolved_varnode::PythonResolvedVarNode;
use crate::python::sleigh_context::PythonLoadedSleighContext;
use crate::python::z3::ast::PythonAst;
use crate::varnode::{ResolvedIndirectVarNode, ResolvedVarnode};
use jingle_sleigh::JingleDisplay;
use jingle_sleigh::{IndirectVarNode, SleighArchInfo, VarNode};
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;

#[pyclass(unsendable, name = "State")]
/// A symbolic p-code state
pub struct PythonState {
    state: MemoryState,
}

impl PythonState {
    pub fn state(&self) -> &MemoryState {
        &self.state
    }

    fn info(&self) -> &SleighArchInfo {
        self.state.as_ref()
    }
}

#[pymethods]
impl PythonState {
    #[new]
    /// Creates a "fresh" state for a given sleigh configuration
    pub fn new(j: PyRef<PythonLoadedSleighContext>) -> PyResult<PythonState> {
        Ok(PythonState {
            state: MemoryState::fresh(j.arch_info()),
        })
    }

    /// The state resulting from executing the p-code of an instruction from this state
    ///
    /// The instruction's operations are applied in sequence: branches, including those between
    /// the p-code operations of the instruction itself, are not followed.
    pub fn step(&self, instruction: PyRef<PythonInstruction>) -> PyResult<PythonState> {
        let mut state = self.state.clone();
        for op in &instruction.instruction().ops {
            state = state.apply(op)?;
        }
        Ok(PythonState { state })
    }

    /// Create a direct varnode from space name, offset, and size
    ///
    /// # See also
    /// - [Self::indirect_varnode]
    /// - [Self::read_varnode]
    pub fn direct_varnode(
        &self,
        space: &str,
        offset: u64,
        size: usize,
    ) -> PyResult<PythonResolvedVarNode> {
        let vn = self
            .info()
            .varnode(space, offset, size)
            .ok_or(PyRuntimeError::new_err(format!(
                "Invalid space name: {space}"
            )))?;
        Ok(PythonResolvedVarNode::from(
            ResolvedVarnode::from(vn).display(self.info()),
        ))
    }

    /// Create an indirect varnode from a direct pointer varnode, space name, and access size
    /// The pointer varnode must be direct (i.e. not itself indirect)
    ///
    /// # See also
    /// - [Self::direct_varnode]
    /// - [Self::read_varnode]
    pub fn indirect_varnode(
        &self,
        space: &str,
        pointer: PythonResolvedVarNode,
        access_size_bytes: usize,
    ) -> PyResult<PythonResolvedVarNode> {
        if let ResolvedVarnode::Direct(pointer_location) = &pointer.inner {
            let pointer_space_index = self
                .info()
                .spaces()
                .iter()
                .position(|s| s.name == space)
                .ok_or(PyRuntimeError::new_err(format!(
                    "Invalid space name: {space}"
                )))?;
            let indirect =
                IndirectVarNode::new(pointer_location, access_size_bytes, pointer_space_index);
            let pointer = self.state.read(&indirect)?;
            let resolved = ResolvedIndirectVarNode {
                pointer,
                pointer_location: *pointer_location,
                access_size_bytes,
                pointer_space_idx: pointer_space_index,
            };
            Ok(PythonResolvedVarNode::from(
                ResolvedVarnode::Indirect(resolved).display(self.info()),
            ))
        } else {
            Err(PyRuntimeError::new_err(
                "Indirect varnodes must be created with a direct pointer",
            ))
        }
    }

    /// Read a varnode, direct or indirect, from the symbolic state
    ///
    /// # See also
    /// - [Self::direct_varnode]
    /// - [Self::indirect_varnode]
    /// - [Self::read_register]
    /// - [Self::read_ram]
    pub fn read_varnode(&self, varnode: &PythonResolvedVarNode) -> PyResult<Py<PyAny>> {
        Python::attach(|py| {
            self.state
                .read_resolved(&varnode.inner)?
                .try_into_python(py)
        })
    }

    /// Read a named register from the symbolic state
    ///
    /// # See also
    /// - [Self::read_varnode]
    /// - [Self::read_ram]
    pub fn read_register(&self, name: &str) -> PyResult<Py<PyAny>> {
        Python::attach(|py| {
            let vn = self
                .info()
                .register(name)
                .ok_or(PyRuntimeError::new_err("Queried nonexistent register"))?;
            self.state.read(vn)?.try_into_python(py)
        })
    }

    /// Read a range of bytes from the default code space in the symbolic state
    ///
    /// The result is a bitvector of size `length * 8` (i.e. `length` bytes)
    ///
    /// # See also
    /// - [Self::read_varnode]
    /// - [Self::read_register]
    pub fn read_ram(&self, offset: u64, length: usize) -> PyResult<Py<PyAny>> {
        Python::attach(|py| {
            self.state
                .read(VarNode::new(
                    offset,
                    length,
                    self.info().default_code_space_index(),
                ))?
                .try_into_python(py)
        })
    }
}

impl From<MemoryState> for PythonState {
    fn from(value: MemoryState) -> Self {
        PythonState { state: value }
    }
}
