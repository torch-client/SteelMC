//! Static bounds analysis for density function subtrees.
//!
//! Computes conservative `(lower, upper)` intervals used during codegen to elide
//! unreachable branches (for example `min`/`max` when one operand is already
//! bounded). Resolves `Reference` nodes through the build-time registry.

use std::rc::Rc;

use proc_macro2::{Ident, Literal, TokenStream};
use quote::{format_ident, quote};
use rustc_hash::FxHashMap;

use crate::data;
use crate::density::{DensityFunction, MappedType, TwoArgType};

use super::TranspilerInput;

/// Static (lower, upper) bounds for a density function subtree.
///
/// Returned bounds satisfy `lower <= eval(df) <= upper` at runtime for all
/// inputs the function can be sampled at. When tight bounds aren't derivable
/// (e.g., free-form noise with unknown amplitude product, or potentially
/// unbounded operations like reciprocal), the corresponding side is set to
/// `f32::NEG_INFINITY` / `f32::INFINITY` and downstream short-circuit
/// optimizations correctly fall through to the unconditional codegen.
///
/// Mirrors the static-bounds analysis used by C2ME's
/// `MaxShortNode`/`MinShortNode` rewriters, with one extension: we resolve
/// `Reference` nodes through the build-time registry so cross-function
/// bounds propagate.
pub(super) fn compute_bounds<B: Bound>(df: &DensityFunction, input: &TranspilerInput) -> (B, B) {
    compute_bounds_inner(df, input, &mut Vec::new())
}

pub(super) trait Bound: Clone {
    fn lit(value: f32) -> Self;
    fn data(value: f32) -> Self;
    fn data_i32(value: i32) -> Self;
    fn data_i32_span(to: i32, from: i32) -> Self;
    fn value(&self) -> f32;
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
    fn lowest(&self, candidate: &Self) -> Self;
    #[must_use]
    fn highest(&self, candidate: &Self) -> Self;
    #[must_use]
    fn clamp(&self, min: f32, max: f32) -> Self;
    #[must_use]
    fn lerp(alpha: &Self, first: &Self, second: &Self) -> Self;
}

#[expect(
    clippy::float_cmp,
    reason = "exact lerp endpoints avoid NaNs when the other bound is infinite"
)]
fn lerp_value(alpha: f32, first: f32, second: f32) -> f32 {
    if alpha == 0.0 {
        first
    } else if alpha == 1.0 {
        second
    } else {
        first + alpha * (second - first)
    }
}

fn lowest_value(current: f32, candidate: f32) -> f32 {
    if candidate < current { candidate } else { current }
}

fn highest_value(current: f32, candidate: f32) -> f32 {
    if candidate > current { candidate } else { current }
}

impl Bound for f32 {
    fn lit(value: f32) -> Self {
        value
    }
    fn data(value: f32) -> Self {
        value
    }
    fn data_i32(value: i32) -> Self {
        value as Self
    }
    fn data_i32_span(to: i32, from: i32) -> Self {
        (to - from) as Self
    }
    fn value(&self) -> f32 {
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
    fn lowest(&self, candidate: &Self) -> Self {
        lowest_value(*self, *candidate)
    }
    fn highest(&self, candidate: &Self) -> Self {
        highest_value(*self, *candidate)
    }
    fn clamp(&self, min: f32, max: f32) -> Self {
        Self::clamp(*self, min, max)
    }
    fn lerp(alpha: &Self, first: &Self, second: &Self) -> Self {
        lerp_value(*alpha, *first, *second)
    }
}

#[derive(Debug, Clone)]
pub(super) struct Sym {
    value: f32,
    has_data: bool,
    expr: Rc<SymExpr>,
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Min,
    Max,
    Lowest,
    Highest,
}

#[derive(Debug)]
enum SymExpr {
    Lit,
    F32,
    I32(i32),
    I32Span(i32, i32),
    Neg(Sym),
    Abs(Sym),
    Clamp(Sym, f32, f32),
    Binary(Op, Sym, Sym),
    Lerp(Sym, Sym, Sym),
}

struct Render<'a> {
    slots: &'a TokenStream,
    uses: FxHashMap<*const SymExpr, usize>,
    names: FxHashMap<*const SymExpr, Ident>,
    lets: Vec<TokenStream>,
}

fn f32_token(value: f32) -> TokenStream {
    if value.is_finite() {
        let lit = Literal::f32_unsuffixed(value);
        quote! { #lit }
    } else if value.is_nan() {
        quote! { f32::NAN }
    } else if value > 0.0 {
        quote! { f32::INFINITY }
    } else {
        quote! { f32::NEG_INFINITY }
    }
}

impl Sym {
    fn node(value: f32, expr: SymExpr) -> Self {
        let has_data = match &expr {
            SymExpr::Lit => false,
            SymExpr::F32 | SymExpr::I32(_) | SymExpr::I32Span(..) => true,
            SymExpr::Neg(a) | SymExpr::Abs(a) | SymExpr::Clamp(a, ..) => a.has_data,
            SymExpr::Binary(_, a, b) => a.has_data || b.has_data,
            SymExpr::Lerp(a, b, c) => a.has_data || b.has_data || c.has_data,
        };
        if !has_data {
            return Self::lit(value);
        }
        Self {
            value,
            has_data,
            expr: Rc::new(expr),
        }
    }

    fn infinite_lit(&self) -> bool {
        !self.has_data && self.value.is_infinite()
    }

    fn binary(op: Op, a: &Self, b: &Self, value: f32) -> Self {
        Self::node(value, SymExpr::Binary(op, a.clone(), b.clone()))
    }

    fn select(op: Op, a: &Self, b: &Self, value: f32) -> Self {
        if b.infinite_lit() && a.value.to_bits() == value.to_bits() {
            return a.clone();
        }
        if a.infinite_lit() && b.value.to_bits() == value.to_bits() {
            return b.clone();
        }
        Self::binary(op, a, b, value)
    }

    pub(super) const fn has_data(&self) -> bool {
        self.has_data
    }

    pub(super) fn is_atom(&self) -> bool {
        matches!(&*self.expr, SymExpr::F32 | SymExpr::I32(_))
    }

    pub(super) fn render(&self, slots: &TokenStream) -> TokenStream {
        let mut render = Render {
            slots,
            uses: FxHashMap::default(),
            names: FxHashMap::default(),
            lets: Vec::new(),
        };
        self.count(&mut render.uses);
        let expr = self.emit(&mut render);
        if render.lets.is_empty() {
            expr
        } else {
            let lets = render.lets;
            quote! {{ #(#lets)* #expr }}
        }
    }

    fn children(&self) -> Vec<&Self> {
        match &*self.expr {
            SymExpr::Lit | SymExpr::F32 | SymExpr::I32(_) | SymExpr::I32Span(..) => Vec::new(),
            SymExpr::Neg(a) | SymExpr::Abs(a) | SymExpr::Clamp(a, ..) => vec![a],
            SymExpr::Binary(_, a, b) => vec![a, b],
            SymExpr::Lerp(a, b, c) => vec![a, b, c],
        }
    }

    fn count(&self, uses: &mut FxHashMap<*const SymExpr, usize>) {
        let seen = uses.entry(Rc::as_ptr(&self.expr)).or_insert(0);
        *seen += 1;
        if *seen == 1 {
            for child in self.children() {
                child.count(uses);
            }
        }
    }

    fn emit(&self, render: &mut Render<'_>) -> TokenStream {
        let key = Rc::as_ptr(&self.expr);
        if let Some(name) = render.names.get(&key) {
            return quote! { #name };
        }
        let slots = render.slots;
        let body = match &*self.expr {
            SymExpr::Lit => return f32_token(self.value),
            SymExpr::F32 => return data::f32_lit(slots, self.value),
            SymExpr::I32(value) => {
                let value = data::i32_lit(slots, *value);
                return quote! { (#value as f32) };
            }
            SymExpr::I32Span(to, from) => {
                let to = data::i32_lit(slots, *to);
                let from = data::i32_lit(slots, *from);
                return quote! { ((#to - #from) as f32) };
            }
            SymExpr::Neg(a) => {
                let a = a.emit(render);
                quote! { (-#a) }
            }
            SymExpr::Abs(a) => {
                let a = a.emit(render);
                quote! { f32::abs(#a) }
            }
            SymExpr::Clamp(a, min, max) => {
                let a = a.emit(render);
                let min = f32_token(*min);
                let max = f32_token(*max);
                quote! { f32::clamp(#a, #min, #max) }
            }
            SymExpr::Binary(op, a, b) => {
                let a = a.emit(render);
                let b = b.emit(render);
                match op {
                    Op::Add => quote! { (#a + #b) },
                    Op::Sub => quote! { (#a - #b) },
                    Op::Mul => quote! { (#a * #b) },
                    Op::Div => quote! { (#a / #b) },
                    Op::Min => quote! { f32::min(#a, #b) },
                    Op::Max => quote! { f32::max(#a, #b) },
                    Op::Lowest => quote! {{
                        let __current: f32 = #a;
                        let __candidate: f32 = #b;
                        if __candidate < __current { __candidate } else { __current }
                    }},
                    Op::Highest => quote! {{
                        let __current: f32 = #a;
                        let __candidate: f32 = #b;
                        if __candidate > __current { __candidate } else { __current }
                    }},
                }
            }
            SymExpr::Lerp(alpha, first, second) => {
                let alpha = alpha.emit(render);
                let first = first.emit(render);
                let second = second.emit(render);
                quote! {{
                    let __alpha: f32 = #alpha;
                    let __first: f32 = #first;
                    let __second: f32 = #second;
                    if __alpha == 0.0 {
                        __first
                    } else if __alpha == 1.0 {
                        __second
                    } else {
                        __first + __alpha * (__second - __first)
                    }
                }}
            }
        };
        if render.uses.get(&key).copied().unwrap_or(0) > 1 {
            let name = format_ident!("__d{}", render.lets.len());
            render.lets.push(quote! { let #name: f32 = #body; });
            render.names.insert(key, name.clone());
            quote! { #name }
        } else {
            body
        }
    }
}

impl Bound for Sym {
    fn lit(value: f32) -> Self {
        Self {
            value,
            has_data: false,
            expr: Rc::new(SymExpr::Lit),
        }
    }
    fn data(value: f32) -> Self {
        Self::node(value, SymExpr::F32)
    }
    fn data_i32(value: i32) -> Self {
        Self::node(value as f32, SymExpr::I32(value))
    }
    fn data_i32_span(to: i32, from: i32) -> Self {
        Self::node((to - from) as f32, SymExpr::I32Span(to, from))
    }
    fn value(&self) -> f32 {
        self.value
    }
    fn add(&self, other: &Self) -> Self {
        Self::binary(Op::Add, self, other, self.value + other.value)
    }
    fn sub(&self, other: &Self) -> Self {
        Self::binary(Op::Sub, self, other, self.value - other.value)
    }
    fn mul(&self, other: &Self) -> Self {
        Self::binary(Op::Mul, self, other, self.value * other.value)
    }
    fn div(&self, other: &Self) -> Self {
        Self::binary(Op::Div, self, other, self.value / other.value)
    }
    fn neg(&self) -> Self {
        Self::node(-self.value, SymExpr::Neg(self.clone()))
    }
    fn abs(&self) -> Self {
        Self::node(self.value.abs(), SymExpr::Abs(self.clone()))
    }
    fn min(&self, other: &Self) -> Self {
        Self::select(Op::Min, self, other, self.value.min(other.value))
    }
    fn max(&self, other: &Self) -> Self {
        Self::select(Op::Max, self, other, self.value.max(other.value))
    }
    fn lowest(&self, candidate: &Self) -> Self {
        Self::select(
            Op::Lowest,
            self,
            candidate,
            lowest_value(self.value, candidate.value),
        )
    }
    fn highest(&self, candidate: &Self) -> Self {
        Self::select(
            Op::Highest,
            self,
            candidate,
            highest_value(self.value, candidate.value),
        )
    }
    fn clamp(&self, min: f32, max: f32) -> Self {
        Self::node(self.value.clamp(min, max), SymExpr::Clamp(self.clone(), min, max))
    }
    #[expect(
        clippy::float_cmp,
        reason = "exact lerp endpoints avoid NaNs when the other bound is infinite"
    )]
    fn lerp(alpha: &Self, first: &Self, second: &Self) -> Self {
        let value = lerp_value(alpha.value, first.value, second.value);
        if alpha.has_data {
            return Self::node(
                value,
                SymExpr::Lerp(alpha.clone(), first.clone(), second.clone()),
            );
        }
        if alpha.value == 0.0 {
            first.clone()
        } else if alpha.value == 1.0 {
            second.clone()
        } else {
            first.add(&alpha.mul(&second.sub(first)))
        }
    }
}

fn unbounded<B: Bound>() -> (B, B) {
    (B::lit(f32::NEG_INFINITY), B::lit(f32::INFINITY))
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
        DensityFunction::Constant(c) => (B::data(c.value as f32), B::data(c.value as f32)),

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
            if g.to_y.checked_sub(g.from_y).is_none_or(|span| span <= 0) {
                return unbounded();
            }
            let from = B::data(g.from_value as f32);
            let span = B::data_i32_span(g.to_y, g.from_y);
            let step = B::data(g.to_value as f32).sub(&from).div(&span);
            let end = from.add(&span.mul(&step));
            (from.min(&end), from.max(&end))
        }

        DensityFunction::Noise(_)
        | DensityFunction::ShiftedNoise(_)
        | DensityFunction::ShiftA(_)
        | DensityFunction::ShiftB(_)
        | DensityFunction::Shift(_)
        | DensityFunction::Spline(_)
        | DensityFunction::BlendedNoise(_) => unbounded(),

        DensityFunction::Lerp(l) => {
            let (alpha_lo, alpha_hi): (B, B) = compute_bounds_inner(&l.alpha, input, visiting);
            let (first_lo, first_hi): (B, B) = compute_bounds_inner(&l.first, input, visiting);
            let (second_lo, second_hi): (B, B) =
                compute_bounds_inner(&l.second, input, visiting);
            let mut lo = B::lit(f32::INFINITY);
            let mut hi = B::lit(f32::NEG_INFINITY);
            for alpha in [&alpha_lo, &alpha_hi] {
                for first in [&first_lo, &first_hi] {
                    for second in [&second_lo, &second_hi] {
                        let value = B::lerp(alpha, first, second);
                        if value.value().is_nan() {
                            return unbounded();
                        }
                        lo = lo.min(&value);
                        hi = hi.max(&value);
                    }
                }
            }
            (lo, hi)
        }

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
                    let mut lo = B::lit(f32::INFINITY);
                    let mut hi = B::lit(f32::NEG_INFINITY);
                    for c in &candidates {
                        if c.value().is_nan() {
                            return unbounded();
                        }
                        lo = lo.lowest(c);
                        hi = hi.highest(c);
                    }
                    (lo, hi)
                }
                TwoArgType::Min => (a_lo.min(&b_lo), a_hi.min(&b_hi)),
                TwoArgType::Max => (a_lo.max(&b_lo), a_hi.max(&b_hi)),
                TwoArgType::Sub => (a_lo.sub(&b_hi), a_hi.sub(&b_lo)),
                TwoArgType::Div => {
                    if b_lo.value() <= 0.0 && b_hi.value() >= 0.0 {
                        unbounded()
                    } else {
                        let candidates = [
                            a_lo.div(&b_lo),
                            a_lo.div(&b_hi),
                            a_hi.div(&b_lo),
                            a_hi.div(&b_hi),
                        ];
                        let mut lo = B::lit(f32::INFINITY);
                        let mut hi = B::lit(f32::NEG_INFINITY);
                        for c in &candidates {
                            if c.value().is_nan() {
                                return unbounded();
                            }
                            lo = lo.lowest(c);
                            hi = hi.highest(c);
                        }
                        (lo, hi)
                    }
                }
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
                MappedType::Negate => (hi.neg(), lo.neg()),
            }
        }

        DensityFunction::Clamp(c) => (B::data(c.min as f32), B::data(c.max as f32)),

        DensityFunction::RangeChoice(rc) => {
            let (in_lo, in_hi): (B, B) = compute_bounds_inner(&rc.when_in_range, input, visiting);
            let (out_lo, out_hi): (B, B) =
                compute_bounds_inner(&rc.when_out_of_range, input, visiting);
            (in_lo.min(&out_lo), in_hi.max(&out_hi))
        }

        DensityFunction::IntervalSelect(interval) => {
            let mut lo = B::lit(f32::INFINITY);
            let mut hi = B::lit(f32::NEG_INFINITY);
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

        DensityFunction::WeirdScaledSampler(_) | DensityFunction::DistanceToPoint(_) => {
            // Both functions are non-negative with no useful finite upper bound.
            (B::lit(0.0), B::lit(f32::INFINITY))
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
            let lower = B::data_i32(fts.lower_bound);
            let upper = upper.max(&lower);
            (lower, upper)
        }

        DensityFunction::Slice(s) => compute_bounds_inner(&s.input, input, visiting),
    }
}
