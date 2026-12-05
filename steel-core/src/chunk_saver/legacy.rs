use std::io;

use steel_registry::vanilla_blocks;
use steel_utils::Identifier;
use wincode::SchemaRead;
#[cfg(test)]
use wincode::SchemaWrite;

use crate::chunk::status::ChunkStatus;

use super::{
    PersistentBlockEntity, PersistentBlockState, PersistentChunk, PersistentEntity,
    PersistentHeightmap, PersistentLightData, PersistentPoi, PersistentSection,
    PersistentStructureReference, PersistentStructureStart, PersistentTick, RegionManager,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum LegacyFormat {
    V22,
    V23,
}

impl LegacyFormat {
    pub(super) const OLDEST_VERSION: u16 = 22;

    pub(super) const fn from_version(version: u16) -> Option<Self> {
        match version {
            22 => Some(Self::V22),
            23 => Some(Self::V23),
            _ => None,
        }
    }

    pub(super) const fn version(self) -> u16 {
        match self {
            Self::V22 => 22,
            Self::V23 => 23,
        }
    }

    pub(super) const fn upgrade_status(self, status: u8) -> Option<StatusUpgrade> {
        let upgraded = match self {
            Self::V22 => match status {
                0 => ChunkStatus::Empty,
                1 => ChunkStatus::StructureStarts,
                2 => ChunkStatus::StructureReferences,
                3 => ChunkStatus::Biomes,
                4 | 5 => return Some(StatusUpgrade::RegenerateTerrain),
                6 => ChunkStatus::Terrain,
                7 => ChunkStatus::Features,
                8 => ChunkStatus::InitializeLight,
                9 => ChunkStatus::Light,
                10 => ChunkStatus::Spawn,
                11 => ChunkStatus::Full,
                _ => return None,
            },
            Self::V23 => match ChunkStatus::from_index(status as usize) {
                Some(status) => status,
                None => return None,
            },
        };
        Some(StatusUpgrade::Keep(upgraded))
    }

    pub(super) fn upgrade_chunk(
        self,
        compressed: &[u8],
        upgrade: StatusUpgrade,
    ) -> io::Result<Vec<u8>> {
        let data = zstd::decode_all(compressed)?;
        let invalid = |error: wincode::ReadError| {
            io::Error::new(io::ErrorKind::InvalidData, error.to_string())
        };
        let chunk = match self {
            Self::V22 => wincode::deserialize::<ChunkV22<'_>>(&data)
                .map(|chunk| PersistentChunk::from(ChunkV23::from(chunk)))
                .map_err(invalid)?,
            Self::V23 => wincode::deserialize::<ChunkV23<'_>>(&data)
                .map(PersistentChunk::from)
                .map_err(invalid)?,
        };
        let chunk = match upgrade {
            StatusUpgrade::Keep(_) => chunk,
            StatusUpgrade::RegenerateTerrain => chunk.without_terrain(),
        };
        RegionManager::encode_persistent(&chunk)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum StatusUpgrade {
    Keep(ChunkStatus),
    RegenerateTerrain,
}

impl StatusUpgrade {
    pub(super) const fn status(self) -> ChunkStatus {
        match self {
            Self::Keep(status) => status,
            Self::RegenerateTerrain => ChunkStatus::Biomes,
        }
    }
}

#[derive(SchemaRead)]
#[cfg_attr(test, derive(SchemaWrite))]
pub(super) struct ChunkV22<'a> {
    pub(super) last_modified: u32,
    pub(super) block_states: Vec<PersistentBlockState<'a>>,
    pub(super) biomes: Vec<Identifier>,
    pub(super) sections: Vec<PersistentSection>,
    pub(super) block_entities: Vec<PersistentBlockEntity>,
    pub(super) entities: Vec<PersistentEntity>,
    pub(super) block_ticks: Vec<PersistentTick>,
    pub(super) fluid_ticks: Vec<PersistentTick>,
    pub(super) heightmaps: Vec<PersistentHeightmap>,
    pub(super) light: PersistentLightData,
    pub(super) carving_mask: Option<Vec<u64>>,
    pub(super) postprocessing: Vec<Vec<u16>>,
    pub(super) structure_starts: Vec<PersistentStructureStart>,
    pub(super) structure_references: Vec<PersistentStructureReference>,
    pub(super) pois: Vec<PersistentPoi>,
}

#[derive(SchemaRead)]
#[cfg_attr(test, derive(SchemaWrite))]
pub(super) struct ChunkV23<'a> {
    pub(super) last_modified: u32,
    pub(super) block_states: Vec<PersistentBlockState<'a>>,
    pub(super) biomes: Vec<Identifier>,
    pub(super) sections: Vec<PersistentSection>,
    pub(super) block_entities: Vec<PersistentBlockEntity>,
    pub(super) entities: Vec<PersistentEntity>,
    pub(super) block_ticks: Vec<PersistentTick>,
    pub(super) fluid_ticks: Vec<PersistentTick>,
    pub(super) heightmaps: Vec<PersistentHeightmap>,
    pub(super) light: PersistentLightData,
    pub(super) postprocessing: Vec<Vec<u16>>,
    pub(super) structure_starts: Vec<PersistentStructureStart>,
    pub(super) structure_references: Vec<PersistentStructureReference>,
    pub(super) pois: Vec<PersistentPoi>,
}

impl<'a> From<ChunkV22<'a>> for ChunkV23<'a> {
    fn from(chunk: ChunkV22<'a>) -> Self {
        Self {
            last_modified: chunk.last_modified,
            block_states: chunk.block_states,
            biomes: chunk.biomes,
            sections: chunk.sections,
            block_entities: chunk.block_entities,
            entities: chunk.entities,
            block_ticks: chunk.block_ticks,
            fluid_ticks: chunk.fluid_ticks,
            heightmaps: chunk.heightmaps,
            light: chunk.light,
            postprocessing: chunk.postprocessing,
            structure_starts: chunk.structure_starts,
            structure_references: chunk.structure_references,
            pois: chunk.pois,
        }
    }
}

impl<'a> From<ChunkV23<'a>> for PersistentChunk<'a> {
    fn from(chunk: ChunkV23<'a>) -> Self {
        Self {
            last_modified: chunk.last_modified,
            inhabited_time: 0,
            block_states: chunk.block_states,
            biomes: chunk.biomes,
            sections: chunk.sections,
            block_entities: chunk.block_entities,
            entities: chunk.entities,
            block_ticks: chunk.block_ticks,
            fluid_ticks: chunk.fluid_ticks,
            heightmaps: chunk.heightmaps,
            light: chunk.light,
            postprocessing: chunk.postprocessing,
            structure_starts: chunk.structure_starts,
            structure_references: chunk.structure_references,
            pois: chunk.pois,
        }
    }
}

impl PersistentChunk<'_> {
    fn without_terrain(self) -> Self {
        let sections = self
            .sections
            .into_iter()
            .map(|section| match section {
                PersistentSection::Homogeneous { biomes, .. }
                | PersistentSection::Heterogeneous { biomes, .. } => {
                    PersistentSection::Homogeneous {
                        block_state: 0,
                        biomes,
                    }
                }
            })
            .collect();
        Self {
            last_modified: self.last_modified,
            inhabited_time: self.inhabited_time,
            block_states: vec![PersistentBlockState {
                name: vanilla_blocks::AIR.key.clone(),
                properties: Vec::new(),
            }],
            biomes: self.biomes,
            sections,
            block_entities: Vec::new(),
            entities: Vec::new(),
            block_ticks: Vec::new(),
            fluid_ticks: Vec::new(),
            heightmaps: Vec::new(),
            light: PersistentLightData::default(),
            postprocessing: Vec::new(),
            structure_starts: self.structure_starts,
            structure_references: self.structure_references,
            pois: Vec::new(),
        }
    }
}
