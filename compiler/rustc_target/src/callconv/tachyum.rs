use rustc_abi::{HasDataLayout, Reg, RegKind, TyAbiInterface};

use crate::callconv::{ArgAbi, FnAbi, Uniform};

// Lowering for the Tachyum C ABI, matching what the cross gcc emits and the parts
// of `CC_Tachyum` / `RetCC_Tachyum`
// (llvm/lib/Target/Tachyum/TachyumCallingConv.td) it relies on:
//
//   * scalars (ints, floats, pointers) are passed/returned directly; small
//     integers are promoted to i32 (`CCPromoteToType<i32>` in the .td).
//   * a homogeneous aggregate of at most four floats is passed/returned BY VALUE
//     in FP registers (gcc puts `struct { f32; 4 }` in f0..f3 — one element per
//     FP register). We model that by coercing it to `Uniform { f32/f64, <size> }`,
//     which `CC_Tachyum`'s float argument rules place in the FP registers.
//   * any other aggregate up to 16 bytes is passed/returned BY VALUE packed into
//     one or two 64-bit GPRs (gcc puts e.g. a 2-byte struct in the low bits of
//     the first argument register, a 16-byte struct across two registers). We
//     coerce those to `Uniform { i64, <size> }`; no LLVM `byval` is emitted, so
//     the commented-out `CCIfByVal` in the .td is not needed.
//   * aggregates larger than 16 bytes are passed/returned indirectly (gcc passes
//     them by reference), which is what `make_indirect` does.
//   * zero-sized arguments are already `PassMode::Ignore` (set in `ArgAbi::new`)
//     and skipped by `compute_abi_info`, matching gcc passing nothing for them.
//
// See GitLab llvm-project#142 for the by-value evidence (the C-ABI test-suite:
// extern-pass/return-*, struct-return, union-c-interop, issue-62350).

// Aggregates of at most this many bits are passed/returned in GPRs (two 64-bit
// general-purpose registers); larger ones go indirectly.
const MAX_BY_VALUE_BITS: u64 = 128;

// A homogeneous aggregate of at most four floats is passed in FP registers
// (e.g. `struct QuadFloats { a,b,c,d: f32 }` -> f0..f3, per the cross gcc).
// Returns the coercion target, or `None` for non-float / >4-element aggregates,
// which fall back to the GPR path.
fn float_hfa<'a, Ty, C>(cx: &C, arg: &ArgAbi<'a, Ty>) -> Option<Uniform>
where
    Ty: TyAbiInterface<'a, C> + Copy,
    C: HasDataLayout,
{
    let unit = arg.layout.homogeneous_aggregate(cx).ok()?.unit()?;
    let size = arg.layout.size;
    if matches!(unit.kind, RegKind::Float) && size <= unit.size.checked_mul(4, cx).unwrap() {
        Some(Uniform::new(unit, size))
    } else {
        None
    }
}

// Classify an aggregate already known to be sized.
fn classify_aggregate<'a, Ty, C>(cx: &C, arg: &mut ArgAbi<'a, Ty>)
where
    Ty: TyAbiInterface<'a, C> + Copy,
    C: HasDataLayout,
{
    if let Some(uniform) = float_hfa(cx, arg) {
        arg.cast_to(uniform);
        return;
    }
    if arg.layout.size.bits() <= MAX_BY_VALUE_BITS {
        arg.cast_to(Uniform::new(Reg::i64(), arg.layout.size));
    } else {
        arg.make_indirect();
    }
}

fn classify_ret<'a, Ty, C>(cx: &C, ret: &mut ArgAbi<'a, Ty>)
where
    Ty: TyAbiInterface<'a, C> + Copy,
    C: HasDataLayout,
{
    if !ret.layout.is_sized() {
        // Unsized returns are diagnosed by the frontend; leave their `PassMode`
        // untouched (don't query `size`/`cast_to` here).
        return;
    }
    if !ret.layout.is_aggregate() {
        ret.extend_integer_width_to(32);
        return;
    }
    classify_aggregate(cx, ret);
}

fn classify_arg<'a, Ty, C>(cx: &C, arg: &mut ArgAbi<'a, Ty>)
where
    Ty: TyAbiInterface<'a, C> + Copy,
    C: HasDataLayout,
{
    if !arg.layout.is_sized() {
        // Unsized args are diagnosed by the frontend; leave their `PassMode`
        // untouched (don't query `size`/`cast_to` here).
        return;
    }
    if arg.layout.pass_indirectly_in_non_rustic_abis(cx) {
        arg.make_indirect();
        return;
    }
    if !arg.layout.is_aggregate() {
        arg.extend_integer_width_to(32);
        return;
    }
    classify_aggregate(cx, arg);
}

pub(crate) fn compute_abi_info<'a, Ty, C>(cx: &C, fn_abi: &mut FnAbi<'a, Ty>)
where
    Ty: TyAbiInterface<'a, C> + Copy,
    C: HasDataLayout,
{
    if !fn_abi.ret.is_ignore() {
        classify_ret(cx, &mut fn_abi.ret);
    }

    for arg in fn_abi.args.iter_mut() {
        if arg.is_ignore() {
            continue;
        }
        classify_arg(cx, arg);
    }
}
