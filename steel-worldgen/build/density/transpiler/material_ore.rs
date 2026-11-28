//! bounds the materialore prefill to y levels where a rule may accept a block

use std::collections::BTreeMap;

use proc_macro2::{Ident, TokenStream};
use quote::quote;

use crate::data;
use crate::density::DensityFunction;

/// height of the required dense prefix starting at `min_y`
pub(crate) fn value_height(
    densities: &[DensityFunction],
    registry: &BTreeMap<String, DensityFunction>,
    min_y: i32,
    height: usize,
) -> usize {
    let mut visiting = Vec::new();
    for relative_y in (0..height).rev() {
        let Some(y) = i32::try_from(relative_y)
            .ok()
            .and_then(|offset| min_y.checked_add(offset))
        else {
            return height;
        };

        if densities.iter().any(|density| {
            !constant_at_y(density, registry, y, &mut visiting).is_some_and(|value| value <= 0.0)
        }) {
            return relative_y + 1;
        }
    }

    0
}

fn constant_at_y<'a>(
    density: &'a DensityFunction,
    registry: &'a BTreeMap<String, DensityFunction>,
    y: i32,
    visiting: &mut Vec<&'a str>,
) -> Option<f32> {
    match density {
        DensityFunction::Constant(value) => Some(value.value as f32),
        DensityFunction::Reference(reference) => {
            if visiting.contains(&reference.id.as_str()) {
                return None;
            }

            let target = registry.get(&reference.id)?;
            visiting.push(&reference.id);

            let value = constant_at_y(target, registry, y, visiting);
            visiting.pop();

            value
        }
        DensityFunction::YClampedGradient(gradient) => {
            let span = gradient.to_y.checked_sub(gradient.from_y)?;
            if span <= 0 {
                return None;
            }

            let coordinate = y
                .clamp(gradient.from_y, gradient.to_y)
                .checked_sub(gradient.from_y)?;

            let from = gradient.from_value as f32;
            Some(from + coordinate as f32 * ((gradient.to_value as f32 - from) / span as f32))
        }
        DensityFunction::RangeChoice(choice) => {
            let input = constant_at_y(&choice.input, registry, y, visiting)?;
            let branch =
                if input >= choice.min_inclusive as f32 && input < choice.max_exclusive as f32 {
                    &choice.when_in_range
                } else {
                    &choice.when_out_of_range
                };

            constant_at_y(branch, registry, y, visiting)
        }
        _ => None,
    }
}

pub(crate) fn value_height_tokens(
    densities: &[DensityFunction],
    registry: &BTreeMap<String, DensityFunction>,
    settings: &Ident,
) -> TokenStream {
    if densities.is_empty() {
        return quote! { 0 };
    }
    let slots = quote! { __slots };
    let checks: Vec<TokenStream> = densities
        .iter()
        .map(|density| {
            let value = constant_at_y_tokens(density, registry, &slots, &mut Vec::new());
            quote! {
                !({
                    let __value: Option<f32> = #value;
                    __value.is_some_and(|__value| __value <= 0.0)
                })
            }
        })
        .collect();
    quote! {
        static VALUE_HEIGHT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *VALUE_HEIGHT.get_or_init(|| {
            let __slots = steel_worldgen::data::slots();
            let __height = #settings::HEIGHT as usize;
            for __relative_y in (0..__height).rev() {
                let Some(y) = i32::try_from(__relative_y)
                    .ok()
                    .and_then(|offset| #settings::MIN_Y.checked_add(offset))
                else {
                    return __height;
                };
                let _ = y;
                if #(#checks)||* {
                    return __relative_y + 1;
                }
            }
            0
        })
    }
}

fn constant_at_y_tokens<'a>(
    density: &'a DensityFunction,
    registry: &'a BTreeMap<String, DensityFunction>,
    slots: &TokenStream,
    visiting: &mut Vec<&'a str>,
) -> TokenStream {
    match density {
        DensityFunction::Constant(value) => {
            let value = data::f32_lit(slots, value.value as f32);
            quote! { Some(#value) }
        }
        DensityFunction::Reference(reference) => {
            if visiting.contains(&reference.id.as_str()) {
                return quote! { None::<f32> };
            }
            let Some(target) = registry.get(&reference.id) else {
                return quote! { None::<f32> };
            };
            visiting.push(&reference.id);
            let value = constant_at_y_tokens(target, registry, slots, visiting);
            visiting.pop();
            value
        }
        DensityFunction::YClampedGradient(gradient) => {
            let from_y = data::i32_lit(slots, gradient.from_y);
            let to_y = data::i32_lit(slots, gradient.to_y);
            let from_value = data::f32_lit(slots, gradient.from_value as f32);
            let to_value = data::f32_lit(slots, gradient.to_value as f32);
            quote! {
                match (#to_y).checked_sub(#from_y) {
                    Some(__span) if __span > 0 => y
                        .clamp(#from_y, #to_y)
                        .checked_sub(#from_y)
                        .map(|__coordinate| {
                            let __from: f32 = #from_value;
                            __from + __coordinate as f32 * ((#to_value - __from) / __span as f32)
                        }),
                    _ => None,
                }
            }
        }
        DensityFunction::RangeChoice(choice) => {
            let input = constant_at_y_tokens(&choice.input, registry, slots, visiting);
            let min = data::f32_lit(slots, choice.min_inclusive as f32);
            let max = data::f32_lit(slots, choice.max_exclusive as f32);
            let in_range = constant_at_y_tokens(&choice.when_in_range, registry, slots, visiting);
            let out_of_range =
                constant_at_y_tokens(&choice.when_out_of_range, registry, slots, visiting);
            quote! {
                match #input {
                    Some(__input) => {
                        if __input >= #min && __input < #max {
                            #in_range
                        } else {
                            #out_of_range
                        }
                    }
                    None => None,
                }
            }
        }
        _ => quote! { None::<f32> },
    }
}
