//! Static bounds analysis for density function subtrees.
//!
//! Computes conservative `(lower, upper)` intervals used during codegen to elide
//! unreachable branches (for example `min`/`max` when one operand is already
//! bounded). Resolves `Reference` nodes through the build-time registry.

use std::rc::Rc;

use proc_macro2::{Literal, TokenStream};
use quote::quote;

use crate::data;
use crate::density::{DensityFunction, MappedType, TwoArgType};

use super::TranspilerInput;

/// Static (lower, upper) bounds for a density function subtree.
///
/// Returned bounds satisfy `lower <= eval(df) <= upper` at runtime for all
/// inputs the function can be sampled at. When tight bounds aren't derivable
/// (e.g., free-form noise with unknown amplitude product, or potentially
/// unbounded operations like reciprocal), the corresponding side is set to
/// `f64::NEG_INFINITY` / `f64::INFINITY` and downstream short-circuit
/// optimizations correctly fall through to the unconditional codegen.
///
/// Mirrors the static-bounds analysis used by C2ME's
/// `MaxShortNode`/`MinShortNode` rewriters, with one extension: we resolve
/// `Reference` nodes through the build-time registry so cross-function
/// bounds propagate.
pub(super) fn compute_bounds<B: Bound>(df: &DensityFunction, input: &TranspilerInput) -> (B, B) {
    compute_bounds_inner(df, input, &mut Vec::new())
}

/// A bound value. `f64` is the plain number; [`Sym`] also remembers how the
/// number was computed so generated code can recompute it from datapack slots.
/// Every operation must produce exactly the `f64` result of the plain form.
pub(super) trait Bound: Clone {
    /// A constant chosen by the transpiler.
    fn lit(value: f64) -> Self;
    /// An `f64` datapack value.
    fn data(value: f64) -> Self;
    /// An `i32` datapack value converted with `f64::from`.
    fn data_i32(value: i32) -> Self;
    fn value(&self) -> f64;
    #[must_use]
    fn add(&self, other: &Self) -> Self;
    #[must_use]
    fn sub(&self, other: &Self) -> Self;
    #[must_use]
    fn mul(&self, other: &Self) -> Self;
    #[must_use]
    fn div(&self, other: &Self) -> Self;
    #[must_use]
    fn neg(&self) -> Self;
    #[must_use]
    fn abs(&self) -> Self;
    #[must_use]
    fn min(&self, other: &Self) -> Self;
    #[must_use]
    fn max(&self, other: &Self) -> Self;
    #[must_use]
    fn clamp(&self, min: f64, max: f64) -> Self;
}

impl Bound for f64 {
    fn lit(value: f64) -> Self {
        value
    }
    fn data(value: f64) -> Self {
        value
    }
    fn data_i32(value: i32) -> Self {
        Self::from(value)
    }
    fn value(&self) -> f64 {
        *self
    }
    fn add(&self, other: &Self) -> Self {
        self + other
    }
    fn sub(&self, other: &Self) -> Self {
        self - other
    }
    fn mul(&self, other: &Self) -> Self {
        self * other
    }
    fn div(&self, other: &Self) -> Self {
        self / other
    }
    fn neg(&self) -> Self {
        -self
    }
    fn abs(&self) -> Self {
        Self::abs(*self)
    }
    fn min(&self, other: &Self) -> Self {
        Self::min(*self, *other)
    }
    fn max(&self, other: &Self) -> Self {
        Self::max(*self, *other)
    }
    fn clamp(&self, min: f64, max: f64) -> Self {
        Self::clamp(*self, min, max)
    }
}

/// A bound with the expression that computes it.
#[derive(Debug, Clone)]
pub(super) struct Sym {
    value: f64,
    expr: Rc<SymExpr>,
}

#[derive(Debug)]
enum SymExpr {
    Lit,
    F64,
    I32(i32),
    Neg(Sym),
    Abs(Sym),
    Binary(char, Sym, Sym),
}

impl Sym {
    fn new(value: f64, expr: SymExpr) -> Self {
        Self {
            value,
            expr: Rc::new(expr),
        }
    }

    fn binary(&self, op: char, other: &Self, value: f64) -> Self {
        Self::new(value, SymExpr::Binary(op, self.clone(), other.clone()))
    }

    /// Whichever of `self` and `other` has the bits of `value`.
    fn pick(&self, other: &Self, value: f64) -> Self {
        if value.to_bits() == self.value.to_bits() {
            self.clone()
        } else {
            other.clone()
        }
    }

    /// Whether any datapack value feeds this bound.
    pub(super) fn has_data(&self) -> bool {
        match &*self.expr {
            SymExpr::Lit => false,
            SymExpr::F64 | SymExpr::I32(_) => true,
            SymExpr::Neg(a) | SymExpr::Abs(a) => a.has_data(),
            SymExpr::Binary(_, a, b) => a.has_data() || b.has_data(),
        }
    }

    /// Whether this bound is one datapack value with no arithmetic.
    pub(super) fn is_atom(&self) -> bool {
        matches!(&*self.expr, SymExpr::F64 | SymExpr::I32(_))
    }

    /// Code computing this bound, reading datapack values from `slots`.
    pub(super) fn render(&self, slots: &TokenStream) -> TokenStream {
        match &*self.expr {
            SymExpr::Lit => {
                if self.value.is_finite() {
                    let lit = Literal::f64_unsuffixed(self.value);
                    quote! { #lit }
                } else if self.value.is_nan() {
                    quote! { f64::NAN }
                } else if self.value > 0.0 {
                    quote! { f64::INFINITY }
                } else {
                    quote! { f64::NEG_INFINITY }
                }
            }
            SymExpr::F64 => data::f64_lit(slots, self.value),
            SymExpr::I32(value) => data::i32_as_f64(slots, *value),
            SymExpr::Neg(a) => {
                let a = a.render(slots);
                quote! { (-#a) }
            }
            SymExpr::Abs(a) => {
                let a = a.render(slots);
                quote! { f64::abs(#a) }
            }
            SymExpr::Binary(op, a, b) => {
                let a = a.render(slots);
                let b = b.render(slots);
                match op {
                    '+' => quote! { (#a + #b) },
                    '-' => quote! { (#a - #b) },
                    '*' => quote! { (#a * #b) },
                    _ => quote! { (#a / #b) },
                }
            }
        }
    }
}

impl Bound for Sym {
    fn lit(value: f64) -> Self {
        Self::new(value, SymExpr::Lit)
    }
    fn data(value: f64) -> Self {
        Self::new(value, SymExpr::F64)
    }
    fn data_i32(value: i32) -> Self {
        Self::new(f64::from(value), SymExpr::I32(value))
    }
    fn value(&self) -> f64 {
        self.value
    }
    fn add(&self, other: &Self) -> Self {
        self.binary('+', other, self.value + other.value)
    }
    fn sub(&self, other: &Self) -> Self {
        self.binary('-', other, self.value - other.value)
    }
    fn mul(&self, other: &Self) -> Self {
        self.binary('*', other, self.value * other.value)
    }
    fn div(&self, other: &Self) -> Self {
        self.binary('/', other, self.value / other.value)
    }
    fn neg(&self) -> Self {
        Self::new(-self.value, SymExpr::Neg(self.clone()))
    }
    fn abs(&self) -> Self {
        Self::new(self.value.abs(), SymExpr::Abs(self.clone()))
    }
    fn min(&self, other: &Self) -> Self {
        self.pick(other, self.value.min(other.value))
    }
    fn max(&self, other: &Self) -> Self {
        self.pick(other, self.value.max(other.value))
    }
    fn clamp(&self, min: f64, max: f64) -> Self {
        let value = self.value.clamp(min, max);
        if value.to_bits() == self.value.to_bits() {
            self.clone()
        } else {
            Self::lit(value)
        }
    }
}

fn unbounded<B: Bound>() -> (B, B) {
    (B::lit(f64::NEG_INFINITY), B::lit(f64::INFINITY))
}

#[expect(
    clippy::too_many_lines,
    reason = "one match arm per DensityFunction variant; splitting the dispatch would obscure the per-variant bounds analysis"
)]
pub(super) fn compute_bounds_inner<B: Bound>(
    df: &DensityFunction,
    input: &TranspilerInput,
    visiting: &mut Vec<String>,
) -> (B, B) {
    match df {
        DensityFunction::Constant(c) => (B::data(c.value), B::data(c.value)),

        DensityFunction::Reference(r) => {
            // Avoid infinite recursion through self-referential cycles (shouldn't
            // happen in practice, but DF graphs are cycle-free only by convention).
            if visiting.iter().any(|n| n == &r.id) {
                return unbounded();
            }
            let Some(target) = input.registry.get(&r.id) else {
                return unbounded();
            };
            visiting.push(r.id.clone());
            let bounds = compute_bounds_inner(target, input, visiting);
            visiting.pop();
            bounds
        }

        DensityFunction::YClampedGradient(g) => {
            let from = B::data(g.from_value);
            let to = B::data(g.to_value);
            (from.min(&to), from.max(&to))
        }

        DensityFunction::Noise(_)
        | DensityFunction::ShiftedNoise(_)
        | DensityFunction::ShiftA(_)
        | DensityFunction::ShiftB(_)
        | DensityFunction::Shift(_)
        | DensityFunction::Spline(_)
        | DensityFunction::BlendedNoise(_) => unbounded(),

        DensityFunction::TwoArgumentSimple(t) => {
            let (a_lo, a_hi): (B, B) = compute_bounds_inner(&t.argument1, input, visiting);
            let (b_lo, b_hi): (B, B) = compute_bounds_inner(&t.argument2, input, visiting);
            match t.op {
                TwoArgType::Add => (a_lo.add(&b_lo), a_hi.add(&b_hi)),
                TwoArgType::Mul => {
                    // Interval arithmetic for sign-mixed multiplication.
                    let candidates = [
                        a_lo.mul(&b_lo),
                        a_lo.mul(&b_hi),
                        a_hi.mul(&b_lo),
                        a_hi.mul(&b_hi),
                    ];
                    let mut lo = B::lit(f64::INFINITY);
                    let mut hi = B::lit(f64::NEG_INFINITY);
                    for c in candidates {
                        if c.value().is_nan() {
                            return unbounded();
                        }
                        if c.value() < lo.value() {
                            lo = c.clone();
                        }
                        if c.value() > hi.value() {
                            hi = c;
                        }
                    }
                    (lo, hi)
                }
                TwoArgType::Min => (a_lo.min(&b_lo), a_hi.min(&b_hi)),
                TwoArgType::Max => (a_lo.max(&b_lo), a_hi.max(&b_hi)),
            }
        }

        DensityFunction::Mapped(m) => {
            let (lo, hi): (B, B) = compute_bounds_inner(&m.input, input, visiting);
            match m.op {
                MappedType::Abs => {
                    if lo.value() >= 0.0 {
                        (lo, hi)
                    } else if hi.value() <= 0.0 {
                        (hi.neg(), lo.neg())
                    } else {
                        (B::lit(0.0), lo.abs().max(&hi.abs()))
                    }
                }
                MappedType::Square => {
                    if lo.value() >= 0.0 {
                        (lo.mul(&lo), hi.mul(&hi))
                    } else if hi.value() <= 0.0 {
                        (hi.mul(&hi), lo.mul(&lo))
                    } else {
                        (B::lit(0.0), lo.mul(&lo).max(&hi.mul(&hi)))
                    }
                }
                MappedType::Cube => {
                    // x^3 is monotone over the whole real line, so endpoints suffice.
                    (lo.mul(&lo).mul(&lo), hi.mul(&hi).mul(&hi))
                }
                MappedType::HalfNegative => {
                    // `if v > 0 { v } else { v * 0.5 }` — monotone non-decreasing
                    // (slope 0.5 below 0, slope 1 above 0).
                    let map = |v: B| {
                        if v.value() > 0.0 {
                            v
                        } else {
                            v.mul(&B::lit(0.5))
                        }
                    };
                    (map(lo), map(hi))
                }
                MappedType::QuarterNegative => {
                    let map = |v: B| {
                        if v.value() > 0.0 {
                            v
                        } else {
                            v.mul(&B::lit(0.25))
                        }
                    };
                    (map(lo), map(hi))
                }
                MappedType::Invert => {
                    // 1/v is unbounded near 0; only safe if input doesn't straddle 0.
                    if lo.value() > 0.0 || hi.value() < 0.0 {
                        let a = B::lit(1.0).div(&lo);
                        let b = B::lit(1.0).div(&hi);
                        (a.min(&b), a.max(&b))
                    } else {
                        unbounded()
                    }
                }
                MappedType::Squeeze => {
                    // clamp(-1, 1) → c/2 - c³/24. Endpoints: -1/2 + 1/24, 1/2 - 1/24.
                    let map = |v: &B| {
                        let c = v.clamp(-1.0, 1.0);
                        c.div(&B::lit(2.0))
                            .sub(&c.mul(&c).mul(&c).div(&B::lit(24.0)))
                    };
                    let lo_c = lo.clamp(-1.0, 1.0);
                    let hi_c = hi.clamp(-1.0, 1.0);
                    (map(&lo_c), map(&hi_c))
                }
            }
        }

        DensityFunction::Clamp(c) => (B::data(c.min), B::data(c.max)),

        DensityFunction::RangeChoice(rc) => {
            let (in_lo, in_hi): (B, B) = compute_bounds_inner(&rc.when_in_range, input, visiting);
            let (out_lo, out_hi): (B, B) =
                compute_bounds_inner(&rc.when_out_of_range, input, visiting);
            (in_lo.min(&out_lo), in_hi.max(&out_hi))
        }

        DensityFunction::IntervalSelect(interval) => {
            let mut lo = B::lit(f64::INFINITY);
            let mut hi = B::lit(f64::NEG_INFINITY);
            for function in &interval.functions {
                let (function_lo, function_hi): (B, B) =
                    compute_bounds_inner(function, input, visiting);
                lo = lo.min(&function_lo);
                hi = hi.max(&function_hi);
            }
            if lo.value() > hi.value() {
                unbounded()
            } else {
                (lo, hi)
            }
        }

        DensityFunction::WeirdScaledSampler(_) => {
            // result = scale * noise.abs() where scale ∈ [0.5, 3.0] and
            // noise.abs() is non-negative. The upper bound is noise-parameter
            // dependent, so leave it unbounded for branch-elision purposes.
            (B::lit(0.0), B::lit(f64::INFINITY))
        }

        DensityFunction::EndIslands => (B::lit(-100.0), B::lit(80.0)),

        DensityFunction::BlendAlpha(_) => (B::lit(1.0), B::lit(1.0)),
        DensityFunction::BlendOffset(_) => (B::lit(0.0), B::lit(0.0)),
        DensityFunction::BlendDensity(bd) => compute_bounds_inner(&bd.input, input, visiting),

        DensityFunction::Marker(m) => compute_bounds_inner(&m.wrapped, input, visiting),

        DensityFunction::FindTopSurface(fts) => {
            // Returns a Y coordinate in [lower_bound, upper_bound rounded down].
            // upper_bound is itself a DF — its static upper bound caps the result.
            let (_, upper): (B, B) = compute_bounds_inner(&fts.upper_bound, input, visiting);
            (B::data_i32(fts.lower_bound), upper)
        }
    }
}
