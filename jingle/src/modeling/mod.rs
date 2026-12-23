//! SMT modeling of p-code.
//!
//! * [`expression`] implements the [operational semantics](crate::semantics) of p-code over
//!   z3 bit-vectors
//! * [`machine`] encodes the state of the p-code machine, and its transitions, on top of them

mod concretize;
pub mod expression;
pub mod machine;
pub mod tactics;
