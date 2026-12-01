use jingle_sleigh::PcodeOperation;
use std::cmp::{Ordering, max, min};
use z3::ast::{Ast, BV, Bool};

/// Encodes a p-code Boolean as a bit-vector of `bits` bits: `1` if `b` holds, `0` otherwise.
pub(crate) fn bool_to_bv(b: &Bool, bits: u32) -> BV {
    b.ite(&BV::from_u64(1, bits), &BV::from_u64(0, bits))
}

/// The kinds of p-code shift.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ShiftKind {
    Left,
    LogicalRight,
    ArithmeticRight,
}

/// Shifts `a` by `b` with p-code semantics.
///
/// p-code allows the shift amount to have any width. SMT-LIB shifts require
/// equal widths but already saturate (to zero, or to the sign for an
/// arithmetic shift right) when the amount is at least the width. We therefore
/// widen both operands to the larger width (sign-extending `a` for an
/// arithmetic shift), shift, and keep the low bits of `a`'s width. Unlike
/// truncating `b`, this never turns a large shift into a small one.
pub(crate) fn shift(a: &BV, b: &BV, kind: ShiftKind) -> BV {
    let w = a.get_size();
    let v = b.get_size();
    let m = max(w, v);
    let b = b.zero_ext(m - v);
    let res = match kind {
        ShiftKind::Left => a.zero_ext(m - w).bvshl(&b),
        ShiftKind::LogicalRight => a.zero_ext(m - w).bvlshr(&b),
        ShiftKind::ArithmeticRight => a.sign_ext(m - w).bvashr(&b),
    };
    res.extract(w - 1, 0)
}

/// `INT_NOTEQUAL`: true iff `a` and `b` differ, as SMT-LIB `(distinct a b)`.
pub(crate) fn int_notequal(a: &BV, b: &BV) -> Bool {
    BV::distinct(&[a, b])
}

/// `INT_CARRY`: true iff the unsigned sum of `a` and `b` overflows.
pub(crate) fn int_carry(a: &BV, b: &BV) -> Bool {
    a.bvadd_no_overflow(b, false).not()
}

/// `INT_SCARRY`: true iff the signed sum of `a` and `b` overflows in either direction.
pub(crate) fn int_scarry(a: &BV, b: &BV) -> Bool {
    Bool::or(&[
        a.bvadd_no_overflow(b, true).not(),
        a.bvadd_no_underflow(b).not(),
    ])
}

/// `INT_SBORROW`: true iff the signed difference `a - b` overflows in either direction.
pub(crate) fn int_sborrow(a: &BV, b: &BV) -> Bool {
    Bool::or(&[
        a.bvsub_no_overflow(b).not(),
        a.bvsub_no_underflow(b, true).not(),
    ])
}

/// `POPCOUNT`: the number of set bits of `a`, as a bit-vector of `out_bits` bits.
pub(crate) fn popcount(a: &BV, out_bits: u32) -> BV {
    let mut out = BV::from_u64(0, out_bits);
    for i in 0..a.get_size() {
        let bit = a.extract(i, i);
        let bit = if out_bits > 1 {
            bit.zero_ext(out_bits - 1)
        } else {
            bit
        };
        out = out.bvadd(&bit);
    }
    out
}

/// `LZCOUNT`: the number of leading zero bits of `a` (its width if `a` is zero),
/// as a bit-vector of `out_bits` bits.
pub(crate) fn lzcount(a: &BV, out_bits: u32) -> BV {
    let w = a.get_size();
    let one = BV::from_u64(1, 1);
    // Scan from the least significant bit upwards so that the highest set bit wins.
    let mut out = BV::from_u64(w as u64, out_bits);
    for i in 0..w {
        let set = a.extract(i, i).eq(&one);
        out = set.ite(&BV::from_u64((w - 1 - i) as u64, out_bits), &out);
    }
    out
}

/// `SUBPIECE`: drops the low `low_byte` bytes of `a`, then truncates or
/// zero-extends the result to `out_bytes` bytes.
pub(crate) fn subpiece(a: &BV, low_byte: u32, out_bytes: u32) -> BV {
    let in_bytes = (a.get_size() / 8).saturating_sub(low_byte);
    let size = min(in_bytes, out_bytes);
    if size == 0 {
        return BV::from_u64(0, out_bytes * 8);
    }
    let piece = a.extract((low_byte + size) * 8 - 1, low_byte * 8);
    match size.cmp(&out_bytes) {
        Ordering::Less => piece.zero_ext((out_bytes - size) * 8),
        _ => piece,
    }
}

/// Expresses the output (if one exists) of a pcode operation as a BV
/// in terms of the provided input BVs.
///
/// Assumes there are as many entries in the given input iterator as the given
/// operator requires; any extra entries will be ignored and missing entries
/// will cause this to yield `None`.
///
/// Does not model Load or Store, only operations on direct data
pub fn apply_to_bvs<I: Iterator<Item = BV>>(op: &PcodeOperation, args: I) -> Option<BV> {
    let vals: Vec<BV> = args.collect();

    // helper to get a ref to arg i
    let arg = |i: usize| -> Option<&BV> { vals.get(i) };

    match op {
        PcodeOperation::Copy { .. } => arg(0).cloned(),
        PcodeOperation::IntZExt { input, output } => {
            arg(0).map(|v| v.zero_ext(((output.size() - input.size()) as u32) * 8))
        }
        PcodeOperation::IntSExt { input, output } => {
            arg(0).map(|v| v.sign_ext(((output.size() - input.size()) as u32) * 8))
        }
        PcodeOperation::Store { .. } => {
            // store has no BV output
            None
        }
        PcodeOperation::Load { .. } => {
            // Not modeled
            None
        }
        PcodeOperation::IntAdd { .. } => Some(arg(0)?.bvadd(arg(1)?)),
        PcodeOperation::IntSub { .. } => Some(arg(0)?.bvsub(arg(1)?)),
        PcodeOperation::IntAnd { .. } => Some(arg(0)?.bvand(arg(1)?)),
        PcodeOperation::IntXor { .. } => Some(arg(0)?.bvxor(arg(1)?)),
        PcodeOperation::IntOr { .. } => Some(arg(0)?.bvor(arg(1)?)),
        PcodeOperation::IntNegate { .. } => Some(arg(0)?.bvnot()),
        PcodeOperation::Int2Comp { .. } => Some(arg(0)?.bvneg()),
        PcodeOperation::IntMult { .. } => Some(arg(0)?.bvmul(arg(1)?)),
        PcodeOperation::IntDiv { .. } => Some(arg(0)?.bvudiv(arg(1)?)),
        PcodeOperation::IntSignedDiv { .. } => Some(arg(0)?.bvsdiv(arg(1)?)),
        PcodeOperation::IntRem { .. } => Some(arg(0)?.bvurem(arg(1)?)),
        PcodeOperation::IntSignedRem { .. } => Some(arg(0)?.bvsrem(arg(1)?)),
        PcodeOperation::IntLeftShift { .. } => Some(shift(arg(0)?, arg(1)?, ShiftKind::Left)),
        PcodeOperation::IntRightShift { .. } => {
            Some(shift(arg(0)?, arg(1)?, ShiftKind::LogicalRight))
        }
        PcodeOperation::IntSignedRightShift { .. } => {
            Some(shift(arg(0)?, arg(1)?, ShiftKind::ArithmeticRight))
        }
        PcodeOperation::IntCarry { output, .. } => Some(bool_to_bv(
            &int_carry(arg(0)?, arg(1)?),
            output.size() as u32 * 8,
        )),
        PcodeOperation::IntSignedCarry { output, .. } => Some(bool_to_bv(
            &int_scarry(arg(0)?, arg(1)?),
            output.size() as u32 * 8,
        )),
        PcodeOperation::IntSignedBorrow { output, .. } => Some(bool_to_bv(
            &int_sborrow(arg(0)?, arg(1)?),
            output.size() as u32 * 8,
        )),
        PcodeOperation::IntSignedLess { output, .. } => Some(bool_to_bv(
            &arg(0)?.bvslt(arg(1)?),
            output.size() as u32 * 8,
        )),
        PcodeOperation::IntSignedLessEqual { output, .. } => Some(bool_to_bv(
            &arg(0)?.bvsle(arg(1)?),
            output.size() as u32 * 8,
        )),
        PcodeOperation::IntLess { output, .. } => Some(bool_to_bv(
            &arg(0)?.bvult(arg(1)?),
            output.size() as u32 * 8,
        )),
        PcodeOperation::IntLessEqual { output, .. } => Some(bool_to_bv(
            &arg(0)?.bvule(arg(1)?),
            output.size() as u32 * 8,
        )),
        PcodeOperation::IntEqual { output, .. } => {
            Some(bool_to_bv(&arg(0)?.eq(arg(1)?), output.size() as u32 * 8))
        }
        PcodeOperation::IntNotEqual { output, .. } => Some(bool_to_bv(
            &int_notequal(arg(0)?, arg(1)?),
            output.size() as u32 * 8,
        )),
        // p-code Booleans are always 0 or 1, so the bitwise operators suffice.
        PcodeOperation::BoolAnd { .. } => Some(arg(0)?.bvand(arg(1)?)),
        PcodeOperation::BoolOr { .. } => Some(arg(0)?.bvor(arg(1)?)),
        PcodeOperation::BoolXor { .. } => Some(arg(0)?.bvxor(arg(1)?)),
        PcodeOperation::BoolNegate { .. } => {
            let a = arg(0)?;
            Some(a.bvxor(BV::from_u64(1, a.get_size())))
        }
        PcodeOperation::PopCount { output, .. } => {
            Some(popcount(arg(0)?, output.size() as u32 * 8))
        }
        PcodeOperation::LzCount { output, .. } => Some(lzcount(arg(0)?, output.size() as u32 * 8)),
        PcodeOperation::Piece { .. } => Some(arg(0)?.concat(arg(1)?)),
        PcodeOperation::SubPiece { input1, output, .. } => Some(subpiece(
            arg(0)?,
            input1.offset() as u32,
            output.size() as u32,
        )),
        PcodeOperation::CallOther { .. } => None,

        PcodeOperation::Call { .. } => None,
        // control-flow and memory-indirect operations don't have a single BV result
        PcodeOperation::Branch { .. }
        | PcodeOperation::CBranch { .. }
        | PcodeOperation::BranchInd { .. }
        | PcodeOperation::CallInd { .. }
        | PcodeOperation::Return { .. } => None,
        // default: unmodeled -> no BV expression
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use z3::ast::Ast;

    fn bv(v: u64, bits: u32) -> BV {
        BV::from_u64(v, bits)
    }

    fn val(b: BV) -> u64 {
        b.simplify().as_u64().unwrap()
    }

    fn holds(b: Bool) -> bool {
        b.simplify().as_bool().unwrap()
    }

    #[test]
    fn shift_wide_amount_is_not_truncated() {
        // 256 truncated to 8 bits would be a shift by 0
        assert_eq!(val(shift(&bv(0x01, 8), &bv(0x100, 16), ShiftKind::Left)), 0);
        assert_eq!(
            val(shift(&bv(0x80, 8), &bv(0x100, 16), ShiftKind::LogicalRight)),
            0
        );
        assert_eq!(
            val(shift(
                &bv(0x80, 8),
                &bv(0x100, 16),
                ShiftKind::ArithmeticRight
            )),
            0xff
        );
        assert_eq!(
            val(shift(
                &bv(0x40, 8),
                &bv(0x100, 16),
                ShiftKind::ArithmeticRight
            )),
            0
        );
    }

    #[test]
    fn shift_narrow_and_equal_amounts() {
        assert_eq!(
            val(shift(&bv(0x8000, 16), &bv(1, 8), ShiftKind::LogicalRight)),
            0x4000
        );
        assert_eq!(
            val(shift(
                &bv(0x8000, 16),
                &bv(1, 8),
                ShiftKind::ArithmeticRight
            )),
            0xc000
        );
        assert_eq!(val(shift(&bv(0x01, 8), &bv(3, 8), ShiftKind::Left)), 0x08);
        assert_eq!(val(shift(&bv(0x01, 8), &bv(8, 8), ShiftKind::Left)), 0);
        assert_eq!(
            val(shift(&bv(0x80, 8), &bv(9, 8), ShiftKind::ArithmeticRight)),
            0xff
        );
    }

    #[test]
    fn carry() {
        assert!(holds(int_carry(&bv(0xff, 8), &bv(1, 8))));
        assert!(holds(int_notequal(&bv(1, 8), &bv(2, 8))));
        assert!(!holds(int_notequal(&bv(3, 8), &bv(3, 8))));
        assert!(!holds(int_carry(&bv(0xfe, 8), &bv(1, 8))));
    }

    #[test]
    fn scarry_both_directions() {
        assert!(holds(int_scarry(&bv(0x7f, 8), &bv(0x01, 8)))); // 127 + 1
        assert!(holds(int_scarry(&bv(0x80, 8), &bv(0xff, 8)))); // -128 + -1
        assert!(!holds(int_scarry(&bv(0x80, 8), &bv(0x01, 8)))); // -128 + 1
        assert!(!holds(int_scarry(&bv(0xff, 8), &bv(0xff, 8)))); // -1 + -1
    }

    #[test]
    fn sborrow_both_directions() {
        assert!(holds(int_sborrow(&bv(0x7f, 8), &bv(0xff, 8)))); // 127 - -1
        assert!(holds(int_sborrow(&bv(0x80, 8), &bv(0x01, 8)))); // -128 - 1
        assert!(!holds(int_sborrow(&bv(0x05, 8), &bv(0x03, 8))));
        assert!(!holds(int_sborrow(&bv(0x80, 8), &bv(0xff, 8)))); // -128 - -1
    }

    #[test]
    fn popcount_uses_input_width() {
        assert_eq!(val(popcount(&bv(0xf0f0, 16), 8)), 8);
        assert_eq!(val(popcount(&bv(0xff, 8), 32)), 8);
        assert_eq!(val(popcount(&bv(0, 64), 8)), 0);
    }

    #[test]
    fn lzcount_values() {
        assert_eq!(val(lzcount(&bv(0x0010, 16), 8)), 11);
        assert_eq!(val(lzcount(&bv(0x8000, 16), 8)), 0);
        assert_eq!(val(lzcount(&bv(0x0001, 16), 8)), 15);
        assert_eq!(val(lzcount(&bv(0, 16), 8)), 16);
    }

    #[test]
    fn subpiece_values() {
        assert_eq!(val(subpiece(&bv(0x11223344, 32), 0, 2)), 0x3344);
        assert_eq!(val(subpiece(&bv(0x11223344, 32), 2, 2)), 0x1122);
        // runs past the top of the input: zero-extended
        assert_eq!(val(subpiece(&bv(0x11223344, 32), 3, 2)), 0x0011);
    }

    #[test]
    fn negations() {
        assert_eq!(val(bv(0x0f, 8).bvnot()), 0xf0); // INT_NEGATE
        assert_eq!(val(bv(0x01, 8).bvneg()), 0xff); // INT_2COMP
        assert_eq!(val(bool_to_bv(&Bool::from_bool(true), 8)), 1);
    }
}
