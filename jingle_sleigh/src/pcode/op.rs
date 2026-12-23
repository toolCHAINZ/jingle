//! The operators of the "regular" p-code operations: those that compute a single output purely
//! from the values of one or two inputs.

use crate::ffi::opcode::OpCode;
use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};

macro_rules! operators {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident = $opcode:ident,)* }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
        pub enum $name {
            $($(#[$vmeta])* $variant,)*
        }

        impl $name {
            /// Every operator of this kind
            pub const ALL: &'static [Self] = &[$(Self::$variant,)*];

            /// The operator corresponding to the given [`OpCode`], if it is of this kind
            pub fn from_opcode(opcode: OpCode) -> Option<Self> {
                match opcode {
                    $(OpCode::$opcode => Some(Self::$variant),)*
                    _ => None,
                }
            }
        }

        impl From<$name> for OpCode {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$variant => OpCode::$opcode,)*
                }
            }
        }

        impl Display for $name {
            fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
                OpCode::from(*self).fmt(f)
            }
        }
    };
}

operators! {
    /// The operator of a [`PcodeOperation::Unary`](crate::PcodeOperation::Unary)
    UnaryOp {
        IntSExt = CPUI_INT_SEXT,
        IntZExt = CPUI_INT_ZEXT,
        /// Two's complement (arithmetic) negation
        Int2Comp = CPUI_INT_2COMP,
        /// Bitwise negation
        IntNegate = CPUI_INT_NEGATE,
        BoolNegate = CPUI_BOOL_NEGATE,
        FloatNaN = CPUI_FLOAT_NAN,
        FloatNeg = CPUI_FLOAT_NEG,
        FloatAbs = CPUI_FLOAT_ABS,
        FloatSqrt = CPUI_FLOAT_SQRT,
        Int2Float = CPUI_FLOAT_INT2FLOAT,
        Float2Float = CPUI_FLOAT_FLOAT2FLOAT,
        FloatTrunc = CPUI_FLOAT_TRUNC,
        FloatCeil = CPUI_FLOAT_CEIL,
        FloatFloor = CPUI_FLOAT_FLOOR,
        FloatRound = CPUI_FLOAT_ROUND,
        Cast = CPUI_CAST,
        PopCount = CPUI_POPCOUNT,
        LzCount = CPUI_LZCOUNT,
    }
}

operators! {
    /// The operator of a [`PcodeOperation::Binary`](crate::PcodeOperation::Binary)
    BinaryOp {
        IntEqual = CPUI_INT_EQUAL,
        IntNotEqual = CPUI_INT_NOTEQUAL,
        IntSignedLess = CPUI_INT_SLESS,
        IntSignedLessEqual = CPUI_INT_SLESSEQUAL,
        IntLess = CPUI_INT_LESS,
        IntLessEqual = CPUI_INT_LESSEQUAL,
        IntAdd = CPUI_INT_ADD,
        IntSub = CPUI_INT_SUB,
        IntCarry = CPUI_INT_CARRY,
        IntSignedCarry = CPUI_INT_SCARRY,
        IntSignedBorrow = CPUI_INT_SBORROW,
        IntXor = CPUI_INT_XOR,
        IntAnd = CPUI_INT_AND,
        IntOr = CPUI_INT_OR,
        IntLeftShift = CPUI_INT_LEFT,
        IntRightShift = CPUI_INT_RIGHT,
        IntSignedRightShift = CPUI_INT_SRIGHT,
        IntMult = CPUI_INT_MULT,
        IntDiv = CPUI_INT_DIV,
        IntSignedDiv = CPUI_INT_SDIV,
        IntRem = CPUI_INT_REM,
        IntSignedRem = CPUI_INT_SREM,
        BoolXor = CPUI_BOOL_XOR,
        BoolAnd = CPUI_BOOL_AND,
        BoolOr = CPUI_BOOL_OR,
        FloatEqual = CPUI_FLOAT_EQUAL,
        FloatNotEqual = CPUI_FLOAT_NOTEQUAL,
        FloatLess = CPUI_FLOAT_LESS,
        FloatLessEqual = CPUI_FLOAT_LESSEQUAL,
        FloatAdd = CPUI_FLOAT_ADD,
        FloatDiv = CPUI_FLOAT_DIV,
        FloatMult = CPUI_FLOAT_MULT,
        FloatSub = CPUI_FLOAT_SUB,
        /// Concatenation; the first input is the most significant
        Piece = CPUI_PIECE,
        PtrSub = CPUI_PTRSUB,
    }
}
