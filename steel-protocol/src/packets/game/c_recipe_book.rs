use std::io::{Error, Result, Write};

use steel_macros::ClientPacket;
use steel_registry::holder::RegistryHolder;
use steel_registry::holder_set::RegistryHolderSet;
use steel_registry::item_stack_template::ItemStackTemplate;
use steel_registry::items::{Item, ItemRef};
use steel_registry::packets::play::{C_RECIPE_BOOK_ADD, C_UPDATE_RECIPES};
use steel_registry::trim_pattern::TrimPattern;
use steel_registry::RegistryEntry;
use steel_utils::Identifier;
use steel_utils::codec::VarInt;
use steel_utils::serial::WriteTo;

fn write_id(id: usize, writer: &mut impl Write) -> Result<()> {
    let id = i32::try_from(id).map_err(|_| Error::other(format!("id out of range: {id}")))?;
    VarInt(id).write(writer)
}

fn write_len(len: usize, writer: &mut impl Write) -> Result<()> {
    write_id(len, writer)
}

fn write_list<T, W: Write>(
    values: &[T],
    writer: &mut W,
    mut write: impl FnMut(&T, &mut W) -> Result<()>,
) -> Result<()> {
    write_len(values.len(), writer)?;
    for value in values {
        write(value, writer)?;
    }
    Ok(())
}

/// How one recipe slot or result is drawn by the client, in `slot_display` registry order.
#[derive(Clone, Debug)]
pub enum SlotDisplay {
    Empty,
    AnyFuel,
    WithAnyPotion(Box<Self>),
    OnlyWithComponent(Box<Self>, usize),
    Item(ItemRef),
    ItemStack(ItemStackTemplate),
    Tag(RegistryHolderSet<Item>),
    Dyed(Box<Self>, Box<Self>),
    SmithingTrim(Box<Self>, Box<Self>, RegistryHolder<TrimPattern>),
    WithRemainder(Box<Self>, Box<Self>),
    Composite(Vec<Self>),
}

impl SlotDisplay {
    const fn type_id(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::AnyFuel => 1,
            Self::WithAnyPotion(_) => 2,
            Self::OnlyWithComponent(..) => 3,
            Self::Item(_) => 4,
            Self::ItemStack(_) => 5,
            Self::Tag(_) => 6,
            Self::Dyed(..) => 7,
            Self::SmithingTrim(..) => 8,
            Self::WithRemainder(..) => 9,
            Self::Composite(_) => 10,
        }
    }
}

impl WriteTo for SlotDisplay {
    fn write(&self, writer: &mut impl Write) -> Result<()> {
        write_id(self.type_id(), writer)?;
        match self {
            Self::Empty | Self::AnyFuel => Ok(()),
            Self::WithAnyPotion(display) => display.write(writer),
            Self::OnlyWithComponent(display, component) => {
                display.write(writer)?;
                write_id(*component, writer)
            }
            Self::Item(item) => write_id(item.id(), writer),
            Self::ItemStack(stack) => stack.write(writer),
            Self::Tag(items) => items.write(writer),
            Self::Dyed(dye, target) => {
                dye.write(writer)?;
                target.write(writer)
            }
            Self::SmithingTrim(base, material, pattern) => {
                base.write(writer)?;
                material.write(writer)?;
                pattern.write(writer)
            }
            Self::WithRemainder(input, remainder) => {
                input.write(writer)?;
                remainder.write(writer)
            }
            Self::Composite(contents) => write_list(contents, writer, |d, w| d.write(w)),
        }
    }
}

/// A recipe layout for the recipe book, in `recipe_display` registry order.
#[derive(Clone, Debug)]
pub enum RecipeDisplay {
    Shapeless {
        ingredients: Vec<SlotDisplay>,
        result: SlotDisplay,
        station: SlotDisplay,
    },
    Shaped {
        width: usize,
        height: usize,
        ingredients: Vec<SlotDisplay>,
        result: SlotDisplay,
        station: SlotDisplay,
    },
    Furnace {
        ingredient: SlotDisplay,
        fuel: SlotDisplay,
        result: SlotDisplay,
        station: SlotDisplay,
        duration: i32,
        experience: f32,
    },
    Stonecutter {
        input: SlotDisplay,
        result: SlotDisplay,
        station: SlotDisplay,
    },
    Smithing {
        template: SlotDisplay,
        base: SlotDisplay,
        addition: SlotDisplay,
        result: SlotDisplay,
        station: SlotDisplay,
    },
}

impl WriteTo for RecipeDisplay {
    fn write(&self, writer: &mut impl Write) -> Result<()> {
        match self {
            Self::Shapeless {
                ingredients,
                result,
                station,
            } => {
                write_id(0, writer)?;
                write_list(ingredients, writer, |d, w| d.write(w))?;
                result.write(writer)?;
                station.write(writer)
            }
            Self::Shaped {
                width,
                height,
                ingredients,
                result,
                station,
            } => {
                write_id(1, writer)?;
                write_id(*width, writer)?;
                write_id(*height, writer)?;
                write_list(ingredients, writer, |d, w| d.write(w))?;
                result.write(writer)?;
                station.write(writer)
            }
            Self::Furnace {
                ingredient,
                fuel,
                result,
                station,
                duration,
                experience,
            } => {
                write_id(2, writer)?;
                ingredient.write(writer)?;
                fuel.write(writer)?;
                result.write(writer)?;
                station.write(writer)?;
                VarInt(*duration).write(writer)?;
                experience.write(writer)
            }
            Self::Stonecutter {
                input,
                result,
                station,
            } => {
                write_id(3, writer)?;
                input.write(writer)?;
                result.write(writer)?;
                station.write(writer)
            }
            Self::Smithing {
                template,
                base,
                addition,
                result,
                station,
            } => {
                write_id(4, writer)?;
                template.write(writer)?;
                base.write(writer)?;
                addition.write(writer)?;
                result.write(writer)?;
                station.write(writer)
            }
        }
    }
}

/// One recipe-book entry: display, group and category, and the ingredients used to check craftability.
#[derive(Clone, Debug)]
pub struct RecipeDisplayEntry {
    pub id: usize,
    pub display: RecipeDisplay,
    pub group: Option<usize>,
    pub category: usize,
    pub crafting_requirements: Option<Vec<RegistryHolderSet<Item>>>,
}

impl WriteTo for RecipeDisplayEntry {
    fn write(&self, writer: &mut impl Write) -> Result<()> {
        write_id(self.id, writer)?;
        self.display.write(writer)?;
        write_id(self.group.map_or(0, |group| group + 1), writer)?;
        write_id(self.category, writer)?;
        match &self.crafting_requirements {
            Some(requirements) => {
                true.write(writer)?;
                write_list(requirements, writer, |r, w| r.write(w))
            }
            None => false.write(writer),
        }
    }
}

/// A recipe-book entry with its notification and highlight flags.
#[derive(Clone, Debug)]
pub struct RecipeBookAddEntry {
    pub contents: RecipeDisplayEntry,
    pub notification: bool,
    pub highlight: bool,
}

/// Adds recipes to the client recipe book, or replaces it.
#[derive(ClientPacket, Clone, Debug)]
#[packet_id(Play = C_RECIPE_BOOK_ADD)]
pub struct CRecipeBookAdd {
    pub entries: Vec<RecipeBookAddEntry>,
    pub replace: bool,
}

impl WriteTo for CRecipeBookAdd {
    fn write(&self, writer: &mut impl Write) -> Result<()> {
        write_list(&self.entries, writer, |entry, w| {
            entry.contents.write(w)?;
            let flags = i8::from(entry.notification) | (i8::from(entry.highlight) << 1);
            flags.write(w)
        })?;
        self.replace.write(writer)
    }
}

/// One stonecutter option: the accepted input and the displayed result.
#[derive(Clone, Debug)]
pub struct StonecutterEntry {
    pub input: RegistryHolderSet<Item>,
    pub option_display: SlotDisplay,
}

/// Sends the recipe property sets and the stonecutter recipe list.
#[derive(ClientPacket, Clone, Debug)]
#[packet_id(Play = C_UPDATE_RECIPES)]
pub struct CUpdateRecipes {
    pub property_sets: Vec<(Identifier, Vec<ItemRef>)>,
    pub stonecutter_recipes: Vec<StonecutterEntry>,
}

impl WriteTo for CUpdateRecipes {
    fn write(&self, writer: &mut impl Write) -> Result<()> {
        write_list(&self.property_sets, writer, |(key, items), w| {
            key.write(w)?;
            write_list(items, w, |item, w| write_id(item.id(), w))
        })?;
        write_list(&self.stonecutter_recipes, writer, |entry, w| {
            entry.input.write(w)?;
            entry.option_display.write(w)
        })
    }
}
