use std::sync::Arc;

use crate::chunk::{
    chunk_generation_task::StaticCache2D, chunk_holder::ChunkHolder, chunk_pyramid::ChunkStep,
};
use crate::world::natural_spawner::spawn_for_chunk_generation;
use crate::worldgen::generator::ChunkGenerator as _;
use crate::worldgen::generator::context::{ChunkGeneratorType, WorldGenContext};
use crate::worldgen::region::WorldGenRegion;

pub(crate) fn generate(
    context: Arc<WorldGenContext>,
    step: &ChunkStep,
    cache: &Arc<StaticCache2D<Arc<ChunkHolder>>>,
    holder: Arc<ChunkHolder>,
) {
    // Flat and empty worlds generate without mobs, and the End's noise settings disable them.
    if !matches!(
        *context.generator,
        ChunkGeneratorType::Overworld(_) | ChunkGeneratorType::Nether(_)
    ) {
        return;
    }

    let world = context.world();
    let center = holder.get_pos();
    let region_random = context
        .generator
        .create_worldgen_region_random(world.seed(), center);
    let region = WorldGenRegion::new(context.as_ref(), step, cache, center, region_random);
    spawn_for_chunk_generation(&region, &world);
}
