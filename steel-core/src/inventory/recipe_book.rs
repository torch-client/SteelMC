//! Recipe-book and recipe-property packets sent to joining players.
//!
//! Every displayable recipe is sent as unlocked. Clicks on a recipe are handled
//! in [`place_recipe`](super::place_recipe).

use std::sync::OnceLock;

use rustc_hash::FxHashMap;
use steel_protocol::packets::game::{
    CRecipeBookAdd, CUpdateRecipes, RecipeBookAddEntry, RecipeDisplay, RecipeDisplayEntry,
    SlotDisplay, StonecutterEntry,
};
use steel_registry::data_components::vanilla_components::DYE;
use steel_registry::holder::RegistryHolder;
use steel_registry::holder_set::RegistryHolderSet;
use steel_registry::item_stack_template::ItemStackTemplate;
use steel_registry::items::{Item, ItemRef};
use steel_registry::recipe::{
    CookingBookCategory, CookingRecipe, CraftingBookCategory, CraftingRecipe, Ingredient,
    RecipeBookCategory, RecipeBookCategoryKind, RecipeData as _, RecipeProperties, SmithingRecipe,
    StonecuttingRecipe, UntypedRecipeRef, vanilla_recipe_book_categories as categories,
    vanilla_recipe_types as types,
};
use steel_registry::{REGISTRY, RegistryEntry, TaggedRegistryExt, vanilla_items};
use steel_utils::Identifier;

struct RecipeBook {
    properties: CUpdateRecipes,
    book: CRecipeBookAdd,
    /// The recipe behind each book entry, indexed by display id.
    recipes: Vec<UntypedRecipeRef>,
}

static BOOK: OnceLock<RecipeBook> = OnceLock::new();

/// Returns the recipe property sets and stonecutter list, then the full recipe book.
pub fn recipe_packets() -> (CUpdateRecipes, CRecipeBookAdd) {
    let book = BOOK.get_or_init(build);
    (book.properties.clone(), book.book.clone())
}

/// Returns the recipe and layout the client knows by this display id.
pub fn recipe_by_display_id(id: i32) -> Option<(UntypedRecipeRef, &'static RecipeDisplay)> {
    let book = BOOK.get_or_init(build);
    let index = usize::try_from(id).ok()?;
    let recipe = *book.recipes.get(index)?;
    Some((recipe, &book.book.entries.get(index)?.contents.display))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Crafting,
    Smelting,
    Blasting,
    Smoking,
    Campfire,
    Stonecutting,
    Smithing,
}

impl Kind {
    fn of(recipe: UntypedRecipeRef) -> Option<Self> {
        let key = &recipe.recipe_type().key;
        [
            (types::CRAFTING.key(), Self::Crafting),
            (types::SMELTING.key(), Self::Smelting),
            (types::BLASTING.key(), Self::Blasting),
            (types::SMOKING.key(), Self::Smoking),
            (types::CAMPFIRE_COOKING.key(), Self::Campfire),
            (types::STONECUTTING.key(), Self::Stonecutting),
            (types::SMITHING.key(), Self::Smithing),
        ]
        .into_iter()
        .find_map(|(type_key, kind)| (type_key == key).then_some(kind))
    }

    fn category(self, book: Option<RecipeBookCategoryKind>) -> &'static RecipeBookCategory {
        let cooking = match book {
            Some(RecipeBookCategoryKind::Cooking(category)) => category,
            _ => CookingBookCategory::Misc,
        };
        match self {
            Self::Crafting => match book {
                Some(RecipeBookCategoryKind::Crafting(CraftingBookCategory::Building)) => {
                    &categories::CRAFTING_BUILDING_BLOCKS
                }
                Some(RecipeBookCategoryKind::Crafting(CraftingBookCategory::Redstone)) => {
                    &categories::CRAFTING_REDSTONE
                }
                Some(RecipeBookCategoryKind::Crafting(CraftingBookCategory::Equipment)) => {
                    &categories::CRAFTING_EQUIPMENT
                }
                _ => &categories::CRAFTING_MISC,
            },
            Self::Smelting => match cooking {
                CookingBookCategory::Food => &categories::FURNACE_FOOD,
                CookingBookCategory::Blocks => &categories::FURNACE_BLOCKS,
                CookingBookCategory::Misc => &categories::FURNACE_MISC,
            },
            Self::Blasting => match cooking {
                CookingBookCategory::Blocks => &categories::BLAST_FURNACE_BLOCKS,
                CookingBookCategory::Food | CookingBookCategory::Misc => {
                    &categories::BLAST_FURNACE_MISC
                }
            },
            Self::Smoking => &categories::SMOKER_FOOD,
            Self::Campfire => &categories::CAMPFIRE,
            Self::Stonecutting => &categories::STONECUTTER,
            Self::Smithing => &categories::SMITHING,
        }
    }

    fn station(self) -> ItemRef {
        match self {
            Self::Crafting => &*vanilla_items::CRAFTING_TABLE,
            Self::Smelting => &*vanilla_items::FURNACE,
            Self::Blasting => &*vanilla_items::BLAST_FURNACE,
            Self::Smoking => &*vanilla_items::SMOKER,
            Self::Campfire => &*vanilla_items::CAMPFIRE,
            Self::Stonecutting => &*vanilla_items::STONECUTTER,
            Self::Smithing => &*vanilla_items::SMITHING_TABLE,
        }
    }
}

fn holder_set(ingredient: &Ingredient) -> RegistryHolderSet<Item> {
    match ingredient {
        Ingredient::Empty => RegistryHolderSet::Direct(Vec::new()),
        Ingredient::Item(item) => RegistryHolderSet::Direct(vec![*item]),
        Ingredient::Tag(tag) if REGISTRY.items.get_tag(tag).is_some() => {
            RegistryHolderSet::Tag(tag.clone())
        }
        Ingredient::Tag(_) => RegistryHolderSet::Direct(Vec::new()),
        Ingredient::Choice(items) => RegistryHolderSet::Direct(items.to_vec()),
    }
}

fn display(ingredient: &Ingredient) -> SlotDisplay {
    if ingredient.is_empty() {
        SlotDisplay::Empty
    } else {
        SlotDisplay::Tag(holder_set(ingredient))
    }
}

fn optional_display(ingredient: Option<&Ingredient>) -> SlotDisplay {
    ingredient.map_or(SlotDisplay::Empty, display)
}

fn stack(template: &ItemStackTemplate) -> SlotDisplay {
    SlotDisplay::ItemStack(template.clone())
}

fn stack_with_count(template: &ItemStackTemplate, count: i32) -> SlotDisplay {
    ItemStackTemplate::try_with_count_and_patch(
        template.item(),
        count,
        template.components().clone(),
    )
    .map_or_else(|_| stack(template), SlotDisplay::ItemStack)
}

fn crafting_displays(recipe: &CraftingRecipe, station: &SlotDisplay) -> Vec<RecipeDisplay> {
    match recipe {
        CraftingRecipe::Shaped(recipe) => vec![RecipeDisplay::Shaped {
            width: recipe.width,
            height: recipe.height,
            ingredients: recipe.pattern.iter().map(display).collect(),
            result: stack(&recipe.result),
            station: station.clone(),
        }],
        CraftingRecipe::Shapeless(recipe) => vec![RecipeDisplay::Shapeless {
            ingredients: recipe.ingredients.iter().map(display).collect(),
            result: stack(&recipe.result),
            station: station.clone(),
        }],
        CraftingRecipe::Transmute(recipe) => {
            let material = display(&recipe.material);
            let mut ingredients = vec![display(&recipe.input)];
            let mut displays = Vec::new();
            for material_count in recipe.min_material_count..=recipe.max_material_count {
                ingredients.push(material.clone());
                let base = recipe.result.as_ref().map_or(1, ItemStackTemplate::count);
                let count = if recipe.add_material_count_to_result {
                    base.saturating_add(i32::try_from(material_count).unwrap_or(i32::MAX))
                } else {
                    base
                };
                let result = match &recipe.result {
                    Some(result) => stack_with_count(result, count),
                    None => SlotDisplay::Composite(
                        recipe
                            .input
                            .get_items()
                            .into_iter()
                            .map(|item| stack_with_count(&ItemStackTemplate::new(item), count))
                            .collect(),
                    ),
                };
                displays.push(RecipeDisplay::Shapeless {
                    ingredients: ingredients.clone(),
                    result,
                    station: station.clone(),
                });
            }
            displays
        }
        CraftingRecipe::Dye(recipe) => {
            let dye_id = REGISTRY.data_components.get_id(DYE).unwrap_or_default();
            let dyes = SlotDisplay::OnlyWithComponent(Box::new(display(&recipe.dye)), dye_id);
            let target = display(&recipe.target);
            vec![RecipeDisplay::Shapeless {
                ingredients: vec![target.clone(), dyes.clone()],
                result: SlotDisplay::Dyed(Box::new(dyes), Box::new(target)),
                station: station.clone(),
            }]
        }
        CraftingRecipe::Imbue(recipe) => {
            let material = display(&recipe.material);
            let source = SlotDisplay::WithAnyPotion(Box::new(display(&recipe.source)));
            let mut ingredients = vec![material; 9];
            ingredients[4] = source;
            vec![RecipeDisplay::Shaped {
                width: 3,
                height: 3,
                ingredients,
                result: SlotDisplay::WithAnyPotion(Box::new(stack(&recipe.result))),
                station: station.clone(),
            }]
        }
        _ => Vec::new(),
    }
}

fn smithing_display(recipe: &SmithingRecipe, station: SlotDisplay) -> RecipeDisplay {
    match recipe {
        SmithingRecipe::Transform(recipe) => RecipeDisplay::Smithing {
            template: optional_display(recipe.template.as_ref()),
            base: display(&recipe.base),
            addition: optional_display(recipe.addition.as_ref()),
            result: stack(&recipe.result),
            station,
        },
        SmithingRecipe::Trim(recipe) => {
            let base = display(&recipe.base);
            let material = display(&recipe.addition);
            RecipeDisplay::Smithing {
                template: display(&recipe.template),
                base: base.clone(),
                addition: material.clone(),
                result: SlotDisplay::SmithingTrim(
                    Box::new(base),
                    Box::new(material),
                    RegistryHolder::reference(recipe.pattern),
                ),
                station,
            }
        }
    }
}

fn displays(recipe: UntypedRecipeRef, kind: Kind) -> Vec<RecipeDisplay> {
    let station = SlotDisplay::Item(kind.station());
    match kind {
        Kind::Crafting => recipe
            .downcast_data::<CraftingRecipe>()
            .map(|data| crafting_displays(data, &station))
            .unwrap_or_default(),
        Kind::Smelting | Kind::Blasting | Kind::Smoking | Kind::Campfire => recipe
            .downcast_data::<CookingRecipe>()
            .map(|data| {
                vec![RecipeDisplay::Furnace {
                    ingredient: display(&data.ingredient),
                    fuel: SlotDisplay::AnyFuel,
                    result: stack(&data.result),
                    station,
                    duration: data.cooking_time,
                    experience: data.experience,
                }]
            })
            .unwrap_or_default(),
        Kind::Stonecutting => recipe
            .downcast_data::<StonecuttingRecipe>()
            .map(|data| {
                vec![RecipeDisplay::Stonecutter {
                    input: display(&data.ingredient),
                    result: stack(&data.result),
                    station,
                }]
            })
            .unwrap_or_default(),
        Kind::Smithing => recipe
            .downcast_data::<SmithingRecipe>()
            .map(|data| vec![smithing_display(data, station)])
            .unwrap_or_default(),
    }
}

/// The vanilla property sets the client uses to filter furnace and smithing slots.
fn property_inputs(
    recipe: UntypedRecipeRef,
    kind: Kind,
) -> Vec<(&'static str, &'static Ingredient)> {
    match kind {
        Kind::Smelting | Kind::Blasting | Kind::Smoking | Kind::Campfire => {
            let key = match kind {
                Kind::Smelting => "furnace_input",
                Kind::Blasting => "blast_furnace_input",
                Kind::Smoking => "smoker_input",
                _ => "campfire_input",
            };
            recipe
                .downcast_data::<CookingRecipe>()
                .map(|data| vec![(key, &data.ingredient)])
                .unwrap_or_default()
        }
        Kind::Smithing => match recipe.downcast_data::<SmithingRecipe>() {
            Some(SmithingRecipe::Transform(data)) => {
                let mut inputs = vec![("smithing_base", &data.base)];
                inputs.extend(data.template.as_ref().map(|t| ("smithing_template", t)));
                inputs.extend(data.addition.as_ref().map(|a| ("smithing_addition", a)));
                inputs
            }
            Some(SmithingRecipe::Trim(data)) => vec![
                ("smithing_base", &data.base),
                ("smithing_template", &data.template),
                ("smithing_addition", &data.addition),
            ],
            None => Vec::new(),
        },
        _ => Vec::new(),
    }
}

fn properties(recipe: UntypedRecipeRef) -> Option<&'static RecipeProperties> {
    recipe.data().properties()
}

fn build() -> RecipeBook {
    const PROPERTY_SETS: [&str; 7] = [
        "smithing_base",
        "smithing_template",
        "smithing_addition",
        "furnace_input",
        "blast_furnace_input",
        "smoker_input",
        "campfire_input",
    ];
    let mut property_items: FxHashMap<&'static str, Vec<ItemRef>> =
        PROPERTY_SETS.iter().map(|key| (*key, Vec::new())).collect();
    let mut stonecutter_recipes = Vec::new();
    let mut entries = Vec::new();
    let mut recipes = Vec::new();
    let mut groups: FxHashMap<&str, usize> = FxHashMap::default();

    for recipe in REGISTRY.recipes.iter() {
        let Some(kind) = Kind::of(recipe) else {
            continue;
        };
        let props = properties(recipe);
        let special = props.is_none_or(|p| p.special);
        let placement = props.and_then(|p| p.placement.as_ref());
        if !special && placement.is_some_and(|p| p.is_impossible_to_place()) {
            continue;
        }

        for (key, ingredient) in property_inputs(recipe, kind) {
            let items = property_items.entry(key).or_default();
            for item in ingredient.get_items() {
                if !items.contains(&item) {
                    items.push(item);
                }
            }
        }
        if kind == Kind::Stonecutting
            && let Some(data) = recipe.downcast_data::<StonecuttingRecipe>()
        {
            stonecutter_recipes.push(StonecutterEntry {
                input: holder_set(&data.ingredient),
                option_display: stack(&data.result),
            });
        }

        let book = props.and_then(|p| p.recipe_book.as_ref());
        let category = kind.category(book.map(|b| b.category)).id();
        let group = book
            .and_then(|b| b.group.as_deref())
            .filter(|group| !group.is_empty())
            .map(|group| {
                let next = groups.len();
                *groups.entry(group).or_insert(next)
            });
        let crafting_requirements: Option<Vec<RegistryHolderSet<Item>>> = (!special).then(|| {
            placement
                .map(|p| p.ingredients.iter().map(holder_set).collect())
                .unwrap_or_default()
        });

        for display in displays(recipe, kind) {
            recipes.push(recipe);
            entries.push(RecipeBookAddEntry {
                contents: RecipeDisplayEntry {
                    id: entries.len(),
                    display,
                    group,
                    category,
                    crafting_requirements: crafting_requirements.clone(),
                },
                notification: false,
                highlight: false,
            });
        }
    }

    let property_sets = PROPERTY_SETS
        .iter()
        .map(|key| {
            (
                Identifier::vanilla_static(*key),
                property_items.remove(key).unwrap_or_default(),
            )
        })
        .collect();
    RecipeBook {
        properties: CUpdateRecipes {
            property_sets,
            stonecutter_recipes,
        },
        book: CRecipeBookAdd {
            entries,
            replace: true,
        },
        recipes,
    }
}
