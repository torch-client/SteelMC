use crate :: items :: ItemRegistry ;
use crate :: TaggedRegistryExt ;
use steel_utils :: Identifier ;
static ACACIA_LOGS_TAG_LIST : & [& str ] = & ["acacia_log" ,
"acacia_wood" ,
"stripped_acacia_log" ,
"stripped_acacia_wood" ] ;
static ANVIL_TAG_LIST : & [& str ] = & ["anvil" ,
"chipped_anvil" ,
"damaged_anvil" ] ;
static ARMADILLO_FOOD_TAG_LIST : & [& str ] = & ["spider_eye" ] ;
static ARROWS_TAG_LIST : & [& str ] = & ["arrow" ,
"tipped_arrow" ,
"spectral_arrow" ] ;
static AXES_TAG_LIST : & [& str ] = & ["diamond_axe" ,
"stone_axe" ,
"golden_axe" ,
"netherite_axe" ,
"wooden_axe" ,
"iron_axe" ,
"copper_axe" ] ;
static AXOLOTL_FOOD_TAG_LIST : & [& str ] = & ["tropical_fish_bucket" ] ;
static BAMBOO_BLOCKS_TAG_LIST : & [& str ] = & ["bamboo_block" ,
"stripped_bamboo_block" ] ;
static BANNERS_TAG_LIST : & [& str ] = & ["white_banner" ,
"orange_banner" ,
"magenta_banner" ,
"light_blue_banner" ,
"yellow_banner" ,
"lime_banner" ,
"pink_banner" ,
"gray_banner" ,
"light_gray_banner" ,
"cyan_banner" ,
"purple_banner" ,
"blue_banner" ,
"brown_banner" ,
"green_banner" ,
"red_banner" ,
"black_banner" ] ;
static BARS_TAG_LIST : & [& str ] = & ["iron_bars" ,
"copper_bars" ,
"exposed_copper_bars" ,
"weathered_copper_bars" ,
"oxidized_copper_bars" ,
"waxed_copper_bars" ,
"waxed_exposed_copper_bars" ,
"waxed_weathered_copper_bars" ,
"waxed_oxidized_copper_bars" ] ;
static BEACON_PAYMENT_ITEMS_TAG_LIST : & [& str ] = & ["netherite_ingot" ,
"emerald" ,
"diamond" ,
"gold_ingot" ,
"iron_ingot" ] ;
static BEDS_TAG_LIST : & [& str ] = & ["white_bed" ,
"orange_bed" ,
"magenta_bed" ,
"light_blue_bed" ,
"yellow_bed" ,
"lime_bed" ,
"pink_bed" ,
"gray_bed" ,
"light_gray_bed" ,
"cyan_bed" ,
"purple_bed" ,
"blue_bed" ,
"brown_bed" ,
"green_bed" ,
"red_bed" ,
"black_bed" ] ;
static BEE_FOOD_TAG_LIST : & [& str ] = & ["dandelion" ,
"open_eyeblossom" ,
"poppy" ,
"blue_orchid" ,
"allium" ,
"azure_bluet" ,
"red_tulip" ,
"orange_tulip" ,
"white_tulip" ,
"pink_tulip" ,
"oxeye_daisy" ,
"cornflower" ,
"lily_of_the_valley" ,
"wither_rose" ,
"torchflower" ,
"sunflower" ,
"lilac" ,
"peony" ,
"rose_bush" ,
"pitcher_plant" ,
"flowering_azalea_leaves" ,
"flowering_azalea" ,
"mangrove_propagule" ,
"cherry_leaves" ,
"pink_petals" ,
"wildflowers" ,
"chorus_flower" ,
"spore_blossom" ,
"cactus_flower" ] ;
static BIRCH_LOGS_TAG_LIST : & [& str ] = & ["birch_log" ,
"birch_wood" ,
"stripped_birch_log" ,
"stripped_birch_wood" ] ;
static BOATS_TAG_LIST : & [& str ] = & ["oak_boat" ,
"spruce_boat" ,
"birch_boat" ,
"jungle_boat" ,
"acacia_boat" ,
"dark_oak_boat" ,
"pale_oak_boat" ,
"mangrove_boat" ,
"bamboo_raft" ,
"cherry_boat" ,
"poplar_boat" ,
"oak_chest_boat" ,
"spruce_chest_boat" ,
"birch_chest_boat" ,
"jungle_chest_boat" ,
"acacia_chest_boat" ,
"dark_oak_chest_boat" ,
"pale_oak_chest_boat" ,
"mangrove_chest_boat" ,
"bamboo_chest_raft" ,
"cherry_chest_boat" ,
"poplar_chest_boat" ] ;
static BOOK_CLONING_TARGET_TAG_LIST : & [& str ] = & ["writable_book" ] ;
static BOOKSHELF_BOOKS_TAG_LIST : & [& str ] = & ["book" ,
"written_book" ,
"enchanted_book" ,
"writable_book" ,
"knowledge_book" ] ;
static BREAKS_DECORATED_POTS_TAG_LIST : & [& str ] = & ["diamond_sword" ,
"stone_sword" ,
"golden_sword" ,
"netherite_sword" ,
"wooden_sword" ,
"iron_sword" ,
"copper_sword" ,
"diamond_axe" ,
"stone_axe" ,
"golden_axe" ,
"netherite_axe" ,
"wooden_axe" ,
"iron_axe" ,
"copper_axe" ,
"diamond_pickaxe" ,
"stone_pickaxe" ,
"golden_pickaxe" ,
"netherite_pickaxe" ,
"wooden_pickaxe" ,
"iron_pickaxe" ,
"copper_pickaxe" ,
"diamond_shovel" ,
"stone_shovel" ,
"golden_shovel" ,
"netherite_shovel" ,
"wooden_shovel" ,
"iron_shovel" ,
"copper_shovel" ,
"diamond_hoe" ,
"stone_hoe" ,
"golden_hoe" ,
"netherite_hoe" ,
"wooden_hoe" ,
"iron_hoe" ,
"copper_hoe" ,
"trident" ,
"mace" ] ;
static BREWING_POTION_INPUTS_TAG_LIST : & [& str ] = & ["potion" ,
"splash_potion" ,
"lingering_potion" ,
"glass_bottle" ] ;
static BUNDLES_TAG_LIST : & [& str ] = & ["bundle" ,
"white_bundle" ,
"orange_bundle" ,
"magenta_bundle" ,
"light_blue_bundle" ,
"yellow_bundle" ,
"lime_bundle" ,
"pink_bundle" ,
"gray_bundle" ,
"light_gray_bundle" ,
"cyan_bundle" ,
"purple_bundle" ,
"blue_bundle" ,
"brown_bundle" ,
"green_bundle" ,
"red_bundle" ,
"black_bundle" ] ;
static BUTTONS_TAG_LIST : & [& str ] = & ["oak_button" ,
"spruce_button" ,
"birch_button" ,
"jungle_button" ,
"acacia_button" ,
"dark_oak_button" ,
"pale_oak_button" ,
"crimson_button" ,
"warped_button" ,
"mangrove_button" ,
"bamboo_button" ,
"cherry_button" ,
"poplar_button" ,
"stone_button" ,
"polished_blackstone_button" ] ;
static C_ANIMAL_FOODS_TAG_LIST : & [& str ] = & ["spider_eye" ,
"tropical_fish_bucket" ,
"dandelion" ,
"open_eyeblossom" ,
"poppy" ,
"blue_orchid" ,
"allium" ,
"azure_bluet" ,
"red_tulip" ,
"orange_tulip" ,
"white_tulip" ,
"pink_tulip" ,
"oxeye_daisy" ,
"cornflower" ,
"lily_of_the_valley" ,
"wither_rose" ,
"torchflower" ,
"sunflower" ,
"lilac" ,
"peony" ,
"rose_bush" ,
"pitcher_plant" ,
"flowering_azalea_leaves" ,
"flowering_azalea" ,
"mangrove_propagule" ,
"cherry_leaves" ,
"pink_petals" ,
"wildflowers" ,
"chorus_flower" ,
"spore_blossom" ,
"cactus_flower" ,
"cactus" ,
"cod" ,
"salmon" ,
"wheat_seeds" ,
"melon_seeds" ,
"pumpkin_seeds" ,
"beetroot_seeds" ,
"torchflower_seeds" ,
"pitcher_pod" ,
"wheat" ,
"sweet_berries" ,
"glow_berries" ,
"slime_ball" ,
"crimson_fungus" ,
"sugar" ,
"hay_block" ,
"apple" ,
"carrot" ,
"golden_carrot" ,
"golden_apple" ,
"enchanted_golden_apple" ,
"bamboo" ,
"potato" ,
"beetroot" ,
"porkchop" ,
"cooked_porkchop" ,
"warped_fungus" ,
"seagrass" ,
"beef" ,
"chicken" ,
"cooked_beef" ,
"cooked_chicken" ,
"cooked_mutton" ,
"cooked_rabbit" ,
"mutton" ,
"rabbit" ,
"rotten_flesh" ,
"cooked_cod" ,
"cooked_salmon" ,
"tropical_fish" ,
"pufferfish" ,
"rabbit_stew" ] ;
static C_ARMORS_TAG_LIST : & [& str ] = & ["leather_helmet" ,
"copper_helmet" ,
"chainmail_helmet" ,
"golden_helmet" ,
"iron_helmet" ,
"diamond_helmet" ,
"netherite_helmet" ,
"turtle_helmet" ,
"leather_chestplate" ,
"copper_chestplate" ,
"chainmail_chestplate" ,
"golden_chestplate" ,
"iron_chestplate" ,
"diamond_chestplate" ,
"netherite_chestplate" ,
"leather_leggings" ,
"copper_leggings" ,
"chainmail_leggings" ,
"golden_leggings" ,
"iron_leggings" ,
"diamond_leggings" ,
"netherite_leggings" ,
"leather_boots" ,
"copper_boots" ,
"chainmail_boots" ,
"golden_boots" ,
"iron_boots" ,
"diamond_boots" ,
"netherite_boots" ,
"leather_horse_armor" ,
"copper_horse_armor" ,
"iron_horse_armor" ,
"golden_horse_armor" ,
"diamond_horse_armor" ,
"netherite_horse_armor" ,
"copper_nautilus_armor" ,
"iron_nautilus_armor" ,
"golden_nautilus_armor" ,
"diamond_nautilus_armor" ,
"netherite_nautilus_armor" ,
"wolf_armor" ] ;
static C_ARMORS_HORSE_TAG_LIST : & [& str ] = & ["leather_horse_armor" ,
"copper_horse_armor" ,
"iron_horse_armor" ,
"golden_horse_armor" ,
"diamond_horse_armor" ,
"netherite_horse_armor" ] ;
static C_ARMORS_HUMANOID_TAG_LIST : & [& str ] = & ["leather_helmet" ,
"copper_helmet" ,
"chainmail_helmet" ,
"golden_helmet" ,
"iron_helmet" ,
"diamond_helmet" ,
"netherite_helmet" ,
"turtle_helmet" ,
"leather_chestplate" ,
"copper_chestplate" ,
"chainmail_chestplate" ,
"golden_chestplate" ,
"iron_chestplate" ,
"diamond_chestplate" ,
"netherite_chestplate" ,
"leather_leggings" ,
"copper_leggings" ,
"chainmail_leggings" ,
"golden_leggings" ,
"iron_leggings" ,
"diamond_leggings" ,
"netherite_leggings" ,
"leather_boots" ,
"copper_boots" ,
"chainmail_boots" ,
"golden_boots" ,
"iron_boots" ,
"diamond_boots" ,
"netherite_boots" ] ;
static C_ARMORS_NAUTILUS_TAG_LIST : & [& str ] = & ["copper_nautilus_armor" ,
"iron_nautilus_armor" ,
"golden_nautilus_armor" ,
"diamond_nautilus_armor" ,
"netherite_nautilus_armor" ] ;
static C_ARMORS_WOLF_TAG_LIST : & [& str ] = & ["wolf_armor" ] ;
static C_BARRELS_TAG_LIST : & [& str ] = & ["barrel" ] ;
static C_BARRELS_WOODEN_TAG_LIST : & [& str ] = & ["barrel" ] ;
static C_BARS_TAG_LIST : & [& str ] = & ["iron_bars" ,
"copper_bars" ,
"exposed_copper_bars" ,
"weathered_copper_bars" ,
"oxidized_copper_bars" ,
"waxed_copper_bars" ,
"waxed_exposed_copper_bars" ,
"waxed_weathered_copper_bars" ,
"waxed_oxidized_copper_bars" ] ;
static C_BARS_COPPER_TAG_LIST : & [& str ] = & ["copper_bars" ,
"exposed_copper_bars" ,
"weathered_copper_bars" ,
"oxidized_copper_bars" ,
"waxed_copper_bars" ,
"waxed_exposed_copper_bars" ,
"waxed_weathered_copper_bars" ,
"waxed_oxidized_copper_bars" ] ;
static C_BARS_IRON_TAG_LIST : & [& str ] = & ["iron_bars" ] ;
static C_BONES_TAG_LIST : & [& str ] = & ["bone" ] ;
static C_BOOKSHELVES_TAG_LIST : & [& str ] = & ["bookshelf" ] ;
static C_BRICKS_TAG_LIST : & [& str ] = & ["brick" ,
"nether_brick" ,
"resin_brick" ] ;
static C_BRICKS_NETHER_TAG_LIST : & [& str ] = & ["nether_brick" ] ;
static C_BRICKS_NORMAL_TAG_LIST : & [& str ] = & ["brick" ] ;
static C_BRICKS_RESIN_TAG_LIST : & [& str ] = & ["resin_brick" ] ;
static C_BUCKETS_TAG_LIST : & [& str ] = & ["bucket" ,
"water_bucket" ,
"lava_bucket" ,
"milk_bucket" ,
"powder_snow_bucket" ,
"axolotl_bucket" ,
"cod_bucket" ,
"pufferfish_bucket" ,
"tadpole_bucket" ,
"tropical_fish_bucket" ,
"salmon_bucket" ,
"sulfur_cube_bucket" ] ;
static C_BUCKETS_EMPTY_TAG_LIST : & [& str ] = & ["bucket" ] ;
static C_BUCKETS_ENTITY_DRY_TAG_LIST : & [& str ] = & ["sulfur_cube_bucket" ] ;
static C_BUCKETS_ENTITY_WATER_TAG_LIST : & [& str ] = & ["axolotl_bucket" ,
"cod_bucket" ,
"pufferfish_bucket" ,
"tadpole_bucket" ,
"tropical_fish_bucket" ,
"salmon_bucket" ] ;
static C_BUCKETS_LAVA_TAG_LIST : & [& str ] = & ["lava_bucket" ] ;
static C_BUCKETS_MILK_TAG_LIST : & [& str ] = & ["milk_bucket" ] ;
static C_BUCKETS_POWDER_SNOW_TAG_LIST : & [& str ] = & ["powder_snow_bucket" ] ;
static C_BUCKETS_WATER_TAG_LIST : & [& str ] = & ["water_bucket" ] ;
static C_BUDDING_BLOCKS_TAG_LIST : & [& str ] = & ["budding_amethyst" ] ;
static C_BUDS_TAG_LIST : & [& str ] = & ["small_amethyst_bud" ,
"medium_amethyst_bud" ,
"large_amethyst_bud" ] ;
static C_CHAINS_TAG_LIST : & [& str ] = & ["iron_chain" ,
"copper_chain" ,
"exposed_copper_chain" ,
"weathered_copper_chain" ,
"oxidized_copper_chain" ,
"waxed_copper_chain" ,
"waxed_exposed_copper_chain" ,
"waxed_weathered_copper_chain" ,
"waxed_oxidized_copper_chain" ] ;
static C_CHESTS_TAG_LIST : & [& str ] = & ["chest" ,
"trapped_chest" ,
"ender_chest" ,
"copper_chest" ,
"exposed_copper_chest" ,
"weathered_copper_chest" ,
"oxidized_copper_chest" ,
"waxed_copper_chest" ,
"waxed_exposed_copper_chest" ,
"waxed_weathered_copper_chest" ,
"waxed_oxidized_copper_chest" ] ;
static C_CHESTS_ENDER_TAG_LIST : & [& str ] = & ["ender_chest" ] ;
static C_CHESTS_TRAPPED_TAG_LIST : & [& str ] = & ["trapped_chest" ] ;
static C_CHESTS_WOODEN_TAG_LIST : & [& str ] = & ["chest" ,
"trapped_chest" ] ;
static C_CLUMPS_TAG_LIST : & [& str ] = & ["resin_clump" ] ;
static C_CLUMPS_RESIN_TAG_LIST : & [& str ] = & ["resin_clump" ] ;
static C_CLUSTERS_TAG_LIST : & [& str ] = & ["amethyst_cluster" ] ;
static C_COBBLESTONES_TAG_LIST : & [& str ] = & ["cobblestone" ,
"mossy_cobblestone" ,
"infested_cobblestone" ,
"cobbled_deepslate" ] ;
static C_COBBLESTONES_DEEPSLATE_TAG_LIST : & [& str ] = & ["cobbled_deepslate" ] ;
static C_COBBLESTONES_INFESTED_TAG_LIST : & [& str ] = & ["infested_cobblestone" ] ;
static C_COBBLESTONES_MOSSY_TAG_LIST : & [& str ] = & ["mossy_cobblestone" ] ;
static C_COBBLESTONES_NORMAL_TAG_LIST : & [& str ] = & ["cobblestone" ] ;
static C_CONCRETE_POWDERS_TAG_LIST : & [& str ] = & ["white_concrete_powder" ,
"orange_concrete_powder" ,
"magenta_concrete_powder" ,
"light_blue_concrete_powder" ,
"yellow_concrete_powder" ,
"lime_concrete_powder" ,
"pink_concrete_powder" ,
"gray_concrete_powder" ,
"light_gray_concrete_powder" ,
"cyan_concrete_powder" ,
"purple_concrete_powder" ,
"blue_concrete_powder" ,
"brown_concrete_powder" ,
"green_concrete_powder" ,
"red_concrete_powder" ,
"black_concrete_powder" ] ;
static C_CONCRETES_TAG_LIST : & [& str ] = & ["white_concrete" ,
"orange_concrete" ,
"magenta_concrete" ,
"light_blue_concrete" ,
"yellow_concrete" ,
"lime_concrete" ,
"pink_concrete" ,
"gray_concrete" ,
"light_gray_concrete" ,
"cyan_concrete" ,
"purple_concrete" ,
"blue_concrete" ,
"brown_concrete" ,
"green_concrete" ,
"red_concrete" ,
"black_concrete" ] ;
static C_CROPS_TAG_LIST : & [& str ] = & ["beetroot" ,
"cactus" ,
"carrot" ,
"cocoa_beans" ,
"melon" ,
"nether_wart" ,
"potato" ,
"pumpkin" ,
"sugar_cane" ,
"wheat" ] ;
static C_CROPS_BEETROOT_TAG_LIST : & [& str ] = & ["beetroot" ] ;
static C_CROPS_CACTUS_TAG_LIST : & [& str ] = & ["cactus" ] ;
static C_CROPS_CARROT_TAG_LIST : & [& str ] = & ["carrot" ] ;
static C_CROPS_COCOA_BEAN_TAG_LIST : & [& str ] = & ["cocoa_beans" ] ;
static C_CROPS_MELON_TAG_LIST : & [& str ] = & ["melon" ] ;
static C_CROPS_NETHER_WART_TAG_LIST : & [& str ] = & ["nether_wart" ] ;
static C_CROPS_POTATO_TAG_LIST : & [& str ] = & ["potato" ] ;
static C_CROPS_PUMPKIN_TAG_LIST : & [& str ] = & ["pumpkin" ] ;
static C_CROPS_SUGAR_CANE_TAG_LIST : & [& str ] = & ["sugar_cane" ] ;
static C_CROPS_WHEAT_TAG_LIST : & [& str ] = & ["wheat" ] ;
static C_DRINK_CONTAINING_BOTTLE_TAG_LIST : & [& str ] = & ["potion" ,
"honey_bottle" ,
"ominous_bottle" ] ;
static C_DRINK_CONTAINING_BUCKET_TAG_LIST : & [& str ] = & ["milk_bucket" ] ;
static C_DRINKS_TAG_LIST : & [& str ] = & ["potion" ,
"milk_bucket" ,
"honey_bottle" ,
"ominous_bottle" ] ;
static C_DRINKS_HONEY_TAG_LIST : & [& str ] = & ["honey_bottle" ] ;
static C_DRINKS_MAGIC_TAG_LIST : & [& str ] = & ["potion" ,
"ominous_bottle" ] ;
static C_DRINKS_MILK_TAG_LIST : & [& str ] = & ["milk_bucket" ] ;
static C_DRINKS_OMINOUS_TAG_LIST : & [& str ] = & ["ominous_bottle" ] ;
static C_DRINKS_WATERY_TAG_LIST : & [& str ] = & ["potion" ] ;
static C_DUSTS_TAG_LIST : & [& str ] = & ["glowstone_dust" ,
"redstone" ] ;
static C_DUSTS_GLOWSTONE_TAG_LIST : & [& str ] = & ["glowstone_dust" ] ;
static C_DUSTS_REDSTONE_TAG_LIST : & [& str ] = & ["redstone" ] ;
static C_DYEABLE_TAG_LIST : & [& str ] = & ["bundle" ,
"candle" ,
"glass" ,
"glass_pane" ,
"shulker_box" ,
"terracotta" ,
"white_bed" ,
"orange_bed" ,
"magenta_bed" ,
"light_blue_bed" ,
"yellow_bed" ,
"lime_bed" ,
"pink_bed" ,
"gray_bed" ,
"light_gray_bed" ,
"cyan_bed" ,
"purple_bed" ,
"blue_bed" ,
"brown_bed" ,
"green_bed" ,
"red_bed" ,
"black_bed" ,
"white_bundle" ,
"orange_bundle" ,
"magenta_bundle" ,
"light_blue_bundle" ,
"yellow_bundle" ,
"lime_bundle" ,
"pink_bundle" ,
"gray_bundle" ,
"light_gray_bundle" ,
"cyan_bundle" ,
"purple_bundle" ,
"blue_bundle" ,
"brown_bundle" ,
"green_bundle" ,
"red_bundle" ,
"black_bundle" ,
"white_cushion" ,
"orange_cushion" ,
"magenta_cushion" ,
"light_blue_cushion" ,
"yellow_cushion" ,
"lime_cushion" ,
"pink_cushion" ,
"gray_cushion" ,
"light_gray_cushion" ,
"cyan_cushion" ,
"purple_cushion" ,
"blue_cushion" ,
"brown_cushion" ,
"green_cushion" ,
"red_cushion" ,
"black_cushion" ,
"white_harness" ,
"orange_harness" ,
"magenta_harness" ,
"light_blue_harness" ,
"yellow_harness" ,
"lime_harness" ,
"pink_harness" ,
"gray_harness" ,
"light_gray_harness" ,
"cyan_harness" ,
"purple_harness" ,
"blue_harness" ,
"brown_harness" ,
"green_harness" ,
"red_harness" ,
"black_harness" ,
"white_wool" ,
"orange_wool" ,
"magenta_wool" ,
"light_blue_wool" ,
"yellow_wool" ,
"lime_wool" ,
"pink_wool" ,
"gray_wool" ,
"light_gray_wool" ,
"cyan_wool" ,
"purple_wool" ,
"blue_wool" ,
"brown_wool" ,
"green_wool" ,
"red_wool" ,
"black_wool" ,
"white_carpet" ,
"orange_carpet" ,
"magenta_carpet" ,
"light_blue_carpet" ,
"yellow_carpet" ,
"lime_carpet" ,
"pink_carpet" ,
"gray_carpet" ,
"light_gray_carpet" ,
"cyan_carpet" ,
"purple_carpet" ,
"blue_carpet" ,
"brown_carpet" ,
"green_carpet" ,
"red_carpet" ,
"black_carpet" ,
"white_wool_slab" ,
"orange_wool_slab" ,
"magenta_wool_slab" ,
"light_blue_wool_slab" ,
"yellow_wool_slab" ,
"lime_wool_slab" ,
"pink_wool_slab" ,
"gray_wool_slab" ,
"light_gray_wool_slab" ,
"cyan_wool_slab" ,
"purple_wool_slab" ,
"blue_wool_slab" ,
"brown_wool_slab" ,
"green_wool_slab" ,
"red_wool_slab" ,
"black_wool_slab" ,
"white_wool_stairs" ,
"orange_wool_stairs" ,
"magenta_wool_stairs" ,
"light_blue_wool_stairs" ,
"yellow_wool_stairs" ,
"lime_wool_stairs" ,
"pink_wool_stairs" ,
"gray_wool_stairs" ,
"light_gray_wool_stairs" ,
"cyan_wool_stairs" ,
"purple_wool_stairs" ,
"blue_wool_stairs" ,
"brown_wool_stairs" ,
"green_wool_stairs" ,
"red_wool_stairs" ,
"black_wool_stairs" ,
"white_shulker_box" ,
"orange_shulker_box" ,
"magenta_shulker_box" ,
"light_blue_shulker_box" ,
"yellow_shulker_box" ,
"lime_shulker_box" ,
"pink_shulker_box" ,
"gray_shulker_box" ,
"light_gray_shulker_box" ,
"cyan_shulker_box" ,
"purple_shulker_box" ,
"blue_shulker_box" ,
"brown_shulker_box" ,
"green_shulker_box" ,
"red_shulker_box" ,
"black_shulker_box" ,
"leather_helmet" ,
"leather_chestplate" ,
"leather_leggings" ,
"leather_boots" ,
"leather_horse_armor" ,
"wolf_armor" ,
"firework_star" ] ;
static C_DYEABLE_DYNAMIC_TAG_LIST : & [& str ] = & ["leather_helmet" ,
"leather_chestplate" ,
"leather_leggings" ,
"leather_boots" ,
"leather_horse_armor" ,
"wolf_armor" ,
"firework_star" ] ;
static C_DYEABLE_SIMPLE_TAG_LIST : & [& str ] = & ["bundle" ,
"candle" ,
"glass" ,
"glass_pane" ,
"shulker_box" ,
"terracotta" ,
"white_bed" ,
"orange_bed" ,
"magenta_bed" ,
"light_blue_bed" ,
"yellow_bed" ,
"lime_bed" ,
"pink_bed" ,
"gray_bed" ,
"light_gray_bed" ,
"cyan_bed" ,
"purple_bed" ,
"blue_bed" ,
"brown_bed" ,
"green_bed" ,
"red_bed" ,
"black_bed" ,
"white_bundle" ,
"orange_bundle" ,
"magenta_bundle" ,
"light_blue_bundle" ,
"yellow_bundle" ,
"lime_bundle" ,
"pink_bundle" ,
"gray_bundle" ,
"light_gray_bundle" ,
"cyan_bundle" ,
"purple_bundle" ,
"blue_bundle" ,
"brown_bundle" ,
"green_bundle" ,
"red_bundle" ,
"black_bundle" ,
"white_cushion" ,
"orange_cushion" ,
"magenta_cushion" ,
"light_blue_cushion" ,
"yellow_cushion" ,
"lime_cushion" ,
"pink_cushion" ,
"gray_cushion" ,
"light_gray_cushion" ,
"cyan_cushion" ,
"purple_cushion" ,
"blue_cushion" ,
"brown_cushion" ,
"green_cushion" ,
"red_cushion" ,
"black_cushion" ,
"white_harness" ,
"orange_harness" ,
"magenta_harness" ,
"light_blue_harness" ,
"yellow_harness" ,
"lime_harness" ,
"pink_harness" ,
"gray_harness" ,
"light_gray_harness" ,
"cyan_harness" ,
"purple_harness" ,
"blue_harness" ,
"brown_harness" ,
"green_harness" ,
"red_harness" ,
"black_harness" ,
"white_wool" ,
"orange_wool" ,
"magenta_wool" ,
"light_blue_wool" ,
"yellow_wool" ,
"lime_wool" ,
"pink_wool" ,
"gray_wool" ,
"light_gray_wool" ,
"cyan_wool" ,
"purple_wool" ,
"blue_wool" ,
"brown_wool" ,
"green_wool" ,
"red_wool" ,
"black_wool" ,
"white_carpet" ,
"orange_carpet" ,
"magenta_carpet" ,
"light_blue_carpet" ,
"yellow_carpet" ,
"lime_carpet" ,
"pink_carpet" ,
"gray_carpet" ,
"light_gray_carpet" ,
"cyan_carpet" ,
"purple_carpet" ,
"blue_carpet" ,
"brown_carpet" ,
"green_carpet" ,
"red_carpet" ,
"black_carpet" ,
"white_wool_slab" ,
"orange_wool_slab" ,
"magenta_wool_slab" ,
"light_blue_wool_slab" ,
"yellow_wool_slab" ,
"lime_wool_slab" ,
"pink_wool_slab" ,
"gray_wool_slab" ,
"light_gray_wool_slab" ,
"cyan_wool_slab" ,
"purple_wool_slab" ,
"blue_wool_slab" ,
"brown_wool_slab" ,
"green_wool_slab" ,
"red_wool_slab" ,
"black_wool_slab" ,
"white_wool_stairs" ,
"orange_wool_stairs" ,
"magenta_wool_stairs" ,
"light_blue_wool_stairs" ,
"yellow_wool_stairs" ,
"lime_wool_stairs" ,
"pink_wool_stairs" ,
"gray_wool_stairs" ,
"light_gray_wool_stairs" ,
"cyan_wool_stairs" ,
"purple_wool_stairs" ,
"blue_wool_stairs" ,
"brown_wool_stairs" ,
"green_wool_stairs" ,
"red_wool_stairs" ,
"black_wool_stairs" ,
"white_shulker_box" ,
"orange_shulker_box" ,
"magenta_shulker_box" ,
"light_blue_shulker_box" ,
"yellow_shulker_box" ,
"lime_shulker_box" ,
"pink_shulker_box" ,
"gray_shulker_box" ,
"light_gray_shulker_box" ,
"cyan_shulker_box" ,
"purple_shulker_box" ,
"blue_shulker_box" ,
"brown_shulker_box" ,
"green_shulker_box" ,
"red_shulker_box" ,
"black_shulker_box" ] ;
static C_DYEABLE_SIMPLE_REDYEABLE_TAG_LIST : & [& str ] = & ["white_bed" ,
"orange_bed" ,
"magenta_bed" ,
"light_blue_bed" ,
"yellow_bed" ,
"lime_bed" ,
"pink_bed" ,
"gray_bed" ,
"light_gray_bed" ,
"cyan_bed" ,
"purple_bed" ,
"blue_bed" ,
"brown_bed" ,
"green_bed" ,
"red_bed" ,
"black_bed" ,
"white_bundle" ,
"orange_bundle" ,
"magenta_bundle" ,
"light_blue_bundle" ,
"yellow_bundle" ,
"lime_bundle" ,
"pink_bundle" ,
"gray_bundle" ,
"light_gray_bundle" ,
"cyan_bundle" ,
"purple_bundle" ,
"blue_bundle" ,
"brown_bundle" ,
"green_bundle" ,
"red_bundle" ,
"black_bundle" ,
"white_cushion" ,
"orange_cushion" ,
"magenta_cushion" ,
"light_blue_cushion" ,
"yellow_cushion" ,
"lime_cushion" ,
"pink_cushion" ,
"gray_cushion" ,
"light_gray_cushion" ,
"cyan_cushion" ,
"purple_cushion" ,
"blue_cushion" ,
"brown_cushion" ,
"green_cushion" ,
"red_cushion" ,
"black_cushion" ,
"white_harness" ,
"orange_harness" ,
"magenta_harness" ,
"light_blue_harness" ,
"yellow_harness" ,
"lime_harness" ,
"pink_harness" ,
"gray_harness" ,
"light_gray_harness" ,
"cyan_harness" ,
"purple_harness" ,
"blue_harness" ,
"brown_harness" ,
"green_harness" ,
"red_harness" ,
"black_harness" ,
"white_wool" ,
"orange_wool" ,
"magenta_wool" ,
"light_blue_wool" ,
"yellow_wool" ,
"lime_wool" ,
"pink_wool" ,
"gray_wool" ,
"light_gray_wool" ,
"cyan_wool" ,
"purple_wool" ,
"blue_wool" ,
"brown_wool" ,
"green_wool" ,
"red_wool" ,
"black_wool" ,
"white_carpet" ,
"orange_carpet" ,
"magenta_carpet" ,
"light_blue_carpet" ,
"yellow_carpet" ,
"lime_carpet" ,
"pink_carpet" ,
"gray_carpet" ,
"light_gray_carpet" ,
"cyan_carpet" ,
"purple_carpet" ,
"blue_carpet" ,
"brown_carpet" ,
"green_carpet" ,
"red_carpet" ,
"black_carpet" ,
"white_wool_slab" ,
"orange_wool_slab" ,
"magenta_wool_slab" ,
"light_blue_wool_slab" ,
"yellow_wool_slab" ,
"lime_wool_slab" ,
"pink_wool_slab" ,
"gray_wool_slab" ,
"light_gray_wool_slab" ,
"cyan_wool_slab" ,
"purple_wool_slab" ,
"blue_wool_slab" ,
"brown_wool_slab" ,
"green_wool_slab" ,
"red_wool_slab" ,
"black_wool_slab" ,
"white_wool_stairs" ,
"orange_wool_stairs" ,
"magenta_wool_stairs" ,
"light_blue_wool_stairs" ,
"yellow_wool_stairs" ,
"lime_wool_stairs" ,
"pink_wool_stairs" ,
"gray_wool_stairs" ,
"light_gray_wool_stairs" ,
"cyan_wool_stairs" ,
"purple_wool_stairs" ,
"blue_wool_stairs" ,
"brown_wool_stairs" ,
"green_wool_stairs" ,
"red_wool_stairs" ,
"black_wool_stairs" ,
"white_shulker_box" ,
"orange_shulker_box" ,
"magenta_shulker_box" ,
"light_blue_shulker_box" ,
"yellow_shulker_box" ,
"lime_shulker_box" ,
"pink_shulker_box" ,
"gray_shulker_box" ,
"light_gray_shulker_box" ,
"cyan_shulker_box" ,
"purple_shulker_box" ,
"blue_shulker_box" ,
"brown_shulker_box" ,
"green_shulker_box" ,
"red_shulker_box" ,
"black_shulker_box" ] ;
static C_DYEABLE_SIMPLE_UNDYED_TAG_LIST : & [& str ] = & ["bundle" ,
"candle" ,
"glass" ,
"glass_pane" ,
"shulker_box" ,
"terracotta" ] ;
static C_DYED_TAG_LIST : & [& str ] = & ["white_banner" ,
"white_bed" ,
"white_candle" ,
"white_carpet" ,
"white_concrete" ,
"white_concrete_powder" ,
"white_glazed_terracotta" ,
"white_shulker_box" ,
"white_stained_glass" ,
"white_stained_glass_pane" ,
"white_terracotta" ,
"white_wool" ,
"white_wool_slab" ,
"white_wool_stairs" ,
"white_bundle" ,
"white_cushion" ,
"white_harness" ,
"orange_banner" ,
"orange_bed" ,
"orange_candle" ,
"orange_carpet" ,
"orange_concrete" ,
"orange_concrete_powder" ,
"orange_glazed_terracotta" ,
"orange_shulker_box" ,
"orange_stained_glass" ,
"orange_stained_glass_pane" ,
"orange_terracotta" ,
"orange_wool" ,
"orange_wool_slab" ,
"orange_wool_stairs" ,
"orange_bundle" ,
"orange_cushion" ,
"orange_harness" ,
"magenta_banner" ,
"magenta_bed" ,
"magenta_candle" ,
"magenta_carpet" ,
"magenta_concrete" ,
"magenta_concrete_powder" ,
"magenta_glazed_terracotta" ,
"magenta_shulker_box" ,
"magenta_stained_glass" ,
"magenta_stained_glass_pane" ,
"magenta_terracotta" ,
"magenta_wool" ,
"magenta_wool_slab" ,
"magenta_wool_stairs" ,
"magenta_bundle" ,
"magenta_cushion" ,
"magenta_harness" ,
"light_blue_banner" ,
"light_blue_bed" ,
"light_blue_candle" ,
"light_blue_carpet" ,
"light_blue_concrete" ,
"light_blue_concrete_powder" ,
"light_blue_glazed_terracotta" ,
"light_blue_shulker_box" ,
"light_blue_stained_glass" ,
"light_blue_stained_glass_pane" ,
"light_blue_terracotta" ,
"light_blue_wool" ,
"light_blue_wool_slab" ,
"light_blue_wool_stairs" ,
"light_blue_bundle" ,
"light_blue_cushion" ,
"light_blue_harness" ,
"yellow_banner" ,
"yellow_bed" ,
"yellow_candle" ,
"yellow_carpet" ,
"yellow_concrete" ,
"yellow_concrete_powder" ,
"yellow_glazed_terracotta" ,
"yellow_shulker_box" ,
"yellow_stained_glass" ,
"yellow_stained_glass_pane" ,
"yellow_terracotta" ,
"yellow_wool" ,
"yellow_wool_slab" ,
"yellow_wool_stairs" ,
"yellow_bundle" ,
"yellow_cushion" ,
"yellow_harness" ,
"lime_banner" ,
"lime_bed" ,
"lime_candle" ,
"lime_carpet" ,
"lime_concrete" ,
"lime_concrete_powder" ,
"lime_glazed_terracotta" ,
"lime_shulker_box" ,
"lime_stained_glass" ,
"lime_stained_glass_pane" ,
"lime_terracotta" ,
"lime_wool" ,
"lime_wool_slab" ,
"lime_wool_stairs" ,
"lime_bundle" ,
"lime_cushion" ,
"lime_harness" ,
"pink_banner" ,
"pink_bed" ,
"pink_candle" ,
"pink_carpet" ,
"pink_concrete" ,
"pink_concrete_powder" ,
"pink_glazed_terracotta" ,
"pink_shulker_box" ,
"pink_stained_glass" ,
"pink_stained_glass_pane" ,
"pink_terracotta" ,
"pink_wool" ,
"pink_wool_slab" ,
"pink_wool_stairs" ,
"pink_bundle" ,
"pink_cushion" ,
"pink_harness" ,
"gray_banner" ,
"gray_bed" ,
"gray_candle" ,
"gray_carpet" ,
"gray_concrete" ,
"gray_concrete_powder" ,
"gray_glazed_terracotta" ,
"gray_shulker_box" ,
"gray_stained_glass" ,
"gray_stained_glass_pane" ,
"gray_terracotta" ,
"gray_wool" ,
"gray_wool_slab" ,
"gray_wool_stairs" ,
"gray_bundle" ,
"gray_cushion" ,
"gray_harness" ,
"light_gray_banner" ,
"light_gray_bed" ,
"light_gray_candle" ,
"light_gray_carpet" ,
"light_gray_concrete" ,
"light_gray_concrete_powder" ,
"light_gray_glazed_terracotta" ,
"light_gray_shulker_box" ,
"light_gray_stained_glass" ,
"light_gray_stained_glass_pane" ,
"light_gray_terracotta" ,
"light_gray_wool" ,
"light_gray_wool_slab" ,
"light_gray_wool_stairs" ,
"light_gray_bundle" ,
"light_gray_cushion" ,
"light_gray_harness" ,
"cyan_banner" ,
"cyan_bed" ,
"cyan_candle" ,
"cyan_carpet" ,
"cyan_concrete" ,
"cyan_concrete_powder" ,
"cyan_glazed_terracotta" ,
"cyan_shulker_box" ,
"cyan_stained_glass" ,
"cyan_stained_glass_pane" ,
"cyan_terracotta" ,
"cyan_wool" ,
"cyan_wool_slab" ,
"cyan_wool_stairs" ,
"cyan_bundle" ,
"cyan_cushion" ,
"cyan_harness" ,
"purple_banner" ,
"purple_bed" ,
"purple_candle" ,
"purple_carpet" ,
"purple_concrete" ,
"purple_concrete_powder" ,
"purple_glazed_terracotta" ,
"purple_shulker_box" ,
"purple_stained_glass" ,
"purple_stained_glass_pane" ,
"purple_terracotta" ,
"purple_wool" ,
"purple_wool_slab" ,
"purple_wool_stairs" ,
"purple_bundle" ,
"purple_cushion" ,
"purple_harness" ,
"blue_banner" ,
"blue_bed" ,
"blue_candle" ,
"blue_carpet" ,
"blue_concrete" ,
"blue_concrete_powder" ,
"blue_glazed_terracotta" ,
"blue_shulker_box" ,
"blue_stained_glass" ,
"blue_stained_glass_pane" ,
"blue_terracotta" ,
"blue_wool" ,
"blue_wool_slab" ,
"blue_wool_stairs" ,
"blue_bundle" ,
"blue_cushion" ,
"blue_harness" ,
"brown_banner" ,
"brown_bed" ,
"brown_candle" ,
"brown_carpet" ,
"brown_concrete" ,
"brown_concrete_powder" ,
"brown_glazed_terracotta" ,
"brown_shulker_box" ,
"brown_stained_glass" ,
"brown_stained_glass_pane" ,
"brown_terracotta" ,
"brown_wool" ,
"brown_wool_slab" ,
"brown_wool_stairs" ,
"brown_bundle" ,
"brown_cushion" ,
"brown_harness" ,
"green_banner" ,
"green_bed" ,
"green_candle" ,
"green_carpet" ,
"green_concrete" ,
"green_concrete_powder" ,
"green_glazed_terracotta" ,
"green_shulker_box" ,
"green_stained_glass" ,
"green_stained_glass_pane" ,
"green_terracotta" ,
"green_wool" ,
"green_wool_slab" ,
"green_wool_stairs" ,
"green_bundle" ,
"green_cushion" ,
"green_harness" ,
"red_banner" ,
"red_bed" ,
"red_candle" ,
"red_carpet" ,
"red_concrete" ,
"red_concrete_powder" ,
"red_glazed_terracotta" ,
"red_shulker_box" ,
"red_stained_glass" ,
"red_stained_glass_pane" ,
"red_terracotta" ,
"red_wool" ,
"red_wool_slab" ,
"red_wool_stairs" ,
"red_bundle" ,
"red_cushion" ,
"red_harness" ,
"black_banner" ,
"black_bed" ,
"black_candle" ,
"black_carpet" ,
"black_concrete" ,
"black_concrete_powder" ,
"black_glazed_terracotta" ,
"black_shulker_box" ,
"black_stained_glass" ,
"black_stained_glass_pane" ,
"black_terracotta" ,
"black_wool" ,
"black_wool_slab" ,
"black_wool_stairs" ,
"black_bundle" ,
"black_cushion" ,
"black_harness" ] ;
static C_DYED_BLACK_TAG_LIST : & [& str ] = & ["black_banner" ,
"black_bed" ,
"black_candle" ,
"black_carpet" ,
"black_concrete" ,
"black_concrete_powder" ,
"black_glazed_terracotta" ,
"black_shulker_box" ,
"black_stained_glass" ,
"black_stained_glass_pane" ,
"black_terracotta" ,
"black_wool" ,
"black_wool_slab" ,
"black_wool_stairs" ,
"black_bundle" ,
"black_cushion" ,
"black_harness" ] ;
static C_DYED_BLUE_TAG_LIST : & [& str ] = & ["blue_banner" ,
"blue_bed" ,
"blue_candle" ,
"blue_carpet" ,
"blue_concrete" ,
"blue_concrete_powder" ,
"blue_glazed_terracotta" ,
"blue_shulker_box" ,
"blue_stained_glass" ,
"blue_stained_glass_pane" ,
"blue_terracotta" ,
"blue_wool" ,
"blue_wool_slab" ,
"blue_wool_stairs" ,
"blue_bundle" ,
"blue_cushion" ,
"blue_harness" ] ;
static C_DYED_BROWN_TAG_LIST : & [& str ] = & ["brown_banner" ,
"brown_bed" ,
"brown_candle" ,
"brown_carpet" ,
"brown_concrete" ,
"brown_concrete_powder" ,
"brown_glazed_terracotta" ,
"brown_shulker_box" ,
"brown_stained_glass" ,
"brown_stained_glass_pane" ,
"brown_terracotta" ,
"brown_wool" ,
"brown_wool_slab" ,
"brown_wool_stairs" ,
"brown_bundle" ,
"brown_cushion" ,
"brown_harness" ] ;
static C_DYED_CYAN_TAG_LIST : & [& str ] = & ["cyan_banner" ,
"cyan_bed" ,
"cyan_candle" ,
"cyan_carpet" ,
"cyan_concrete" ,
"cyan_concrete_powder" ,
"cyan_glazed_terracotta" ,
"cyan_shulker_box" ,
"cyan_stained_glass" ,
"cyan_stained_glass_pane" ,
"cyan_terracotta" ,
"cyan_wool" ,
"cyan_wool_slab" ,
"cyan_wool_stairs" ,
"cyan_bundle" ,
"cyan_cushion" ,
"cyan_harness" ] ;
static C_DYED_GRAY_TAG_LIST : & [& str ] = & ["gray_banner" ,
"gray_bed" ,
"gray_candle" ,
"gray_carpet" ,
"gray_concrete" ,
"gray_concrete_powder" ,
"gray_glazed_terracotta" ,
"gray_shulker_box" ,
"gray_stained_glass" ,
"gray_stained_glass_pane" ,
"gray_terracotta" ,
"gray_wool" ,
"gray_wool_slab" ,
"gray_wool_stairs" ,
"gray_bundle" ,
"gray_cushion" ,
"gray_harness" ] ;
static C_DYED_GREEN_TAG_LIST : & [& str ] = & ["green_banner" ,
"green_bed" ,
"green_candle" ,
"green_carpet" ,
"green_concrete" ,
"green_concrete_powder" ,
"green_glazed_terracotta" ,
"green_shulker_box" ,
"green_stained_glass" ,
"green_stained_glass_pane" ,
"green_terracotta" ,
"green_wool" ,
"green_wool_slab" ,
"green_wool_stairs" ,
"green_bundle" ,
"green_cushion" ,
"green_harness" ] ;
static C_DYED_LIGHT_BLUE_TAG_LIST : & [& str ] = & ["light_blue_banner" ,
"light_blue_bed" ,
"light_blue_candle" ,
"light_blue_carpet" ,
"light_blue_concrete" ,
"light_blue_concrete_powder" ,
"light_blue_glazed_terracotta" ,
"light_blue_shulker_box" ,
"light_blue_stained_glass" ,
"light_blue_stained_glass_pane" ,
"light_blue_terracotta" ,
"light_blue_wool" ,
"light_blue_wool_slab" ,
"light_blue_wool_stairs" ,
"light_blue_bundle" ,
"light_blue_cushion" ,
"light_blue_harness" ] ;
static C_DYED_LIGHT_GRAY_TAG_LIST : & [& str ] = & ["light_gray_banner" ,
"light_gray_bed" ,
"light_gray_candle" ,
"light_gray_carpet" ,
"light_gray_concrete" ,
"light_gray_concrete_powder" ,
"light_gray_glazed_terracotta" ,
"light_gray_shulker_box" ,
"light_gray_stained_glass" ,
"light_gray_stained_glass_pane" ,
"light_gray_terracotta" ,
"light_gray_wool" ,
"light_gray_wool_slab" ,
"light_gray_wool_stairs" ,
"light_gray_bundle" ,
"light_gray_cushion" ,
"light_gray_harness" ] ;
static C_DYED_LIME_TAG_LIST : & [& str ] = & ["lime_banner" ,
"lime_bed" ,
"lime_candle" ,
"lime_carpet" ,
"lime_concrete" ,
"lime_concrete_powder" ,
"lime_glazed_terracotta" ,
"lime_shulker_box" ,
"lime_stained_glass" ,
"lime_stained_glass_pane" ,
"lime_terracotta" ,
"lime_wool" ,
"lime_wool_slab" ,
"lime_wool_stairs" ,
"lime_bundle" ,
"lime_cushion" ,
"lime_harness" ] ;
static C_DYED_MAGENTA_TAG_LIST : & [& str ] = & ["magenta_banner" ,
"magenta_bed" ,
"magenta_candle" ,
"magenta_carpet" ,
"magenta_concrete" ,
"magenta_concrete_powder" ,
"magenta_glazed_terracotta" ,
"magenta_shulker_box" ,
"magenta_stained_glass" ,
"magenta_stained_glass_pane" ,
"magenta_terracotta" ,
"magenta_wool" ,
"magenta_wool_slab" ,
"magenta_wool_stairs" ,
"magenta_bundle" ,
"magenta_cushion" ,
"magenta_harness" ] ;
static C_DYED_ORANGE_TAG_LIST : & [& str ] = & ["orange_banner" ,
"orange_bed" ,
"orange_candle" ,
"orange_carpet" ,
"orange_concrete" ,
"orange_concrete_powder" ,
"orange_glazed_terracotta" ,
"orange_shulker_box" ,
"orange_stained_glass" ,
"orange_stained_glass_pane" ,
"orange_terracotta" ,
"orange_wool" ,
"orange_wool_slab" ,
"orange_wool_stairs" ,
"orange_bundle" ,
"orange_cushion" ,
"orange_harness" ] ;
static C_DYED_PINK_TAG_LIST : & [& str ] = & ["pink_banner" ,
"pink_bed" ,
"pink_candle" ,
"pink_carpet" ,
"pink_concrete" ,
"pink_concrete_powder" ,
"pink_glazed_terracotta" ,
"pink_shulker_box" ,
"pink_stained_glass" ,
"pink_stained_glass_pane" ,
"pink_terracotta" ,
"pink_wool" ,
"pink_wool_slab" ,
"pink_wool_stairs" ,
"pink_bundle" ,
"pink_cushion" ,
"pink_harness" ] ;
static C_DYED_PURPLE_TAG_LIST : & [& str ] = & ["purple_banner" ,
"purple_bed" ,
"purple_candle" ,
"purple_carpet" ,
"purple_concrete" ,
"purple_concrete_powder" ,
"purple_glazed_terracotta" ,
"purple_shulker_box" ,
"purple_stained_glass" ,
"purple_stained_glass_pane" ,
"purple_terracotta" ,
"purple_wool" ,
"purple_wool_slab" ,
"purple_wool_stairs" ,
"purple_bundle" ,
"purple_cushion" ,
"purple_harness" ] ;
static C_DYED_RED_TAG_LIST : & [& str ] = & ["red_banner" ,
"red_bed" ,
"red_candle" ,
"red_carpet" ,
"red_concrete" ,
"red_concrete_powder" ,
"red_glazed_terracotta" ,
"red_shulker_box" ,
"red_stained_glass" ,
"red_stained_glass_pane" ,
"red_terracotta" ,
"red_wool" ,
"red_wool_slab" ,
"red_wool_stairs" ,
"red_bundle" ,
"red_cushion" ,
"red_harness" ] ;
static C_DYED_WHITE_TAG_LIST : & [& str ] = & ["white_banner" ,
"white_bed" ,
"white_candle" ,
"white_carpet" ,
"white_concrete" ,
"white_concrete_powder" ,
"white_glazed_terracotta" ,
"white_shulker_box" ,
"white_stained_glass" ,
"white_stained_glass_pane" ,
"white_terracotta" ,
"white_wool" ,
"white_wool_slab" ,
"white_wool_stairs" ,
"white_bundle" ,
"white_cushion" ,
"white_harness" ] ;
static C_DYED_YELLOW_TAG_LIST : & [& str ] = & ["yellow_banner" ,
"yellow_bed" ,
"yellow_candle" ,
"yellow_carpet" ,
"yellow_concrete" ,
"yellow_concrete_powder" ,
"yellow_glazed_terracotta" ,
"yellow_shulker_box" ,
"yellow_stained_glass" ,
"yellow_stained_glass_pane" ,
"yellow_terracotta" ,
"yellow_wool" ,
"yellow_wool_slab" ,
"yellow_wool_stairs" ,
"yellow_bundle" ,
"yellow_cushion" ,
"yellow_harness" ] ;
static C_DYES_TAG_LIST : & [& str ] = & ["white_dye" ,
"orange_dye" ,
"magenta_dye" ,
"light_blue_dye" ,
"yellow_dye" ,
"lime_dye" ,
"pink_dye" ,
"gray_dye" ,
"light_gray_dye" ,
"cyan_dye" ,
"purple_dye" ,
"blue_dye" ,
"brown_dye" ,
"green_dye" ,
"red_dye" ,
"black_dye" ] ;
static C_DYES_BLACK_TAG_LIST : & [& str ] = & ["black_dye" ] ;
static C_DYES_BLUE_TAG_LIST : & [& str ] = & ["blue_dye" ] ;
static C_DYES_BROWN_TAG_LIST : & [& str ] = & ["brown_dye" ] ;
static C_DYES_CYAN_TAG_LIST : & [& str ] = & ["cyan_dye" ] ;
static C_DYES_GRAY_TAG_LIST : & [& str ] = & ["gray_dye" ] ;
static C_DYES_GREEN_TAG_LIST : & [& str ] = & ["green_dye" ] ;
static C_DYES_LIGHT_BLUE_TAG_LIST : & [& str ] = & ["light_blue_dye" ] ;
static C_DYES_LIGHT_GRAY_TAG_LIST : & [& str ] = & ["light_gray_dye" ] ;
static C_DYES_LIME_TAG_LIST : & [& str ] = & ["lime_dye" ] ;
static C_DYES_MAGENTA_TAG_LIST : & [& str ] = & ["magenta_dye" ] ;
static C_DYES_ORANGE_TAG_LIST : & [& str ] = & ["orange_dye" ] ;
static C_DYES_PINK_TAG_LIST : & [& str ] = & ["pink_dye" ] ;
static C_DYES_PURPLE_TAG_LIST : & [& str ] = & ["purple_dye" ] ;
static C_DYES_RED_TAG_LIST : & [& str ] = & ["red_dye" ] ;
static C_DYES_WHITE_TAG_LIST : & [& str ] = & ["white_dye" ] ;
static C_DYES_YELLOW_TAG_LIST : & [& str ] = & ["yellow_dye" ] ;
static C_EGGS_TAG_LIST : & [& str ] = & ["egg" ,
"brown_egg" ,
"blue_egg" ] ;
static C_ENCHANTABLES_TAG_LIST : & [& str ] = & ["leather_boots" ,
"copper_boots" ,
"chainmail_boots" ,
"golden_boots" ,
"iron_boots" ,
"diamond_boots" ,
"netherite_boots" ,
"leather_leggings" ,
"copper_leggings" ,
"chainmail_leggings" ,
"golden_leggings" ,
"iron_leggings" ,
"diamond_leggings" ,
"netherite_leggings" ,
"leather_chestplate" ,
"copper_chestplate" ,
"chainmail_chestplate" ,
"golden_chestplate" ,
"iron_chestplate" ,
"diamond_chestplate" ,
"netherite_chestplate" ,
"leather_helmet" ,
"copper_helmet" ,
"chainmail_helmet" ,
"golden_helmet" ,
"iron_helmet" ,
"diamond_helmet" ,
"netherite_helmet" ,
"turtle_helmet" ,
"elytra" ,
"player_head" ,
"creeper_head" ,
"zombie_head" ,
"skeleton_skull" ,
"wither_skeleton_skull" ,
"dragon_head" ,
"piglin_head" ,
"carved_pumpkin" ,
"diamond_sword" ,
"stone_sword" ,
"golden_sword" ,
"netherite_sword" ,
"wooden_sword" ,
"iron_sword" ,
"copper_sword" ,
"diamond_spear" ,
"stone_spear" ,
"golden_spear" ,
"netherite_spear" ,
"wooden_spear" ,
"iron_spear" ,
"copper_spear" ,
"diamond_axe" ,
"stone_axe" ,
"golden_axe" ,
"netherite_axe" ,
"wooden_axe" ,
"iron_axe" ,
"copper_axe" ,
"mace" ,
"diamond_pickaxe" ,
"stone_pickaxe" ,
"golden_pickaxe" ,
"netherite_pickaxe" ,
"wooden_pickaxe" ,
"iron_pickaxe" ,
"copper_pickaxe" ,
"diamond_shovel" ,
"stone_shovel" ,
"golden_shovel" ,
"netherite_shovel" ,
"wooden_shovel" ,
"iron_shovel" ,
"copper_shovel" ,
"diamond_hoe" ,
"stone_hoe" ,
"golden_hoe" ,
"netherite_hoe" ,
"wooden_hoe" ,
"iron_hoe" ,
"copper_hoe" ,
"shears" ,
"fishing_rod" ,
"trident" ,
"bow" ,
"crossbow" ,
"shield" ,
"flint_and_steel" ,
"brush" ,
"carrot_on_a_stick" ,
"warped_fungus_on_a_stick" ,
"compass" ] ;
static C_END_STONES_TAG_LIST : & [& str ] = & ["end_stone" ] ;
static C_ENDER_PEARLS_TAG_LIST : & [& str ] = & ["ender_pearl" ] ;
static C_FEATHERS_TAG_LIST : & [& str ] = & ["feather" ] ;
static C_FENCE_GATES_TAG_LIST : & [& str ] = & ["oak_fence_gate" ,
"spruce_fence_gate" ,
"birch_fence_gate" ,
"jungle_fence_gate" ,
"acacia_fence_gate" ,
"dark_oak_fence_gate" ,
"crimson_fence_gate" ,
"warped_fence_gate" ,
"mangrove_fence_gate" ,
"bamboo_fence_gate" ,
"cherry_fence_gate" ,
"pale_oak_fence_gate" ] ;
static C_FENCE_GATES_WOODEN_TAG_LIST : & [& str ] = & ["oak_fence_gate" ,
"spruce_fence_gate" ,
"birch_fence_gate" ,
"jungle_fence_gate" ,
"acacia_fence_gate" ,
"dark_oak_fence_gate" ,
"crimson_fence_gate" ,
"warped_fence_gate" ,
"mangrove_fence_gate" ,
"bamboo_fence_gate" ,
"cherry_fence_gate" ,
"pale_oak_fence_gate" ] ;
static C_FENCES_TAG_LIST : & [& str ] = & ["oak_fence" ,
"spruce_fence" ,
"birch_fence" ,
"jungle_fence" ,
"acacia_fence" ,
"dark_oak_fence" ,
"crimson_fence" ,
"warped_fence" ,
"mangrove_fence" ,
"bamboo_fence" ,
"cherry_fence" ,
"pale_oak_fence" ,
"nether_brick_fence" ] ;
static C_FENCES_NETHER_BRICK_TAG_LIST : & [& str ] = & ["nether_brick_fence" ] ;
static C_FENCES_WOODEN_TAG_LIST : & [& str ] = & ["oak_fence" ,
"spruce_fence" ,
"birch_fence" ,
"jungle_fence" ,
"acacia_fence" ,
"dark_oak_fence" ,
"crimson_fence" ,
"warped_fence" ,
"mangrove_fence" ,
"bamboo_fence" ,
"cherry_fence" ,
"pale_oak_fence" ] ;
static C_FERTILIZERS_TAG_LIST : & [& str ] = & ["bone_meal" ] ;
static C_FLOWERS_TAG_LIST : & [& str ] = & ["cherry_leaves" ,
"flowering_azalea_leaves" ,
"flowering_azalea" ,
"mangrove_propagule" ,
"pink_petals" ,
"wildflowers" ,
"chorus_flower" ,
"spore_blossom" ,
"cactus_flower" ,
"dandelion" ,
"poppy" ,
"blue_orchid" ,
"allium" ,
"azure_bluet" ,
"red_tulip" ,
"orange_tulip" ,
"white_tulip" ,
"pink_tulip" ,
"oxeye_daisy" ,
"cornflower" ,
"lily_of_the_valley" ,
"wither_rose" ,
"torchflower" ,
"open_eyeblossom" ,
"closed_eyeblossom" ,
"sunflower" ,
"lilac" ,
"peony" ,
"rose_bush" ,
"pitcher_plant" ] ;
static C_FLOWERS_SMALL_TAG_LIST : & [& str ] = & ["dandelion" ,
"poppy" ,
"blue_orchid" ,
"allium" ,
"azure_bluet" ,
"red_tulip" ,
"orange_tulip" ,
"white_tulip" ,
"pink_tulip" ,
"oxeye_daisy" ,
"cornflower" ,
"lily_of_the_valley" ,
"wither_rose" ,
"torchflower" ,
"open_eyeblossom" ,
"closed_eyeblossom" ] ;
static C_FLOWERS_TALL_TAG_LIST : & [& str ] = & ["sunflower" ,
"lilac" ,
"peony" ,
"rose_bush" ,
"pitcher_plant" ] ;
static C_FOODS_TAG_LIST : & [& str ] = & ["baked_potato" ,
"pumpkin_pie" ,
"honey_bottle" ,
"ominous_bottle" ,
"dried_kelp" ,
"apple" ,
"golden_apple" ,
"enchanted_golden_apple" ,
"chorus_fruit" ,
"melon_slice" ,
"carrot" ,
"golden_carrot" ,
"potato" ,
"beetroot" ,
"sweet_berries" ,
"glow_berries" ,
"bread" ,
"cookie" ,
"beef" ,
"porkchop" ,
"chicken" ,
"rabbit" ,
"mutton" ,
"cod" ,
"salmon" ,
"tropical_fish" ,
"pufferfish" ,
"cooked_beef" ,
"cooked_porkchop" ,
"cooked_chicken" ,
"cooked_rabbit" ,
"cooked_mutton" ,
"cooked_cod" ,
"cooked_salmon" ,
"beetroot_soup" ,
"mushroom_stew" ,
"rabbit_stew" ,
"suspicious_stew" ,
"cake" ,
"poisonous_potato" ,
"spider_eye" ,
"rotten_flesh" ] ;
static C_FOODS_BERRY_TAG_LIST : & [& str ] = & ["sweet_berries" ,
"glow_berries" ] ;
static C_FOODS_BREAD_TAG_LIST : & [& str ] = & ["bread" ] ;
static C_FOODS_COOKED_FISH_TAG_LIST : & [& str ] = & ["cooked_cod" ,
"cooked_salmon" ] ;
static C_FOODS_COOKED_MEAT_TAG_LIST : & [& str ] = & ["cooked_beef" ,
"cooked_porkchop" ,
"cooked_chicken" ,
"cooked_rabbit" ,
"cooked_mutton" ] ;
static C_FOODS_COOKIE_TAG_LIST : & [& str ] = & ["cookie" ] ;
static C_FOODS_EDIBLE_WHEN_PLACED_TAG_LIST : & [& str ] = & ["cake" ] ;
static C_FOODS_FOOD_POISONING_TAG_LIST : & [& str ] = & ["poisonous_potato" ,
"pufferfish" ,
"spider_eye" ,
"chicken" ,
"rotten_flesh" ] ;
static C_FOODS_FRUIT_TAG_LIST : & [& str ] = & ["apple" ,
"golden_apple" ,
"enchanted_golden_apple" ,
"chorus_fruit" ,
"melon_slice" ] ;
static C_FOODS_GOLDEN_TAG_LIST : & [& str ] = & ["golden_apple" ,
"enchanted_golden_apple" ,
"golden_carrot" ] ;
static C_FOODS_PIE_TAG_LIST : & [& str ] = & ["pumpkin_pie" ] ;
static C_FOODS_RAW_FISH_TAG_LIST : & [& str ] = & ["cod" ,
"salmon" ,
"tropical_fish" ,
"pufferfish" ] ;
static C_FOODS_RAW_MEAT_TAG_LIST : & [& str ] = & ["beef" ,
"porkchop" ,
"chicken" ,
"rabbit" ,
"mutton" ] ;
static C_FOODS_SOUP_TAG_LIST : & [& str ] = & ["beetroot_soup" ,
"mushroom_stew" ,
"rabbit_stew" ,
"suspicious_stew" ] ;
static C_FOODS_VEGETABLE_TAG_LIST : & [& str ] = & ["carrot" ,
"golden_carrot" ,
"potato" ,
"beetroot" ] ;
static C_FROGLIGHTS_TAG_LIST : & [& str ] = & ["ochre_froglight" ,
"pearlescent_froglight" ,
"verdant_froglight" ] ;
static C_GEMS_TAG_LIST : & [& str ] = & ["amethyst_shard" ,
"diamond" ,
"emerald" ,
"lapis_lazuli" ,
"prismarine_crystals" ,
"quartz" ] ;
static C_GEMS_AMETHYST_TAG_LIST : & [& str ] = & ["amethyst_shard" ] ;
static C_GEMS_DIAMOND_TAG_LIST : & [& str ] = & ["diamond" ] ;
static C_GEMS_EMERALD_TAG_LIST : & [& str ] = & ["emerald" ] ;
static C_GEMS_LAPIS_TAG_LIST : & [& str ] = & ["lapis_lazuli" ] ;
static C_GEMS_PRISMARINE_TAG_LIST : & [& str ] = & ["prismarine_crystals" ] ;
static C_GEMS_QUARTZ_TAG_LIST : & [& str ] = & ["quartz" ] ;
static C_GLASS_BLOCKS_TAG_LIST : & [& str ] = & ["glass" ,
"white_stained_glass" ,
"orange_stained_glass" ,
"magenta_stained_glass" ,
"light_blue_stained_glass" ,
"yellow_stained_glass" ,
"lime_stained_glass" ,
"pink_stained_glass" ,
"gray_stained_glass" ,
"light_gray_stained_glass" ,
"cyan_stained_glass" ,
"purple_stained_glass" ,
"blue_stained_glass" ,
"brown_stained_glass" ,
"green_stained_glass" ,
"red_stained_glass" ,
"black_stained_glass" ,
"tinted_glass" ] ;
static C_GLASS_BLOCKS_CHEAP_TAG_LIST : & [& str ] = & ["glass" ,
"white_stained_glass" ,
"orange_stained_glass" ,
"magenta_stained_glass" ,
"light_blue_stained_glass" ,
"yellow_stained_glass" ,
"lime_stained_glass" ,
"pink_stained_glass" ,
"gray_stained_glass" ,
"light_gray_stained_glass" ,
"cyan_stained_glass" ,
"purple_stained_glass" ,
"blue_stained_glass" ,
"brown_stained_glass" ,
"green_stained_glass" ,
"red_stained_glass" ,
"black_stained_glass" ] ;
static C_GLASS_BLOCKS_COLORLESS_TAG_LIST : & [& str ] = & ["glass" ] ;
static C_GLASS_BLOCKS_TINTED_TAG_LIST : & [& str ] = & ["tinted_glass" ] ;
static C_GLASS_PANES_TAG_LIST : & [& str ] = & ["white_stained_glass_pane" ,
"orange_stained_glass_pane" ,
"magenta_stained_glass_pane" ,
"light_blue_stained_glass_pane" ,
"yellow_stained_glass_pane" ,
"lime_stained_glass_pane" ,
"pink_stained_glass_pane" ,
"gray_stained_glass_pane" ,
"light_gray_stained_glass_pane" ,
"cyan_stained_glass_pane" ,
"purple_stained_glass_pane" ,
"blue_stained_glass_pane" ,
"brown_stained_glass_pane" ,
"green_stained_glass_pane" ,
"red_stained_glass_pane" ,
"black_stained_glass_pane" ,
"glass_pane" ] ;
static C_GLASS_PANES_COLORLESS_TAG_LIST : & [& str ] = & ["glass_pane" ] ;
static C_GLAZED_TERRACOTTAS_TAG_LIST : & [& str ] = & ["white_glazed_terracotta" ,
"orange_glazed_terracotta" ,
"magenta_glazed_terracotta" ,
"light_blue_glazed_terracotta" ,
"yellow_glazed_terracotta" ,
"lime_glazed_terracotta" ,
"pink_glazed_terracotta" ,
"gray_glazed_terracotta" ,
"light_gray_glazed_terracotta" ,
"cyan_glazed_terracotta" ,
"purple_glazed_terracotta" ,
"blue_glazed_terracotta" ,
"brown_glazed_terracotta" ,
"green_glazed_terracotta" ,
"red_glazed_terracotta" ,
"black_glazed_terracotta" ] ;
static C_GRAVELS_TAG_LIST : & [& str ] = & ["gravel" ] ;
static C_GUNPOWDERS_TAG_LIST : & [& str ] = & ["gunpowder" ] ;
static C_INGOTS_TAG_LIST : & [& str ] = & ["copper_ingot" ,
"iron_ingot" ,
"gold_ingot" ,
"netherite_ingot" ] ;
static C_INGOTS_COPPER_TAG_LIST : & [& str ] = & ["copper_ingot" ] ;
static C_INGOTS_GOLD_TAG_LIST : & [& str ] = & ["gold_ingot" ] ;
static C_INGOTS_IRON_TAG_LIST : & [& str ] = & ["iron_ingot" ] ;
static C_INGOTS_NETHERITE_TAG_LIST : & [& str ] = & ["netherite_ingot" ] ;
static C_LEATHERS_TAG_LIST : & [& str ] = & ["leather" ] ;
static C_MUSHROOMS_TAG_LIST : & [& str ] = & ["brown_mushroom" ,
"red_mushroom" ,
"shelf_mushroom" ] ;
static C_MUSIC_DISCS_TAG_LIST : & [& str ] = & ["music_disc_13" ,
"music_disc_cat" ,
"music_disc_blocks" ,
"music_disc_chirp" ,
"music_disc_far" ,
"music_disc_mall" ,
"music_disc_mellohi" ,
"music_disc_stal" ,
"music_disc_strad" ,
"music_disc_ward" ,
"music_disc_11" ,
"music_disc_wait" ,
"music_disc_otherside" ,
"music_disc_5" ,
"music_disc_pigstep" ,
"music_disc_relic" ,
"music_disc_creator" ,
"music_disc_creator_music_box" ,
"music_disc_precipice" ,
"music_disc_tears" ,
"music_disc_lava_chicken" ,
"music_disc_bounce" ] ;
static C_NATURAL_LOGS_TAG_LIST : & [& str ] = & ["acacia_log" ,
"bamboo_block" ,
"birch_log" ,
"cherry_log" ,
"dark_oak_log" ,
"jungle_log" ,
"mangrove_log" ,
"oak_log" ,
"pale_oak_log" ,
"spruce_log" ,
"poplar_log" ,
"crimson_stem" ,
"warped_stem" ] ;
static C_NATURAL_LOGS_NETHER_TAG_LIST : & [& str ] = & ["crimson_stem" ,
"warped_stem" ] ;
static C_NATURAL_LOGS_OVERWORLD_TAG_LIST : & [& str ] = & ["acacia_log" ,
"bamboo_block" ,
"birch_log" ,
"cherry_log" ,
"dark_oak_log" ,
"jungle_log" ,
"mangrove_log" ,
"oak_log" ,
"pale_oak_log" ,
"spruce_log" ,
"poplar_log" ] ;
static C_NATURAL_WOODS_TAG_LIST : & [& str ] = & ["acacia_wood" ,
"birch_wood" ,
"cherry_wood" ,
"dark_oak_wood" ,
"jungle_wood" ,
"mangrove_wood" ,
"oak_wood" ,
"pale_oak_wood" ,
"spruce_wood" ,
"poplar_wood" ,
"crimson_hyphae" ,
"warped_hyphae" ] ;
static C_NETHER_STARS_TAG_LIST : & [& str ] = & ["nether_star" ] ;
static C_NETHERRACKS_TAG_LIST : & [& str ] = & ["netherrack" ] ;
static C_NUGGETS_TAG_LIST : & [& str ] = & ["copper_nugget" ,
"iron_nugget" ,
"gold_nugget" ] ;
static C_NUGGETS_COPPER_TAG_LIST : & [& str ] = & ["copper_nugget" ] ;
static C_NUGGETS_GOLD_TAG_LIST : & [& str ] = & ["gold_nugget" ] ;
static C_NUGGETS_IRON_TAG_LIST : & [& str ] = & ["iron_nugget" ] ;
static C_OBSIDIANS_TAG_LIST : & [& str ] = & ["obsidian" ,
"crying_obsidian" ] ;
static C_OBSIDIANS_CRYING_TAG_LIST : & [& str ] = & ["crying_obsidian" ] ;
static C_OBSIDIANS_NORMAL_TAG_LIST : & [& str ] = & ["obsidian" ] ;
static C_ORE_BEARING_GROUND_DEEPSLATE_TAG_LIST : & [& str ] = & ["deepslate" ] ;
static C_ORE_BEARING_GROUND_NETHERRACK_TAG_LIST : & [& str ] = & ["netherrack" ] ;
static C_ORE_BEARING_GROUND_STONE_TAG_LIST : & [& str ] = & ["stone" ] ;
static C_ORE_RATES_DENSE_TAG_LIST : & [& str ] = & ["copper_ore" ,
"deepslate_copper_ore" ,
"deepslate_lapis_ore" ,
"deepslate_redstone_ore" ,
"lapis_ore" ,
"redstone_ore" ] ;
static C_ORE_RATES_SINGULAR_TAG_LIST : & [& str ] = & ["ancient_debris" ,
"coal_ore" ,
"deepslate_coal_ore" ,
"deepslate_diamond_ore" ,
"deepslate_emerald_ore" ,
"deepslate_gold_ore" ,
"deepslate_iron_ore" ,
"diamond_ore" ,
"emerald_ore" ,
"gold_ore" ,
"iron_ore" ,
"nether_quartz_ore" ] ;
static C_ORE_RATES_SPARSE_TAG_LIST : & [& str ] = & ["nether_gold_ore" ] ;
static C_ORES_TAG_LIST : & [& str ] = & ["coal_ore" ,
"deepslate_coal_ore" ,
"copper_ore" ,
"deepslate_copper_ore" ,
"diamond_ore" ,
"deepslate_diamond_ore" ,
"emerald_ore" ,
"deepslate_emerald_ore" ,
"gold_ore" ,
"nether_gold_ore" ,
"deepslate_gold_ore" ,
"iron_ore" ,
"deepslate_iron_ore" ,
"lapis_ore" ,
"deepslate_lapis_ore" ,
"ancient_debris" ,
"redstone_ore" ,
"deepslate_redstone_ore" ,
"nether_quartz_ore" ] ;
static C_ORES_COAL_TAG_LIST : & [& str ] = & ["coal_ore" ,
"deepslate_coal_ore" ] ;
static C_ORES_COPPER_TAG_LIST : & [& str ] = & ["copper_ore" ,
"deepslate_copper_ore" ] ;
static C_ORES_DIAMOND_TAG_LIST : & [& str ] = & ["diamond_ore" ,
"deepslate_diamond_ore" ] ;
static C_ORES_EMERALD_TAG_LIST : & [& str ] = & ["emerald_ore" ,
"deepslate_emerald_ore" ] ;
static C_ORES_GOLD_TAG_LIST : & [& str ] = & ["gold_ore" ,
"nether_gold_ore" ,
"deepslate_gold_ore" ] ;
static C_ORES_IRON_TAG_LIST : & [& str ] = & ["iron_ore" ,
"deepslate_iron_ore" ] ;
static C_ORES_LAPIS_TAG_LIST : & [& str ] = & ["lapis_ore" ,
"deepslate_lapis_ore" ] ;
static C_ORES_NETHERITE_SCRAP_TAG_LIST : & [& str ] = & ["ancient_debris" ] ;
static C_ORES_QUARTZ_TAG_LIST : & [& str ] = & ["nether_quartz_ore" ] ;
static C_ORES_REDSTONE_TAG_LIST : & [& str ] = & ["redstone_ore" ,
"deepslate_redstone_ore" ] ;
static C_ORES_IN_GROUND_DEEPSLATE_TAG_LIST : & [& str ] = & ["deepslate_coal_ore" ,
"deepslate_copper_ore" ,
"deepslate_diamond_ore" ,
"deepslate_emerald_ore" ,
"deepslate_gold_ore" ,
"deepslate_iron_ore" ,
"deepslate_lapis_ore" ,
"deepslate_redstone_ore" ] ;
static C_ORES_IN_GROUND_NETHERRACK_TAG_LIST : & [& str ] = & ["nether_gold_ore" ,
"nether_quartz_ore" ] ;
static C_ORES_IN_GROUND_STONE_TAG_LIST : & [& str ] = & ["coal_ore" ,
"copper_ore" ,
"diamond_ore" ,
"emerald_ore" ,
"gold_ore" ,
"iron_ore" ,
"lapis_ore" ,
"redstone_ore" ] ;
static C_PLAYER_WORKSTATIONS_CRAFTING_TABLES_TAG_LIST : & [& str ] = & ["crafting_table" ] ;
static C_PLAYER_WORKSTATIONS_FURNACES_TAG_LIST : & [& str ] = & ["furnace" ] ;
static C_POTIONS_TAG_LIST : & [& str ] = & ["potion" ,
"splash_potion" ,
"lingering_potion" ] ;
static C_POTIONS_BOTTLE_TAG_LIST : & [& str ] = & ["potion" ,
"splash_potion" ,
"lingering_potion" ] ;
static C_PUMPKINS_TAG_LIST : & [& str ] = & ["pumpkin" ,
"carved_pumpkin" ,
"jack_o_lantern" ] ;
static C_PUMPKINS_CARVED_TAG_LIST : & [& str ] = & ["carved_pumpkin" ] ;
static C_PUMPKINS_JACK_O_LANTERNS_TAG_LIST : & [& str ] = & ["jack_o_lantern" ] ;
static C_PUMPKINS_NORMAL_TAG_LIST : & [& str ] = & ["pumpkin" ] ;
static C_RAW_MATERIALS_TAG_LIST : & [& str ] = & ["raw_copper" ,
"raw_gold" ,
"raw_iron" ] ;
static C_RAW_MATERIALS_COPPER_TAG_LIST : & [& str ] = & ["raw_copper" ] ;
static C_RAW_MATERIALS_GOLD_TAG_LIST : & [& str ] = & ["raw_gold" ] ;
static C_RAW_MATERIALS_IRON_TAG_LIST : & [& str ] = & ["raw_iron" ] ;
static C_RODS_TAG_LIST : & [& str ] = & ["stick" ,
"blaze_rod" ,
"breeze_rod" ] ;
static C_RODS_BLAZE_TAG_LIST : & [& str ] = & ["blaze_rod" ] ;
static C_RODS_BREEZE_TAG_LIST : & [& str ] = & ["breeze_rod" ] ;
static C_RODS_WOODEN_TAG_LIST : & [& str ] = & ["stick" ] ;
static C_SANDS_TAG_LIST : & [& str ] = & ["sand" ,
"red_sand" ] ;
static C_SANDS_COLORLESS_TAG_LIST : & [& str ] = & ["sand" ] ;
static C_SANDS_RED_TAG_LIST : & [& str ] = & ["red_sand" ] ;
static C_SANDSTONE_BLOCKS_TAG_LIST : & [& str ] = & ["sandstone" ,
"cut_sandstone" ,
"smooth_sandstone" ,
"chiseled_sandstone" ,
"red_sandstone" ,
"cut_red_sandstone" ,
"smooth_red_sandstone" ,
"chiseled_red_sandstone" ] ;
static C_SANDSTONE_RED_BLOCKS_TAG_LIST : & [& str ] = & ["red_sandstone" ,
"cut_red_sandstone" ,
"smooth_red_sandstone" ,
"chiseled_red_sandstone" ] ;
static C_SANDSTONE_RED_SLABS_TAG_LIST : & [& str ] = & ["red_sandstone_slab" ,
"cut_red_sandstone_slab" ,
"smooth_red_sandstone_slab" ] ;
static C_SANDSTONE_RED_STAIRS_TAG_LIST : & [& str ] = & ["red_sandstone_stairs" ,
"smooth_red_sandstone_stairs" ] ;
static C_SANDSTONE_SLABS_TAG_LIST : & [& str ] = & ["sandstone_slab" ,
"cut_sandstone_slab" ,
"smooth_sandstone_slab" ,
"red_sandstone_slab" ,
"cut_red_sandstone_slab" ,
"smooth_red_sandstone_slab" ] ;
static C_SANDSTONE_STAIRS_TAG_LIST : & [& str ] = & ["sandstone_stairs" ,
"smooth_sandstone_stairs" ,
"red_sandstone_stairs" ,
"smooth_red_sandstone_stairs" ] ;
static C_SANDSTONE_UNCOLORED_BLOCKS_TAG_LIST : & [& str ] = & ["sandstone" ,
"cut_sandstone" ,
"smooth_sandstone" ,
"chiseled_sandstone" ] ;
static C_SANDSTONE_UNCOLORED_SLABS_TAG_LIST : & [& str ] = & ["sandstone_slab" ,
"cut_sandstone_slab" ,
"smooth_sandstone_slab" ] ;
static C_SANDSTONE_UNCOLORED_STAIRS_TAG_LIST : & [& str ] = & ["sandstone_stairs" ,
"smooth_sandstone_stairs" ] ;
static C_SEEDS_TAG_LIST : & [& str ] = & ["beetroot_seeds" ,
"melon_seeds" ,
"pumpkin_seeds" ,
"torchflower_seeds" ,
"pitcher_pod" ,
"wheat_seeds" ] ;
static C_SEEDS_BEETROOT_TAG_LIST : & [& str ] = & ["beetroot_seeds" ] ;
static C_SEEDS_MELON_TAG_LIST : & [& str ] = & ["melon_seeds" ] ;
static C_SEEDS_PITCHER_PLANT_TAG_LIST : & [& str ] = & ["pitcher_pod" ] ;
static C_SEEDS_PUMPKIN_TAG_LIST : & [& str ] = & ["pumpkin_seeds" ] ;
static C_SEEDS_TORCHFLOWER_TAG_LIST : & [& str ] = & ["torchflower_seeds" ] ;
static C_SEEDS_WHEAT_TAG_LIST : & [& str ] = & ["wheat_seeds" ] ;
static C_SHULKER_BOXES_TAG_LIST : & [& str ] = & ["shulker_box" ,
"white_shulker_box" ,
"orange_shulker_box" ,
"magenta_shulker_box" ,
"light_blue_shulker_box" ,
"yellow_shulker_box" ,
"lime_shulker_box" ,
"pink_shulker_box" ,
"gray_shulker_box" ,
"light_gray_shulker_box" ,
"cyan_shulker_box" ,
"purple_shulker_box" ,
"blue_shulker_box" ,
"brown_shulker_box" ,
"green_shulker_box" ,
"red_shulker_box" ,
"black_shulker_box" ] ;
static C_SLIME_BALLS_TAG_LIST : & [& str ] = & ["slime_ball" ] ;
static C_STONES_TAG_LIST : & [& str ] = & ["stone" ,
"andesite" ,
"diorite" ,
"granite" ,
"tuff" ,
"deepslate" ] ;
static C_STORAGE_BLOCKS_TAG_LIST : & [& str ] = & ["bone_block" ,
"coal_block" ,
"copper_block" ,
"diamond_block" ,
"dried_kelp_block" ,
"emerald_block" ,
"gold_block" ,
"iron_block" ,
"lapis_block" ,
"netherite_block" ,
"raw_copper_block" ,
"raw_gold_block" ,
"raw_iron_block" ,
"redstone_block" ,
"resin_block" ,
"slime_block" ,
"hay_block" ] ;
static C_STORAGE_BLOCKS_BONE_MEAL_TAG_LIST : & [& str ] = & ["bone_block" ] ;
static C_STORAGE_BLOCKS_COAL_TAG_LIST : & [& str ] = & ["coal_block" ] ;
static C_STORAGE_BLOCKS_COPPER_TAG_LIST : & [& str ] = & ["copper_block" ] ;
static C_STORAGE_BLOCKS_DIAMOND_TAG_LIST : & [& str ] = & ["diamond_block" ] ;
static C_STORAGE_BLOCKS_DRIED_KELP_TAG_LIST : & [& str ] = & ["dried_kelp_block" ] ;
static C_STORAGE_BLOCKS_EMERALD_TAG_LIST : & [& str ] = & ["emerald_block" ] ;
static C_STORAGE_BLOCKS_GOLD_TAG_LIST : & [& str ] = & ["gold_block" ] ;
static C_STORAGE_BLOCKS_IRON_TAG_LIST : & [& str ] = & ["iron_block" ] ;
static C_STORAGE_BLOCKS_LAPIS_TAG_LIST : & [& str ] = & ["lapis_block" ] ;
static C_STORAGE_BLOCKS_NETHERITE_TAG_LIST : & [& str ] = & ["netherite_block" ] ;
static C_STORAGE_BLOCKS_RAW_COPPER_TAG_LIST : & [& str ] = & ["raw_copper_block" ] ;
static C_STORAGE_BLOCKS_RAW_GOLD_TAG_LIST : & [& str ] = & ["raw_gold_block" ] ;
static C_STORAGE_BLOCKS_RAW_IRON_TAG_LIST : & [& str ] = & ["raw_iron_block" ] ;
static C_STORAGE_BLOCKS_REDSTONE_TAG_LIST : & [& str ] = & ["redstone_block" ] ;
static C_STORAGE_BLOCKS_RESIN_TAG_LIST : & [& str ] = & ["resin_block" ] ;
static C_STORAGE_BLOCKS_SLIME_TAG_LIST : & [& str ] = & ["slime_block" ] ;
static C_STORAGE_BLOCKS_WHEAT_TAG_LIST : & [& str ] = & ["hay_block" ] ;
static C_STRINGS_TAG_LIST : & [& str ] = & ["string" ] ;
static C_STRIPPED_LOGS_TAG_LIST : & [& str ] = & ["stripped_acacia_log" ,
"stripped_bamboo_block" ,
"stripped_birch_log" ,
"stripped_cherry_log" ,
"stripped_dark_oak_log" ,
"stripped_jungle_log" ,
"stripped_mangrove_log" ,
"stripped_oak_log" ,
"stripped_pale_oak_log" ,
"stripped_spruce_log" ,
"stripped_poplar_log" ,
"stripped_crimson_stem" ,
"stripped_warped_stem" ] ;
static C_STRIPPED_WOODS_TAG_LIST : & [& str ] = & ["stripped_acacia_wood" ,
"stripped_birch_wood" ,
"stripped_cherry_wood" ,
"stripped_dark_oak_wood" ,
"stripped_jungle_wood" ,
"stripped_mangrove_wood" ,
"stripped_oak_wood" ,
"stripped_pale_oak_wood" ,
"stripped_spruce_wood" ,
"stripped_poplar_wood" ,
"stripped_crimson_hyphae" ,
"stripped_warped_hyphae" ] ;
static C_TOOLS_TAG_LIST : & [& str ] = & ["diamond_axe" ,
"stone_axe" ,
"golden_axe" ,
"netherite_axe" ,
"wooden_axe" ,
"iron_axe" ,
"copper_axe" ,
"diamond_hoe" ,
"stone_hoe" ,
"golden_hoe" ,
"netherite_hoe" ,
"wooden_hoe" ,
"iron_hoe" ,
"copper_hoe" ,
"diamond_pickaxe" ,
"stone_pickaxe" ,
"golden_pickaxe" ,
"netherite_pickaxe" ,
"wooden_pickaxe" ,
"iron_pickaxe" ,
"copper_pickaxe" ,
"diamond_shovel" ,
"stone_shovel" ,
"golden_shovel" ,
"netherite_shovel" ,
"wooden_shovel" ,
"iron_shovel" ,
"copper_shovel" ,
"diamond_spear" ,
"stone_spear" ,
"golden_spear" ,
"netherite_spear" ,
"wooden_spear" ,
"iron_spear" ,
"copper_spear" ,
"diamond_sword" ,
"stone_sword" ,
"golden_sword" ,
"netherite_sword" ,
"wooden_sword" ,
"iron_sword" ,
"copper_sword" ,
"bow" ,
"brush" ,
"crossbow" ,
"fishing_rod" ,
"flint_and_steel" ,
"shears" ,
"shield" ,
"trident" ,
"mace" ] ;
static C_TOOLS_BOW_TAG_LIST : & [& str ] = & ["bow" ] ;
static C_TOOLS_BRUSH_TAG_LIST : & [& str ] = & ["brush" ] ;
static C_TOOLS_CROSSBOW_TAG_LIST : & [& str ] = & ["crossbow" ] ;
static C_TOOLS_FISHING_ROD_TAG_LIST : & [& str ] = & ["fishing_rod" ] ;
static C_TOOLS_IGNITER_TAG_LIST : & [& str ] = & ["flint_and_steel" ] ;
static C_TOOLS_MACE_TAG_LIST : & [& str ] = & ["mace" ] ;
static C_TOOLS_MELEE_WEAPON_TAG_LIST : & [& str ] = & ["mace" ,
"trident" ,
"wooden_sword" ,
"stone_sword" ,
"copper_sword" ,
"golden_sword" ,
"iron_sword" ,
"diamond_sword" ,
"netherite_sword" ,
"wooden_axe" ,
"stone_axe" ,
"copper_axe" ,
"golden_axe" ,
"iron_axe" ,
"diamond_axe" ,
"netherite_axe" ,
"wooden_spear" ,
"stone_spear" ,
"copper_spear" ,
"iron_spear" ,
"golden_spear" ,
"diamond_spear" ,
"netherite_spear" ] ;
static C_TOOLS_MINING_TOOL_TAG_LIST : & [& str ] = & ["wooden_pickaxe" ,
"stone_pickaxe" ,
"copper_pickaxe" ,
"golden_pickaxe" ,
"iron_pickaxe" ,
"diamond_pickaxe" ,
"netherite_pickaxe" ] ;
static C_TOOLS_RANGED_WEAPON_TAG_LIST : & [& str ] = & ["bow" ,
"crossbow" ,
"trident" ] ;
static C_TOOLS_SHEAR_TAG_LIST : & [& str ] = & ["shears" ] ;
static C_TOOLS_SHIELD_TAG_LIST : & [& str ] = & ["shield" ] ;
static C_TOOLS_TRIDENT_TAG_LIST : & [& str ] = & ["trident" ] ;
static C_VILLAGER_JOB_SITES_TAG_LIST : & [& str ] = & ["barrel" ,
"blast_furnace" ,
"brewing_stand" ,
"cartography_table" ,
"cauldron" ,
"composter" ,
"fletching_table" ,
"grindstone" ,
"lectern" ,
"loom" ,
"smithing_table" ,
"smoker" ,
"stonecutter" ] ;
static CAMEL_FOOD_TAG_LIST : & [& str ] = & ["cactus" ] ;
static CAMEL_HUSK_FOOD_TAG_LIST : & [& str ] = & ["rabbit_foot" ] ;
static CANDLES_TAG_LIST : & [& str ] = & ["candle" ,
"white_candle" ,
"orange_candle" ,
"magenta_candle" ,
"light_blue_candle" ,
"yellow_candle" ,
"lime_candle" ,
"pink_candle" ,
"gray_candle" ,
"light_gray_candle" ,
"cyan_candle" ,
"purple_candle" ,
"blue_candle" ,
"brown_candle" ,
"green_candle" ,
"red_candle" ,
"black_candle" ] ;
static CAT_COLLAR_DYES_TAG_LIST : & [& str ] = & ["white_dye" ,
"orange_dye" ,
"magenta_dye" ,
"light_blue_dye" ,
"yellow_dye" ,
"lime_dye" ,
"pink_dye" ,
"gray_dye" ,
"light_gray_dye" ,
"cyan_dye" ,
"purple_dye" ,
"blue_dye" ,
"brown_dye" ,
"green_dye" ,
"red_dye" ,
"black_dye" ] ;
static CAT_FOOD_TAG_LIST : & [& str ] = & ["cod" ,
"salmon" ] ;
static CAULDRON_CAN_REMOVE_DYE_TAG_LIST : & [& str ] = & ["leather_helmet" ,
"leather_chestplate" ,
"leather_leggings" ,
"leather_boots" ,
"leather_horse_armor" ,
"wolf_armor" ] ;
static CHAINS_TAG_LIST : & [& str ] = & ["iron_chain" ,
"copper_chain" ,
"exposed_copper_chain" ,
"weathered_copper_chain" ,
"oxidized_copper_chain" ,
"waxed_copper_chain" ,
"waxed_exposed_copper_chain" ,
"waxed_weathered_copper_chain" ,
"waxed_oxidized_copper_chain" ] ;
static CHERRY_LOGS_TAG_LIST : & [& str ] = & ["cherry_log" ,
"cherry_wood" ,
"stripped_cherry_log" ,
"stripped_cherry_wood" ] ;
static CHEST_ARMOR_TAG_LIST : & [& str ] = & ["leather_chestplate" ,
"copper_chestplate" ,
"chainmail_chestplate" ,
"golden_chestplate" ,
"iron_chestplate" ,
"diamond_chestplate" ,
"netherite_chestplate" ] ;
static CHEST_BOATS_TAG_LIST : & [& str ] = & ["oak_chest_boat" ,
"spruce_chest_boat" ,
"birch_chest_boat" ,
"jungle_chest_boat" ,
"acacia_chest_boat" ,
"dark_oak_chest_boat" ,
"pale_oak_chest_boat" ,
"mangrove_chest_boat" ,
"bamboo_chest_raft" ,
"cherry_chest_boat" ,
"poplar_chest_boat" ] ;
static CHICKEN_FOOD_TAG_LIST : & [& str ] = & ["wheat_seeds" ,
"melon_seeds" ,
"pumpkin_seeds" ,
"beetroot_seeds" ,
"torchflower_seeds" ,
"pitcher_pod" ] ;
static CLONABLE_MAPS_TAG_LIST : & [& str ] = & ["filled_map" ,
"ocean_monument_map" ,
"woodland_mansion_map" ,
"buried_trial_chambers_map" ,
"jungle_pyramid_map" ,
"swamp_hut_map" ,
"desert_village_map" ,
"plains_village_map" ,
"savanna_village_map" ,
"snowy_village_map" ,
"taiga_village_map" ,
"buried_treasure_map" ,
"buried_ancient_city_map" ,
"buried_mineshaft_map" ,
"desert_pyramid_map" ,
"abandoned_camp_map" ,
"warm_ocean_ruins_map" ] ;
static CLUSTER_MAX_HARVESTABLES_TAG_LIST : & [& str ] = & ["diamond_pickaxe" ,
"golden_pickaxe" ,
"iron_pickaxe" ,
"netherite_pickaxe" ,
"stone_pickaxe" ,
"wooden_pickaxe" ,
"copper_pickaxe" ] ;
static COAL_ORES_TAG_LIST : & [& str ] = & ["coal_ore" ,
"deepslate_coal_ore" ] ;
static COALS_TAG_LIST : & [& str ] = & ["coal" ,
"charcoal" ] ;
static COMPASSES_TAG_LIST : & [& str ] = & ["compass" ,
"recovery_compass" ] ;
static COMPLETES_FIND_TREE_TUTORIAL_TAG_LIST : & [& str ] = & ["dark_oak_log" ,
"dark_oak_wood" ,
"stripped_dark_oak_log" ,
"stripped_dark_oak_wood" ,
"pale_oak_log" ,
"pale_oak_wood" ,
"stripped_pale_oak_log" ,
"stripped_pale_oak_wood" ,
"oak_log" ,
"oak_wood" ,
"stripped_oak_log" ,
"stripped_oak_wood" ,
"acacia_log" ,
"acacia_wood" ,
"stripped_acacia_log" ,
"stripped_acacia_wood" ,
"birch_log" ,
"birch_wood" ,
"stripped_birch_log" ,
"stripped_birch_wood" ,
"jungle_log" ,
"jungle_wood" ,
"stripped_jungle_log" ,
"stripped_jungle_wood" ,
"spruce_log" ,
"spruce_wood" ,
"stripped_spruce_log" ,
"stripped_spruce_wood" ,
"mangrove_log" ,
"mangrove_wood" ,
"stripped_mangrove_log" ,
"stripped_mangrove_wood" ,
"cherry_log" ,
"cherry_wood" ,
"stripped_cherry_log" ,
"stripped_cherry_wood" ,
"poplar_log" ,
"poplar_wood" ,
"stripped_poplar_log" ,
"stripped_poplar_wood" ,
"crimson_stem" ,
"stripped_crimson_stem" ,
"crimson_hyphae" ,
"stripped_crimson_hyphae" ,
"warped_stem" ,
"stripped_warped_stem" ,
"warped_hyphae" ,
"stripped_warped_hyphae" ,
"jungle_leaves" ,
"oak_leaves" ,
"spruce_leaves" ,
"pale_oak_leaves" ,
"dark_oak_leaves" ,
"acacia_leaves" ,
"birch_leaves" ,
"azalea_leaves" ,
"flowering_azalea_leaves" ,
"mangrove_leaves" ,
"cherry_leaves" ,
"red_poplar_leaves" ,
"orange_poplar_leaves" ,
"yellow_poplar_leaves" ,
"nether_wart_block" ,
"warped_wart_block" ] ;
static CONCRETE_TAG_LIST : & [& str ] = & ["white_concrete" ,
"orange_concrete" ,
"magenta_concrete" ,
"light_blue_concrete" ,
"yellow_concrete" ,
"lime_concrete" ,
"pink_concrete" ,
"gray_concrete" ,
"light_gray_concrete" ,
"cyan_concrete" ,
"purple_concrete" ,
"blue_concrete" ,
"brown_concrete" ,
"green_concrete" ,
"red_concrete" ,
"black_concrete" ] ;
static CONCRETE_POWDERS_TAG_LIST : & [& str ] = & ["white_concrete_powder" ,
"orange_concrete_powder" ,
"magenta_concrete_powder" ,
"light_blue_concrete_powder" ,
"yellow_concrete_powder" ,
"lime_concrete_powder" ,
"pink_concrete_powder" ,
"gray_concrete_powder" ,
"light_gray_concrete_powder" ,
"cyan_concrete_powder" ,
"purple_concrete_powder" ,
"blue_concrete_powder" ,
"brown_concrete_powder" ,
"green_concrete_powder" ,
"red_concrete_powder" ,
"black_concrete_powder" ] ;
static CONCRETE_SLABS_TAG_LIST : & [& str ] = & ["white_concrete_slab" ,
"orange_concrete_slab" ,
"magenta_concrete_slab" ,
"light_blue_concrete_slab" ,
"yellow_concrete_slab" ,
"lime_concrete_slab" ,
"pink_concrete_slab" ,
"gray_concrete_slab" ,
"light_gray_concrete_slab" ,
"cyan_concrete_slab" ,
"purple_concrete_slab" ,
"blue_concrete_slab" ,
"brown_concrete_slab" ,
"green_concrete_slab" ,
"red_concrete_slab" ,
"black_concrete_slab" ] ;
static CONCRETE_STAIRS_TAG_LIST : & [& str ] = & ["white_concrete_stairs" ,
"orange_concrete_stairs" ,
"magenta_concrete_stairs" ,
"light_blue_concrete_stairs" ,
"yellow_concrete_stairs" ,
"lime_concrete_stairs" ,
"pink_concrete_stairs" ,
"gray_concrete_stairs" ,
"light_gray_concrete_stairs" ,
"cyan_concrete_stairs" ,
"purple_concrete_stairs" ,
"blue_concrete_stairs" ,
"brown_concrete_stairs" ,
"green_concrete_stairs" ,
"red_concrete_stairs" ,
"black_concrete_stairs" ] ;
static COPPER_TAG_LIST : & [& str ] = & ["copper_block" ,
"exposed_copper" ,
"weathered_copper" ,
"oxidized_copper" ,
"waxed_copper_block" ,
"waxed_exposed_copper" ,
"waxed_weathered_copper" ,
"waxed_oxidized_copper" ] ;
static COPPER_CHESTS_TAG_LIST : & [& str ] = & ["copper_chest" ,
"exposed_copper_chest" ,
"weathered_copper_chest" ,
"oxidized_copper_chest" ,
"waxed_copper_chest" ,
"waxed_exposed_copper_chest" ,
"waxed_weathered_copper_chest" ,
"waxed_oxidized_copper_chest" ] ;
static COPPER_GOLEM_STATUES_TAG_LIST : & [& str ] = & ["copper_golem_statue" ,
"exposed_copper_golem_statue" ,
"weathered_copper_golem_statue" ,
"oxidized_copper_golem_statue" ,
"waxed_copper_golem_statue" ,
"waxed_exposed_copper_golem_statue" ,
"waxed_weathered_copper_golem_statue" ,
"waxed_oxidized_copper_golem_statue" ] ;
static COPPER_ORES_TAG_LIST : & [& str ] = & ["copper_ore" ,
"deepslate_copper_ore" ] ;
static COPPER_TOOL_MATERIALS_TAG_LIST : & [& str ] = & ["copper_ingot" ] ;
static COW_FOOD_TAG_LIST : & [& str ] = & ["wheat" ] ;
static CREEPER_DROP_MUSIC_DISCS_TAG_LIST : & [& str ] = & ["music_disc_13" ,
"music_disc_cat" ,
"music_disc_blocks" ,
"music_disc_chirp" ,
"music_disc_far" ,
"music_disc_mall" ,
"music_disc_mellohi" ,
"music_disc_stal" ,
"music_disc_strad" ,
"music_disc_ward" ,
"music_disc_11" ,
"music_disc_wait" ] ;
static CREEPER_IGNITERS_TAG_LIST : & [& str ] = & ["flint_and_steel" ,
"fire_charge" ] ;
static CRIMSON_STEMS_TAG_LIST : & [& str ] = & ["crimson_stem" ,
"stripped_crimson_stem" ,
"crimson_hyphae" ,
"stripped_crimson_hyphae" ] ;
static CUSHIONS_TAG_LIST : & [& str ] = & ["white_cushion" ,
"orange_cushion" ,
"magenta_cushion" ,
"light_blue_cushion" ,
"yellow_cushion" ,
"lime_cushion" ,
"pink_cushion" ,
"gray_cushion" ,
"light_gray_cushion" ,
"cyan_cushion" ,
"purple_cushion" ,
"blue_cushion" ,
"brown_cushion" ,
"green_cushion" ,
"red_cushion" ,
"black_cushion" ] ;
static DAMPENS_VIBRATIONS_TAG_LIST : & [& str ] = & ["white_wool" ,
"orange_wool" ,
"magenta_wool" ,
"light_blue_wool" ,
"yellow_wool" ,
"lime_wool" ,
"pink_wool" ,
"gray_wool" ,
"light_gray_wool" ,
"cyan_wool" ,
"purple_wool" ,
"blue_wool" ,
"brown_wool" ,
"green_wool" ,
"red_wool" ,
"black_wool" ,
"white_carpet" ,
"orange_carpet" ,
"magenta_carpet" ,
"light_blue_carpet" ,
"yellow_carpet" ,
"lime_carpet" ,
"pink_carpet" ,
"gray_carpet" ,
"light_gray_carpet" ,
"cyan_carpet" ,
"purple_carpet" ,
"blue_carpet" ,
"brown_carpet" ,
"green_carpet" ,
"red_carpet" ,
"black_carpet" ,
"white_wool_slab" ,
"orange_wool_slab" ,
"magenta_wool_slab" ,
"light_blue_wool_slab" ,
"yellow_wool_slab" ,
"lime_wool_slab" ,
"pink_wool_slab" ,
"gray_wool_slab" ,
"light_gray_wool_slab" ,
"cyan_wool_slab" ,
"purple_wool_slab" ,
"blue_wool_slab" ,
"brown_wool_slab" ,
"green_wool_slab" ,
"red_wool_slab" ,
"black_wool_slab" ,
"white_wool_stairs" ,
"orange_wool_stairs" ,
"magenta_wool_stairs" ,
"light_blue_wool_stairs" ,
"yellow_wool_stairs" ,
"lime_wool_stairs" ,
"pink_wool_stairs" ,
"gray_wool_stairs" ,
"light_gray_wool_stairs" ,
"cyan_wool_stairs" ,
"purple_wool_stairs" ,
"blue_wool_stairs" ,
"brown_wool_stairs" ,
"green_wool_stairs" ,
"red_wool_stairs" ,
"black_wool_stairs" ] ;
static DARK_OAK_LOGS_TAG_LIST : & [& str ] = & ["dark_oak_log" ,
"dark_oak_wood" ,
"stripped_dark_oak_log" ,
"stripped_dark_oak_wood" ] ;
static DECORATED_POT_INGREDIENTS_TAG_LIST : & [& str ] = & ["brick" ,
"angler_pottery_sherd" ,
"archer_pottery_sherd" ,
"arms_up_pottery_sherd" ,
"blade_pottery_sherd" ,
"brewer_pottery_sherd" ,
"burn_pottery_sherd" ,
"danger_pottery_sherd" ,
"explorer_pottery_sherd" ,
"friend_pottery_sherd" ,
"heart_pottery_sherd" ,
"heartbreak_pottery_sherd" ,
"howl_pottery_sherd" ,
"miner_pottery_sherd" ,
"mourner_pottery_sherd" ,
"plenty_pottery_sherd" ,
"prize_pottery_sherd" ,
"sheaf_pottery_sherd" ,
"shelter_pottery_sherd" ,
"skull_pottery_sherd" ,
"snort_pottery_sherd" ,
"flow_pottery_sherd" ,
"guster_pottery_sherd" ,
"scrape_pottery_sherd" ] ;
static DECORATED_POT_SHERDS_TAG_LIST : & [& str ] = & ["angler_pottery_sherd" ,
"archer_pottery_sherd" ,
"arms_up_pottery_sherd" ,
"blade_pottery_sherd" ,
"brewer_pottery_sherd" ,
"burn_pottery_sherd" ,
"danger_pottery_sherd" ,
"explorer_pottery_sherd" ,
"friend_pottery_sherd" ,
"heart_pottery_sherd" ,
"heartbreak_pottery_sherd" ,
"howl_pottery_sherd" ,
"miner_pottery_sherd" ,
"mourner_pottery_sherd" ,
"plenty_pottery_sherd" ,
"prize_pottery_sherd" ,
"sheaf_pottery_sherd" ,
"shelter_pottery_sherd" ,
"skull_pottery_sherd" ,
"snort_pottery_sherd" ,
"flow_pottery_sherd" ,
"guster_pottery_sherd" ,
"scrape_pottery_sherd" ] ;
static DIAMOND_ORES_TAG_LIST : & [& str ] = & ["diamond_ore" ,
"deepslate_diamond_ore" ] ;
static DIAMOND_TOOL_MATERIALS_TAG_LIST : & [& str ] = & ["diamond" ] ;
static DIRT_TAG_LIST : & [& str ] = & ["dirt" ,
"coarse_dirt" ,
"rooted_dirt" ] ;
static DOORS_TAG_LIST : & [& str ] = & ["oak_door" ,
"spruce_door" ,
"birch_door" ,
"jungle_door" ,
"acacia_door" ,
"dark_oak_door" ,
"pale_oak_door" ,
"crimson_door" ,
"warped_door" ,
"mangrove_door" ,
"bamboo_door" ,
"cherry_door" ,
"poplar_door" ,
"copper_door" ,
"exposed_copper_door" ,
"weathered_copper_door" ,
"oxidized_copper_door" ,
"waxed_copper_door" ,
"waxed_exposed_copper_door" ,
"waxed_weathered_copper_door" ,
"waxed_oxidized_copper_door" ,
"iron_door" ] ;
static DOUSES_CAMPFIRES_TAG_LIST : & [& str ] = & ["diamond_shovel" ,
"stone_shovel" ,
"golden_shovel" ,
"netherite_shovel" ,
"wooden_shovel" ,
"iron_shovel" ,
"copper_shovel" ] ;
static DROWNED_PREFERRED_WEAPONS_TAG_LIST : & [& str ] = & ["trident" ] ;
static DUPLICATES_ALLAYS_TAG_LIST : & [& str ] = & ["amethyst_shard" ] ;
static DYES_TAG_LIST : & [& str ] = & ["white_dye" ,
"orange_dye" ,
"magenta_dye" ,
"light_blue_dye" ,
"yellow_dye" ,
"lime_dye" ,
"pink_dye" ,
"gray_dye" ,
"light_gray_dye" ,
"cyan_dye" ,
"purple_dye" ,
"blue_dye" ,
"brown_dye" ,
"green_dye" ,
"red_dye" ,
"black_dye" ] ;
static EGGS_TAG_LIST : & [& str ] = & ["egg" ,
"blue_egg" ,
"brown_egg" ] ;
static EMERALD_ORES_TAG_LIST : & [& str ] = & ["emerald_ore" ,
"deepslate_emerald_ore" ] ;
static ENCHANTABLE_ARMOR_TAG_LIST : & [& str ] = & ["leather_boots" ,
"copper_boots" ,
"chainmail_boots" ,
"golden_boots" ,
"iron_boots" ,
"diamond_boots" ,
"netherite_boots" ,
"leather_leggings" ,
"copper_leggings" ,
"chainmail_leggings" ,
"golden_leggings" ,
"iron_leggings" ,
"diamond_leggings" ,
"netherite_leggings" ,
"leather_chestplate" ,
"copper_chestplate" ,
"chainmail_chestplate" ,
"golden_chestplate" ,
"iron_chestplate" ,
"diamond_chestplate" ,
"netherite_chestplate" ,
"leather_helmet" ,
"copper_helmet" ,
"chainmail_helmet" ,
"golden_helmet" ,
"iron_helmet" ,
"diamond_helmet" ,
"netherite_helmet" ,
"turtle_helmet" ] ;
static ENCHANTABLE_BOW_TAG_LIST : & [& str ] = & ["bow" ] ;
static ENCHANTABLE_CHEST_ARMOR_TAG_LIST : & [& str ] = & ["leather_chestplate" ,
"copper_chestplate" ,
"chainmail_chestplate" ,
"golden_chestplate" ,
"iron_chestplate" ,
"diamond_chestplate" ,
"netherite_chestplate" ] ;
static ENCHANTABLE_CROSSBOW_TAG_LIST : & [& str ] = & ["crossbow" ] ;
static ENCHANTABLE_DURABILITY_TAG_LIST : & [& str ] = & ["leather_boots" ,
"copper_boots" ,
"chainmail_boots" ,
"golden_boots" ,
"iron_boots" ,
"diamond_boots" ,
"netherite_boots" ,
"leather_leggings" ,
"copper_leggings" ,
"chainmail_leggings" ,
"golden_leggings" ,
"iron_leggings" ,
"diamond_leggings" ,
"netherite_leggings" ,
"leather_chestplate" ,
"copper_chestplate" ,
"chainmail_chestplate" ,
"golden_chestplate" ,
"iron_chestplate" ,
"diamond_chestplate" ,
"netherite_chestplate" ,
"leather_helmet" ,
"copper_helmet" ,
"chainmail_helmet" ,
"golden_helmet" ,
"iron_helmet" ,
"diamond_helmet" ,
"netherite_helmet" ,
"turtle_helmet" ,
"elytra" ,
"shield" ,
"diamond_sword" ,
"stone_sword" ,
"golden_sword" ,
"netherite_sword" ,
"wooden_sword" ,
"iron_sword" ,
"copper_sword" ,
"diamond_axe" ,
"stone_axe" ,
"golden_axe" ,
"netherite_axe" ,
"wooden_axe" ,
"iron_axe" ,
"copper_axe" ,
"diamond_pickaxe" ,
"stone_pickaxe" ,
"golden_pickaxe" ,
"netherite_pickaxe" ,
"wooden_pickaxe" ,
"iron_pickaxe" ,
"copper_pickaxe" ,
"diamond_shovel" ,
"stone_shovel" ,
"golden_shovel" ,
"netherite_shovel" ,
"wooden_shovel" ,
"iron_shovel" ,
"copper_shovel" ,
"diamond_hoe" ,
"stone_hoe" ,
"golden_hoe" ,
"netherite_hoe" ,
"wooden_hoe" ,
"iron_hoe" ,
"copper_hoe" ,
"bow" ,
"crossbow" ,
"trident" ,
"flint_and_steel" ,
"shears" ,
"brush" ,
"fishing_rod" ,
"carrot_on_a_stick" ,
"warped_fungus_on_a_stick" ,
"mace" ,
"diamond_spear" ,
"stone_spear" ,
"golden_spear" ,
"netherite_spear" ,
"wooden_spear" ,
"iron_spear" ,
"copper_spear" ] ;
static ENCHANTABLE_EQUIPPABLE_TAG_LIST : & [& str ] = & ["leather_boots" ,
"copper_boots" ,
"chainmail_boots" ,
"golden_boots" ,
"iron_boots" ,
"diamond_boots" ,
"netherite_boots" ,
"leather_leggings" ,
"copper_leggings" ,
"chainmail_leggings" ,
"golden_leggings" ,
"iron_leggings" ,
"diamond_leggings" ,
"netherite_leggings" ,
"leather_chestplate" ,
"copper_chestplate" ,
"chainmail_chestplate" ,
"golden_chestplate" ,
"iron_chestplate" ,
"diamond_chestplate" ,
"netherite_chestplate" ,
"leather_helmet" ,
"copper_helmet" ,
"chainmail_helmet" ,
"golden_helmet" ,
"iron_helmet" ,
"diamond_helmet" ,
"netherite_helmet" ,
"turtle_helmet" ,
"elytra" ,
"player_head" ,
"creeper_head" ,
"zombie_head" ,
"skeleton_skull" ,
"wither_skeleton_skull" ,
"dragon_head" ,
"piglin_head" ,
"carved_pumpkin" ] ;
static ENCHANTABLE_FIRE_ASPECT_TAG_LIST : & [& str ] = & ["diamond_sword" ,
"stone_sword" ,
"golden_sword" ,
"netherite_sword" ,
"wooden_sword" ,
"iron_sword" ,
"copper_sword" ,
"diamond_spear" ,
"stone_spear" ,
"golden_spear" ,
"netherite_spear" ,
"wooden_spear" ,
"iron_spear" ,
"copper_spear" ,
"mace" ] ;
static ENCHANTABLE_FISHING_TAG_LIST : & [& str ] = & ["fishing_rod" ] ;
static ENCHANTABLE_FOOT_ARMOR_TAG_LIST : & [& str ] = & ["leather_boots" ,
"copper_boots" ,
"chainmail_boots" ,
"golden_boots" ,
"iron_boots" ,
"diamond_boots" ,
"netherite_boots" ] ;
static ENCHANTABLE_HEAD_ARMOR_TAG_LIST : & [& str ] = & ["leather_helmet" ,
"copper_helmet" ,
"chainmail_helmet" ,
"golden_helmet" ,
"iron_helmet" ,
"diamond_helmet" ,
"netherite_helmet" ,
"turtle_helmet" ] ;
static ENCHANTABLE_LEG_ARMOR_TAG_LIST : & [& str ] = & ["leather_leggings" ,
"copper_leggings" ,
"chainmail_leggings" ,
"golden_leggings" ,
"iron_leggings" ,
"diamond_leggings" ,
"netherite_leggings" ] ;
static ENCHANTABLE_LUNGE_TAG_LIST : & [& str ] = & ["diamond_spear" ,
"stone_spear" ,
"golden_spear" ,
"netherite_spear" ,
"wooden_spear" ,
"iron_spear" ,
"copper_spear" ] ;
static ENCHANTABLE_MACE_TAG_LIST : & [& str ] = & ["mace" ] ;
static ENCHANTABLE_MELEE_WEAPON_TAG_LIST : & [& str ] = & ["diamond_sword" ,
"stone_sword" ,
"golden_sword" ,
"netherite_sword" ,
"wooden_sword" ,
"iron_sword" ,
"copper_sword" ,
"diamond_spear" ,
"stone_spear" ,
"golden_spear" ,
"netherite_spear" ,
"wooden_spear" ,
"iron_spear" ,
"copper_spear" ] ;
static ENCHANTABLE_MINING_TAG_LIST : & [& str ] = & ["diamond_axe" ,
"stone_axe" ,
"golden_axe" ,
"netherite_axe" ,
"wooden_axe" ,
"iron_axe" ,
"copper_axe" ,
"diamond_pickaxe" ,
"stone_pickaxe" ,
"golden_pickaxe" ,
"netherite_pickaxe" ,
"wooden_pickaxe" ,
"iron_pickaxe" ,
"copper_pickaxe" ,
"diamond_shovel" ,
"stone_shovel" ,
"golden_shovel" ,
"netherite_shovel" ,
"wooden_shovel" ,
"iron_shovel" ,
"copper_shovel" ,
"diamond_hoe" ,
"stone_hoe" ,
"golden_hoe" ,
"netherite_hoe" ,
"wooden_hoe" ,
"iron_hoe" ,
"copper_hoe" ,
"shears" ] ;
static ENCHANTABLE_MINING_LOOT_TAG_LIST : & [& str ] = & ["diamond_axe" ,
"stone_axe" ,
"golden_axe" ,
"netherite_axe" ,
"wooden_axe" ,
"iron_axe" ,
"copper_axe" ,
"diamond_pickaxe" ,
"stone_pickaxe" ,
"golden_pickaxe" ,
"netherite_pickaxe" ,
"wooden_pickaxe" ,
"iron_pickaxe" ,
"copper_pickaxe" ,
"diamond_shovel" ,
"stone_shovel" ,
"golden_shovel" ,
"netherite_shovel" ,
"wooden_shovel" ,
"iron_shovel" ,
"copper_shovel" ,
"diamond_hoe" ,
"stone_hoe" ,
"golden_hoe" ,
"netherite_hoe" ,
"wooden_hoe" ,
"iron_hoe" ,
"copper_hoe" ] ;
static ENCHANTABLE_SHARP_WEAPON_TAG_LIST : & [& str ] = & ["diamond_sword" ,
"stone_sword" ,
"golden_sword" ,
"netherite_sword" ,
"wooden_sword" ,
"iron_sword" ,
"copper_sword" ,
"diamond_spear" ,
"stone_spear" ,
"golden_spear" ,
"netherite_spear" ,
"wooden_spear" ,
"iron_spear" ,
"copper_spear" ,
"diamond_axe" ,
"stone_axe" ,
"golden_axe" ,
"netherite_axe" ,
"wooden_axe" ,
"iron_axe" ,
"copper_axe" ] ;
static ENCHANTABLE_SWEEPING_TAG_LIST : & [& str ] = & ["diamond_sword" ,
"stone_sword" ,
"golden_sword" ,
"netherite_sword" ,
"wooden_sword" ,
"iron_sword" ,
"copper_sword" ] ;
static ENCHANTABLE_TRIDENT_TAG_LIST : & [& str ] = & ["trident" ] ;
static ENCHANTABLE_VANISHING_TAG_LIST : & [& str ] = & ["leather_boots" ,
"copper_boots" ,
"chainmail_boots" ,
"golden_boots" ,
"iron_boots" ,
"diamond_boots" ,
"netherite_boots" ,
"leather_leggings" ,
"copper_leggings" ,
"chainmail_leggings" ,
"golden_leggings" ,
"iron_leggings" ,
"diamond_leggings" ,
"netherite_leggings" ,
"leather_chestplate" ,
"copper_chestplate" ,
"chainmail_chestplate" ,
"golden_chestplate" ,
"iron_chestplate" ,
"diamond_chestplate" ,
"netherite_chestplate" ,
"leather_helmet" ,
"copper_helmet" ,
"chainmail_helmet" ,
"golden_helmet" ,
"iron_helmet" ,
"diamond_helmet" ,
"netherite_helmet" ,
"turtle_helmet" ,
"elytra" ,
"shield" ,
"diamond_sword" ,
"stone_sword" ,
"golden_sword" ,
"netherite_sword" ,
"wooden_sword" ,
"iron_sword" ,
"copper_sword" ,
"diamond_axe" ,
"stone_axe" ,
"golden_axe" ,
"netherite_axe" ,
"wooden_axe" ,
"iron_axe" ,
"copper_axe" ,
"diamond_pickaxe" ,
"stone_pickaxe" ,
"golden_pickaxe" ,
"netherite_pickaxe" ,
"wooden_pickaxe" ,
"iron_pickaxe" ,
"copper_pickaxe" ,
"diamond_shovel" ,
"stone_shovel" ,
"golden_shovel" ,
"netherite_shovel" ,
"wooden_shovel" ,
"iron_shovel" ,
"copper_shovel" ,
"diamond_hoe" ,
"stone_hoe" ,
"golden_hoe" ,
"netherite_hoe" ,
"wooden_hoe" ,
"iron_hoe" ,
"copper_hoe" ,
"bow" ,
"crossbow" ,
"trident" ,
"flint_and_steel" ,
"shears" ,
"brush" ,
"fishing_rod" ,
"carrot_on_a_stick" ,
"warped_fungus_on_a_stick" ,
"mace" ,
"diamond_spear" ,
"stone_spear" ,
"golden_spear" ,
"netherite_spear" ,
"wooden_spear" ,
"iron_spear" ,
"copper_spear" ,
"compass" ,
"carved_pumpkin" ,
"player_head" ,
"creeper_head" ,
"zombie_head" ,
"skeleton_skull" ,
"wither_skeleton_skull" ,
"dragon_head" ,
"piglin_head" ] ;
static ENCHANTABLE_WEAPON_TAG_LIST : & [& str ] = & ["diamond_sword" ,
"stone_sword" ,
"golden_sword" ,
"netherite_sword" ,
"wooden_sword" ,
"iron_sword" ,
"copper_sword" ,
"diamond_spear" ,
"stone_spear" ,
"golden_spear" ,
"netherite_spear" ,
"wooden_spear" ,
"iron_spear" ,
"copper_spear" ,
"diamond_axe" ,
"stone_axe" ,
"golden_axe" ,
"netherite_axe" ,
"wooden_axe" ,
"iron_axe" ,
"copper_axe" ,
"mace" ] ;
static EXTENDABLE_MAPS_TAG_LIST : & [& str ] = & ["filled_map" ] ;
static FENCE_GATES_TAG_LIST : & [& str ] = & ["acacia_fence_gate" ,
"birch_fence_gate" ,
"dark_oak_fence_gate" ,
"pale_oak_fence_gate" ,
"jungle_fence_gate" ,
"oak_fence_gate" ,
"spruce_fence_gate" ,
"crimson_fence_gate" ,
"warped_fence_gate" ,
"mangrove_fence_gate" ,
"bamboo_fence_gate" ,
"cherry_fence_gate" ,
"poplar_fence_gate" ] ;
static FENCES_TAG_LIST : & [& str ] = & ["oak_fence" ,
"acacia_fence" ,
"dark_oak_fence" ,
"pale_oak_fence" ,
"spruce_fence" ,
"birch_fence" ,
"jungle_fence" ,
"crimson_fence" ,
"warped_fence" ,
"mangrove_fence" ,
"bamboo_fence" ,
"cherry_fence" ,
"poplar_fence" ,
"nether_brick_fence" ] ;
static FISHES_TAG_LIST : & [& str ] = & ["cod" ,
"cooked_cod" ,
"salmon" ,
"cooked_salmon" ,
"pufferfish" ,
"tropical_fish" ] ;
static FLOWERS_TAG_LIST : & [& str ] = & ["dandelion" ,
"open_eyeblossom" ,
"poppy" ,
"blue_orchid" ,
"allium" ,
"azure_bluet" ,
"red_tulip" ,
"orange_tulip" ,
"white_tulip" ,
"pink_tulip" ,
"oxeye_daisy" ,
"cornflower" ,
"lily_of_the_valley" ,
"wither_rose" ,
"torchflower" ,
"closed_eyeblossom" ,
"golden_dandelion" ,
"sunflower" ,
"lilac" ,
"peony" ,
"rose_bush" ,
"pitcher_plant" ,
"flowering_azalea_leaves" ,
"flowering_azalea" ,
"mangrove_propagule" ,
"cherry_leaves" ,
"pink_petals" ,
"wildflowers" ,
"chorus_flower" ,
"spore_blossom" ,
"cactus_flower" ] ;
static FOOT_ARMOR_TAG_LIST : & [& str ] = & ["leather_boots" ,
"copper_boots" ,
"chainmail_boots" ,
"golden_boots" ,
"iron_boots" ,
"diamond_boots" ,
"netherite_boots" ] ;
static FOX_FOOD_TAG_LIST : & [& str ] = & ["sweet_berries" ,
"glow_berries" ] ;
static FREEZE_IMMUNE_WEARABLES_TAG_LIST : & [& str ] = & ["leather_boots" ,
"leather_leggings" ,
"leather_chestplate" ,
"leather_helmet" ,
"leather_horse_armor" ] ;
static FROG_FOOD_TAG_LIST : & [& str ] = & ["slime_ball" ] ;
static FURNACE_FUEL_BOTTOM_TAKEABLE_TAG_LIST : & [& str ] = & ["water_bucket" ,
"bucket" ] ;
static FURNACE_MINECART_FUEL_TAG_LIST : & [& str ] = & ["coal" ,
"charcoal" ] ;
static GAZE_DISGUISE_EQUIPMENT_TAG_LIST : & [& str ] = & ["carved_pumpkin" ] ;
static GLAZED_TERRACOTTA_TAG_LIST : & [& str ] = & ["white_glazed_terracotta" ,
"orange_glazed_terracotta" ,
"magenta_glazed_terracotta" ,
"light_blue_glazed_terracotta" ,
"yellow_glazed_terracotta" ,
"lime_glazed_terracotta" ,
"pink_glazed_terracotta" ,
"gray_glazed_terracotta" ,
"light_gray_glazed_terracotta" ,
"cyan_glazed_terracotta" ,
"purple_glazed_terracotta" ,
"blue_glazed_terracotta" ,
"brown_glazed_terracotta" ,
"green_glazed_terracotta" ,
"red_glazed_terracotta" ,
"black_glazed_terracotta" ] ;
static GOAT_FOOD_TAG_LIST : & [& str ] = & ["wheat" ] ;
static GOLD_ORES_TAG_LIST : & [& str ] = & ["gold_ore" ,
"nether_gold_ore" ,
"deepslate_gold_ore" ] ;
static GOLD_TOOL_MATERIALS_TAG_LIST : & [& str ] = & ["gold_ingot" ] ;
static GRASS_BLOCKS_TAG_LIST : & [& str ] = & ["grass_block" ,
"podzol" ,
"mycelium" ] ;
static HANGING_SIGNS_TAG_LIST : & [& str ] = & ["oak_hanging_sign" ,
"spruce_hanging_sign" ,
"birch_hanging_sign" ,
"acacia_hanging_sign" ,
"cherry_hanging_sign" ,
"jungle_hanging_sign" ,
"dark_oak_hanging_sign" ,
"pale_oak_hanging_sign" ,
"crimson_hanging_sign" ,
"warped_hanging_sign" ,
"mangrove_hanging_sign" ,
"poplar_hanging_sign" ,
"bamboo_hanging_sign" ] ;
static HAPPY_GHAST_FOOD_TAG_LIST : & [& str ] = & ["snowball" ] ;
static HAPPY_GHAST_TEMPT_ITEMS_TAG_LIST : & [& str ] = & ["snowball" ,
"white_harness" ,
"orange_harness" ,
"magenta_harness" ,
"light_blue_harness" ,
"yellow_harness" ,
"lime_harness" ,
"pink_harness" ,
"gray_harness" ,
"light_gray_harness" ,
"cyan_harness" ,
"purple_harness" ,
"blue_harness" ,
"brown_harness" ,
"green_harness" ,
"red_harness" ,
"black_harness" ] ;
static HARNESSES_TAG_LIST : & [& str ] = & ["white_harness" ,
"orange_harness" ,
"magenta_harness" ,
"light_blue_harness" ,
"yellow_harness" ,
"lime_harness" ,
"pink_harness" ,
"gray_harness" ,
"light_gray_harness" ,
"cyan_harness" ,
"purple_harness" ,
"blue_harness" ,
"brown_harness" ,
"green_harness" ,
"red_harness" ,
"black_harness" ] ;
static HEAD_ARMOR_TAG_LIST : & [& str ] = & ["leather_helmet" ,
"copper_helmet" ,
"chainmail_helmet" ,
"golden_helmet" ,
"iron_helmet" ,
"diamond_helmet" ,
"netherite_helmet" ,
"turtle_helmet" ] ;
static HOES_TAG_LIST : & [& str ] = & ["diamond_hoe" ,
"stone_hoe" ,
"golden_hoe" ,
"netherite_hoe" ,
"wooden_hoe" ,
"iron_hoe" ,
"copper_hoe" ] ;
static HOGLIN_FOOD_TAG_LIST : & [& str ] = & ["crimson_fungus" ] ;
static HORSE_FOOD_TAG_LIST : & [& str ] = & ["wheat" ,
"sugar" ,
"hay_block" ,
"apple" ,
"carrot" ,
"golden_carrot" ,
"golden_apple" ,
"enchanted_golden_apple" ] ;
static HORSE_TEMPT_ITEMS_TAG_LIST : & [& str ] = & ["golden_carrot" ,
"golden_apple" ,
"enchanted_golden_apple" ] ;
static IGNORED_BY_PIGLIN_BABIES_TAG_LIST : & [& str ] = & ["leather" ] ;
static IRON_ORES_TAG_LIST : & [& str ] = & ["iron_ore" ,
"deepslate_iron_ore" ] ;
static IRON_TOOL_MATERIALS_TAG_LIST : & [& str ] = & ["iron_ingot" ] ;
static JUNGLE_LOGS_TAG_LIST : & [& str ] = & ["jungle_log" ,
"jungle_wood" ,
"stripped_jungle_log" ,
"stripped_jungle_wood" ] ;
static LANTERNS_TAG_LIST : & [& str ] = & ["lantern" ,
"soul_lantern" ,
"copper_lantern" ,
"exposed_copper_lantern" ,
"weathered_copper_lantern" ,
"oxidized_copper_lantern" ,
"waxed_copper_lantern" ,
"waxed_exposed_copper_lantern" ,
"waxed_weathered_copper_lantern" ,
"waxed_oxidized_copper_lantern" ] ;
static LAPIS_ORES_TAG_LIST : & [& str ] = & ["lapis_ore" ,
"deepslate_lapis_ore" ] ;
static LEAVES_TAG_LIST : & [& str ] = & ["jungle_leaves" ,
"oak_leaves" ,
"spruce_leaves" ,
"pale_oak_leaves" ,
"dark_oak_leaves" ,
"acacia_leaves" ,
"birch_leaves" ,
"azalea_leaves" ,
"flowering_azalea_leaves" ,
"mangrove_leaves" ,
"cherry_leaves" ,
"red_poplar_leaves" ,
"orange_poplar_leaves" ,
"yellow_poplar_leaves" ] ;
static LECTERN_BOOKS_TAG_LIST : & [& str ] = & ["written_book" ,
"writable_book" ] ;
static LEG_ARMOR_TAG_LIST : & [& str ] = & ["leather_leggings" ,
"copper_leggings" ,
"chainmail_leggings" ,
"golden_leggings" ,
"iron_leggings" ,
"diamond_leggings" ,
"netherite_leggings" ] ;
static LIGHTNING_RODS_TAG_LIST : & [& str ] = & ["lightning_rod" ,
"exposed_lightning_rod" ,
"weathered_lightning_rod" ,
"oxidized_lightning_rod" ,
"waxed_lightning_rod" ,
"waxed_exposed_lightning_rod" ,
"waxed_weathered_lightning_rod" ,
"waxed_oxidized_lightning_rod" ] ;
static LLAMA_FOOD_TAG_LIST : & [& str ] = & ["wheat" ,
"hay_block" ] ;
static LLAMA_TEMPT_ITEMS_TAG_LIST : & [& str ] = & ["hay_block" ] ;
static LOGS_TAG_LIST : & [& str ] = & ["dark_oak_log" ,
"dark_oak_wood" ,
"stripped_dark_oak_log" ,
"stripped_dark_oak_wood" ,
"pale_oak_log" ,
"pale_oak_wood" ,
"stripped_pale_oak_log" ,
"stripped_pale_oak_wood" ,
"oak_log" ,
"oak_wood" ,
"stripped_oak_log" ,
"stripped_oak_wood" ,
"acacia_log" ,
"acacia_wood" ,
"stripped_acacia_log" ,
"stripped_acacia_wood" ,
"birch_log" ,
"birch_wood" ,
"stripped_birch_log" ,
"stripped_birch_wood" ,
"jungle_log" ,
"jungle_wood" ,
"stripped_jungle_log" ,
"stripped_jungle_wood" ,
"spruce_log" ,
"spruce_wood" ,
"stripped_spruce_log" ,
"stripped_spruce_wood" ,
"mangrove_log" ,
"mangrove_wood" ,
"stripped_mangrove_log" ,
"stripped_mangrove_wood" ,
"cherry_log" ,
"cherry_wood" ,
"stripped_cherry_log" ,
"stripped_cherry_wood" ,
"poplar_log" ,
"poplar_wood" ,
"stripped_poplar_log" ,
"stripped_poplar_wood" ,
"crimson_stem" ,
"stripped_crimson_stem" ,
"crimson_hyphae" ,
"stripped_crimson_hyphae" ,
"warped_stem" ,
"stripped_warped_stem" ,
"warped_hyphae" ,
"stripped_warped_hyphae" ] ;
static LOGS_THAT_BURN_TAG_LIST : & [& str ] = & ["dark_oak_log" ,
"dark_oak_wood" ,
"stripped_dark_oak_log" ,
"stripped_dark_oak_wood" ,
"pale_oak_log" ,
"pale_oak_wood" ,
"stripped_pale_oak_log" ,
"stripped_pale_oak_wood" ,
"oak_log" ,
"oak_wood" ,
"stripped_oak_log" ,
"stripped_oak_wood" ,
"acacia_log" ,
"acacia_wood" ,
"stripped_acacia_log" ,
"stripped_acacia_wood" ,
"birch_log" ,
"birch_wood" ,
"stripped_birch_log" ,
"stripped_birch_wood" ,
"jungle_log" ,
"jungle_wood" ,
"stripped_jungle_log" ,
"stripped_jungle_wood" ,
"spruce_log" ,
"spruce_wood" ,
"stripped_spruce_log" ,
"stripped_spruce_wood" ,
"mangrove_log" ,
"mangrove_wood" ,
"stripped_mangrove_log" ,
"stripped_mangrove_wood" ,
"cherry_log" ,
"cherry_wood" ,
"stripped_cherry_log" ,
"stripped_cherry_wood" ,
"poplar_log" ,
"poplar_wood" ,
"stripped_poplar_log" ,
"stripped_poplar_wood" ] ;
static LOOM_DYES_TAG_LIST : & [& str ] = & ["white_dye" ,
"orange_dye" ,
"magenta_dye" ,
"light_blue_dye" ,
"yellow_dye" ,
"lime_dye" ,
"pink_dye" ,
"gray_dye" ,
"light_gray_dye" ,
"cyan_dye" ,
"purple_dye" ,
"blue_dye" ,
"brown_dye" ,
"green_dye" ,
"red_dye" ,
"black_dye" ] ;
static LOOM_PATTERNS_TAG_LIST : & [& str ] = & ["flower_banner_pattern" ,
"creeper_banner_pattern" ,
"skull_banner_pattern" ,
"mojang_banner_pattern" ,
"globe_banner_pattern" ,
"piglin_banner_pattern" ,
"flow_banner_pattern" ,
"guster_banner_pattern" ,
"field_masoned_banner_pattern" ,
"bordure_indented_banner_pattern" ] ;
static MANGROVE_LOGS_TAG_LIST : & [& str ] = & ["mangrove_log" ,
"mangrove_wood" ,
"stripped_mangrove_log" ,
"stripped_mangrove_wood" ] ;
static MAP_INVISIBILITY_EQUIPMENT_TAG_LIST : & [& str ] = & ["carved_pumpkin" ] ;
static MEAT_TAG_LIST : & [& str ] = & ["beef" ,
"chicken" ,
"cooked_beef" ,
"cooked_chicken" ,
"cooked_mutton" ,
"cooked_porkchop" ,
"cooked_rabbit" ,
"mutton" ,
"porkchop" ,
"rabbit" ,
"rotten_flesh" ] ;
static METAL_NUGGETS_TAG_LIST : & [& str ] = & ["copper_nugget" ,
"iron_nugget" ,
"gold_nugget" ] ;
static MOSS_BLOCKS_TAG_LIST : & [& str ] = & ["moss_block" ,
"pale_moss_block" ] ;
static MUD_TAG_LIST : & [& str ] = & ["mud" ,
"muddy_mangrove_roots" ] ;
static MUSHROOMS_TAG_LIST : & [& str ] = & ["brown_mushroom" ,
"red_mushroom" ,
"shelf_mushroom" ] ;
static NAUTILUS_BUCKET_FOOD_TAG_LIST : & [& str ] = & ["pufferfish_bucket" ,
"cod_bucket" ,
"salmon_bucket" ,
"tropical_fish_bucket" ] ;
static NAUTILUS_FOOD_TAG_LIST : & [& str ] = & ["cod" ,
"cooked_cod" ,
"salmon" ,
"cooked_salmon" ,
"pufferfish" ,
"tropical_fish" ,
"pufferfish_bucket" ,
"cod_bucket" ,
"salmon_bucket" ,
"tropical_fish_bucket" ] ;
static NAUTILUS_TAMING_ITEMS_TAG_LIST : & [& str ] = & ["pufferfish_bucket" ,
"pufferfish" ] ;
static NETHERITE_TOOL_MATERIALS_TAG_LIST : & [& str ] = & ["netherite_ingot" ] ;
static NON_FLAMMABLE_WOOD_TAG_LIST : & [& str ] = & ["warped_stem" ,
"stripped_warped_stem" ,
"warped_hyphae" ,
"stripped_warped_hyphae" ,
"crimson_stem" ,
"stripped_crimson_stem" ,
"crimson_hyphae" ,
"stripped_crimson_hyphae" ,
"crimson_planks" ,
"warped_planks" ,
"crimson_slab" ,
"warped_slab" ,
"crimson_pressure_plate" ,
"warped_pressure_plate" ,
"crimson_fence" ,
"warped_fence" ,
"crimson_trapdoor" ,
"warped_trapdoor" ,
"crimson_fence_gate" ,
"warped_fence_gate" ,
"crimson_stairs" ,
"warped_stairs" ,
"crimson_button" ,
"warped_button" ,
"crimson_door" ,
"warped_door" ,
"crimson_sign" ,
"warped_sign" ,
"warped_hanging_sign" ,
"crimson_hanging_sign" ,
"warped_shelf" ,
"crimson_shelf" ] ;
static NOTEBLOCK_TOP_INSTRUMENTS_TAG_LIST : & [& str ] = & ["zombie_head" ,
"skeleton_skull" ,
"creeper_head" ,
"dragon_head" ,
"wither_skeleton_skull" ,
"piglin_head" ,
"player_head" ] ;
static OAK_LOGS_TAG_LIST : & [& str ] = & ["oak_log" ,
"oak_wood" ,
"stripped_oak_log" ,
"stripped_oak_wood" ] ;
static OCELOT_FOOD_TAG_LIST : & [& str ] = & ["cod" ,
"salmon" ] ;
static ORES_TAG_LIST : & [& str ] = & ["copper_ore" ,
"deepslate_copper_ore" ,
"gold_ore" ,
"nether_gold_ore" ,
"deepslate_gold_ore" ,
"iron_ore" ,
"deepslate_iron_ore" ,
"coal_ore" ,
"deepslate_coal_ore" ,
"diamond_ore" ,
"deepslate_diamond_ore" ,
"emerald_ore" ,
"deepslate_emerald_ore" ,
"lapis_ore" ,
"deepslate_lapis_ore" ,
"redstone_ore" ,
"deepslate_redstone_ore" ,
"nether_quartz_ore" ] ;
static PALE_OAK_LOGS_TAG_LIST : & [& str ] = & ["pale_oak_log" ,
"pale_oak_wood" ,
"stripped_pale_oak_log" ,
"stripped_pale_oak_wood" ] ;
static PANDA_EATS_FROM_GROUND_TAG_LIST : & [& str ] = & ["bamboo" ,
"cake" ] ;
static PANDA_FOOD_TAG_LIST : & [& str ] = & ["bamboo" ] ;
static PARROT_FOOD_TAG_LIST : & [& str ] = & ["wheat_seeds" ,
"melon_seeds" ,
"pumpkin_seeds" ,
"beetroot_seeds" ,
"torchflower_seeds" ,
"pitcher_pod" ] ;
static PARROT_POISONOUS_FOOD_TAG_LIST : & [& str ] = & ["cookie" ] ;
static PICKAXES_TAG_LIST : & [& str ] = & ["diamond_pickaxe" ,
"stone_pickaxe" ,
"golden_pickaxe" ,
"netherite_pickaxe" ,
"wooden_pickaxe" ,
"iron_pickaxe" ,
"copper_pickaxe" ] ;
static PIG_FOOD_TAG_LIST : & [& str ] = & ["carrot" ,
"potato" ,
"beetroot" ] ;
static PIGLIN_FOOD_TAG_LIST : & [& str ] = & ["porkchop" ,
"cooked_porkchop" ] ;
static PIGLIN_LOVED_TAG_LIST : & [& str ] = & ["gold_ore" ,
"nether_gold_ore" ,
"deepslate_gold_ore" ,
"gold_block" ,
"gilded_blackstone" ,
"light_weighted_pressure_plate" ,
"gold_ingot" ,
"bell" ,
"clock" ,
"golden_carrot" ,
"glistering_melon_slice" ,
"golden_apple" ,
"enchanted_golden_apple" ,
"golden_helmet" ,
"golden_chestplate" ,
"golden_leggings" ,
"golden_boots" ,
"golden_horse_armor" ,
"golden_nautilus_armor" ,
"golden_sword" ,
"golden_spear" ,
"golden_pickaxe" ,
"golden_shovel" ,
"golden_axe" ,
"golden_hoe" ,
"raw_gold" ,
"raw_gold_block" ,
"golden_dandelion" ] ;
static PIGLIN_PREFERRED_WEAPONS_TAG_LIST : & [& str ] = & ["crossbow" ,
"golden_spear" ] ;
static PIGLIN_REPELLENTS_TAG_LIST : & [& str ] = & ["soul_torch" ,
"soul_lantern" ,
"soul_campfire" ] ;
static PIGLIN_SAFE_ARMOR_TAG_LIST : & [& str ] = & ["golden_helmet" ,
"golden_chestplate" ,
"golden_leggings" ,
"golden_boots" ] ;
static PILLAGER_PREFERRED_WEAPONS_TAG_LIST : & [& str ] = & ["crossbow" ] ;
static PLANKS_TAG_LIST : & [& str ] = & ["oak_planks" ,
"spruce_planks" ,
"birch_planks" ,
"jungle_planks" ,
"acacia_planks" ,
"dark_oak_planks" ,
"pale_oak_planks" ,
"crimson_planks" ,
"warped_planks" ,
"mangrove_planks" ,
"bamboo_planks" ,
"cherry_planks" ,
"poplar_planks" ] ;
static POPLAR_LOGS_TAG_LIST : & [& str ] = & ["poplar_log" ,
"poplar_wood" ,
"stripped_poplar_log" ,
"stripped_poplar_wood" ] ;
static RABBIT_FOOD_TAG_LIST : & [& str ] = & ["carrot" ,
"golden_carrot" ,
"dandelion" ] ;
static RAILS_TAG_LIST : & [& str ] = & ["rail" ,
"powered_rail" ,
"detector_rail" ,
"activator_rail" ] ;
static REDSTONE_ORES_TAG_LIST : & [& str ] = & ["redstone_ore" ,
"deepslate_redstone_ore" ] ;
static REPAIRS_CHAIN_ARMOR_TAG_LIST : & [& str ] = & ["iron_ingot" ] ;
static REPAIRS_COPPER_ARMOR_TAG_LIST : & [& str ] = & ["copper_ingot" ] ;
static REPAIRS_DIAMOND_ARMOR_TAG_LIST : & [& str ] = & ["diamond" ] ;
static REPAIRS_GOLD_ARMOR_TAG_LIST : & [& str ] = & ["gold_ingot" ] ;
static REPAIRS_IRON_ARMOR_TAG_LIST : & [& str ] = & ["iron_ingot" ] ;
static REPAIRS_LEATHER_ARMOR_TAG_LIST : & [& str ] = & ["leather" ] ;
static REPAIRS_NETHERITE_ARMOR_TAG_LIST : & [& str ] = & ["netherite_ingot" ] ;
static REPAIRS_TURTLE_HELMET_TAG_LIST : & [& str ] = & ["turtle_scute" ] ;
static REPAIRS_WOLF_ARMOR_TAG_LIST : & [& str ] = & ["armadillo_scute" ] ;
static SAND_TAG_LIST : & [& str ] = & ["sand" ,
"red_sand" ,
"suspicious_sand" ] ;
static SAPLINGS_TAG_LIST : & [& str ] = & ["oak_sapling" ,
"spruce_sapling" ,
"birch_sapling" ,
"jungle_sapling" ,
"acacia_sapling" ,
"dark_oak_sapling" ,
"pale_oak_sapling" ,
"azalea" ,
"flowering_azalea" ,
"mangrove_propagule" ,
"cherry_sapling" ,
"poplar_sapling" ] ;
static SHEARABLE_FROM_COPPER_GOLEM_TAG_LIST : & [& str ] = & ["poppy" ] ;
static SHEEP_FOOD_TAG_LIST : & [& str ] = & ["wheat" ] ;
static SHOVELS_TAG_LIST : & [& str ] = & ["diamond_shovel" ,
"stone_shovel" ,
"golden_shovel" ,
"netherite_shovel" ,
"wooden_shovel" ,
"iron_shovel" ,
"copper_shovel" ] ;
static SHULKER_BOXES_TAG_LIST : & [& str ] = & ["shulker_box" ,
"white_shulker_box" ,
"orange_shulker_box" ,
"magenta_shulker_box" ,
"light_blue_shulker_box" ,
"yellow_shulker_box" ,
"lime_shulker_box" ,
"pink_shulker_box" ,
"gray_shulker_box" ,
"light_gray_shulker_box" ,
"cyan_shulker_box" ,
"purple_shulker_box" ,
"blue_shulker_box" ,
"brown_shulker_box" ,
"green_shulker_box" ,
"red_shulker_box" ,
"black_shulker_box" ] ;
static SIGNS_TAG_LIST : & [& str ] = & ["oak_sign" ,
"spruce_sign" ,
"birch_sign" ,
"acacia_sign" ,
"jungle_sign" ,
"dark_oak_sign" ,
"pale_oak_sign" ,
"crimson_sign" ,
"warped_sign" ,
"mangrove_sign" ,
"poplar_sign" ,
"bamboo_sign" ,
"cherry_sign" ] ;
static SKELETON_PREFERRED_WEAPONS_TAG_LIST : & [& str ] = & ["bow" ] ;
static SKULLS_TAG_LIST : & [& str ] = & ["player_head" ,
"creeper_head" ,
"zombie_head" ,
"skeleton_skull" ,
"wither_skeleton_skull" ,
"dragon_head" ,
"piglin_head" ] ;
static SLABS_TAG_LIST : & [& str ] = & ["oak_slab" ,
"spruce_slab" ,
"birch_slab" ,
"jungle_slab" ,
"acacia_slab" ,
"dark_oak_slab" ,
"pale_oak_slab" ,
"crimson_slab" ,
"warped_slab" ,
"mangrove_slab" ,
"bamboo_slab" ,
"cherry_slab" ,
"poplar_slab" ,
"stone_slab" ,
"smooth_stone_slab" ,
"stone_brick_slab" ,
"sandstone_slab" ,
"cobblestone_slab" ,
"brick_slab" ,
"nether_brick_slab" ,
"quartz_slab" ,
"red_sandstone_slab" ,
"prismarine_slab" ,
"prismarine_brick_slab" ,
"dark_prismarine_slab" ,
"purpur_slab" ,
"end_stone_brick_slab" ,
"petrified_oak_slab" ,
"cut_sandstone_slab" ,
"smooth_sandstone_slab" ,
"cut_red_sandstone_slab" ,
"smooth_red_sandstone_slab" ,
"smooth_quartz_slab" ,
"mossy_cobblestone_slab" ,
"mossy_stone_brick_slab" ,
"granite_slab" ,
"polished_granite_slab" ,
"diorite_slab" ,
"polished_diorite_slab" ,
"andesite_slab" ,
"polished_andesite_slab" ,
"red_nether_brick_slab" ,
"blackstone_slab" ,
"polished_blackstone_slab" ,
"polished_blackstone_brick_slab" ,
"cut_copper_slab" ,
"exposed_cut_copper_slab" ,
"weathered_cut_copper_slab" ,
"oxidized_cut_copper_slab" ,
"waxed_cut_copper_slab" ,
"waxed_exposed_cut_copper_slab" ,
"waxed_weathered_cut_copper_slab" ,
"waxed_oxidized_cut_copper_slab" ,
"cobbled_deepslate_slab" ,
"polished_deepslate_slab" ,
"deepslate_brick_slab" ,
"deepslate_tile_slab" ,
"mud_brick_slab" ,
"bamboo_mosaic_slab" ,
"tuff_slab" ,
"polished_tuff_slab" ,
"tuff_brick_slab" ,
"resin_brick_slab" ,
"cinnabar_slab" ,
"polished_cinnabar_slab" ,
"cinnabar_brick_slab" ,
"sulfur_slab" ,
"polished_sulfur_slab" ,
"sulfur_brick_slab" ,
"white_wool_slab" ,
"orange_wool_slab" ,
"magenta_wool_slab" ,
"light_blue_wool_slab" ,
"yellow_wool_slab" ,
"lime_wool_slab" ,
"pink_wool_slab" ,
"gray_wool_slab" ,
"light_gray_wool_slab" ,
"cyan_wool_slab" ,
"purple_wool_slab" ,
"blue_wool_slab" ,
"brown_wool_slab" ,
"green_wool_slab" ,
"red_wool_slab" ,
"black_wool_slab" ,
"white_concrete_slab" ,
"orange_concrete_slab" ,
"magenta_concrete_slab" ,
"light_blue_concrete_slab" ,
"yellow_concrete_slab" ,
"lime_concrete_slab" ,
"pink_concrete_slab" ,
"gray_concrete_slab" ,
"light_gray_concrete_slab" ,
"cyan_concrete_slab" ,
"purple_concrete_slab" ,
"blue_concrete_slab" ,
"brown_concrete_slab" ,
"green_concrete_slab" ,
"red_concrete_slab" ,
"black_concrete_slab" ] ;
static SMALL_FLOWERS_TAG_LIST : & [& str ] = & ["dandelion" ,
"open_eyeblossom" ,
"poppy" ,
"blue_orchid" ,
"allium" ,
"azure_bluet" ,
"red_tulip" ,
"orange_tulip" ,
"white_tulip" ,
"pink_tulip" ,
"oxeye_daisy" ,
"cornflower" ,
"lily_of_the_valley" ,
"wither_rose" ,
"torchflower" ,
"closed_eyeblossom" ,
"golden_dandelion" ] ;
static SMELTS_TO_GLASS_TAG_LIST : & [& str ] = & ["sand" ,
"red_sand" ] ;
static SNIFFER_FOOD_TAG_LIST : & [& str ] = & ["torchflower_seeds" ] ;
static SOUL_FIRE_BASE_BLOCKS_TAG_LIST : & [& str ] = & ["soul_sand" ,
"soul_soil" ] ;
static SPEARS_TAG_LIST : & [& str ] = & ["diamond_spear" ,
"stone_spear" ,
"golden_spear" ,
"netherite_spear" ,
"wooden_spear" ,
"iron_spear" ,
"copper_spear" ] ;
static SPRUCE_LOGS_TAG_LIST : & [& str ] = & ["spruce_log" ,
"spruce_wood" ,
"stripped_spruce_log" ,
"stripped_spruce_wood" ] ;
static STAIRS_TAG_LIST : & [& str ] = & ["oak_stairs" ,
"spruce_stairs" ,
"birch_stairs" ,
"jungle_stairs" ,
"acacia_stairs" ,
"dark_oak_stairs" ,
"pale_oak_stairs" ,
"crimson_stairs" ,
"warped_stairs" ,
"mangrove_stairs" ,
"bamboo_stairs" ,
"cherry_stairs" ,
"poplar_stairs" ,
"cobblestone_stairs" ,
"sandstone_stairs" ,
"brick_stairs" ,
"stone_brick_stairs" ,
"nether_brick_stairs" ,
"quartz_stairs" ,
"red_sandstone_stairs" ,
"prismarine_stairs" ,
"prismarine_brick_stairs" ,
"dark_prismarine_stairs" ,
"purpur_stairs" ,
"end_stone_brick_stairs" ,
"stone_stairs" ,
"smooth_sandstone_stairs" ,
"smooth_red_sandstone_stairs" ,
"smooth_quartz_stairs" ,
"mossy_cobblestone_stairs" ,
"mossy_stone_brick_stairs" ,
"granite_stairs" ,
"polished_granite_stairs" ,
"diorite_stairs" ,
"polished_diorite_stairs" ,
"andesite_stairs" ,
"polished_andesite_stairs" ,
"red_nether_brick_stairs" ,
"blackstone_stairs" ,
"polished_blackstone_stairs" ,
"polished_blackstone_brick_stairs" ,
"cut_copper_stairs" ,
"exposed_cut_copper_stairs" ,
"weathered_cut_copper_stairs" ,
"oxidized_cut_copper_stairs" ,
"waxed_cut_copper_stairs" ,
"waxed_exposed_cut_copper_stairs" ,
"waxed_weathered_cut_copper_stairs" ,
"waxed_oxidized_cut_copper_stairs" ,
"cobbled_deepslate_stairs" ,
"polished_deepslate_stairs" ,
"deepslate_brick_stairs" ,
"deepslate_tile_stairs" ,
"mud_brick_stairs" ,
"bamboo_mosaic_stairs" ,
"tuff_stairs" ,
"polished_tuff_stairs" ,
"tuff_brick_stairs" ,
"resin_brick_stairs" ,
"cinnabar_stairs" ,
"polished_cinnabar_stairs" ,
"cinnabar_brick_stairs" ,
"sulfur_stairs" ,
"polished_sulfur_stairs" ,
"sulfur_brick_stairs" ,
"white_wool_stairs" ,
"orange_wool_stairs" ,
"magenta_wool_stairs" ,
"light_blue_wool_stairs" ,
"yellow_wool_stairs" ,
"lime_wool_stairs" ,
"pink_wool_stairs" ,
"gray_wool_stairs" ,
"light_gray_wool_stairs" ,
"cyan_wool_stairs" ,
"purple_wool_stairs" ,
"blue_wool_stairs" ,
"brown_wool_stairs" ,
"green_wool_stairs" ,
"red_wool_stairs" ,
"black_wool_stairs" ,
"white_concrete_stairs" ,
"orange_concrete_stairs" ,
"magenta_concrete_stairs" ,
"light_blue_concrete_stairs" ,
"yellow_concrete_stairs" ,
"lime_concrete_stairs" ,
"pink_concrete_stairs" ,
"gray_concrete_stairs" ,
"light_gray_concrete_stairs" ,
"cyan_concrete_stairs" ,
"purple_concrete_stairs" ,
"blue_concrete_stairs" ,
"brown_concrete_stairs" ,
"green_concrete_stairs" ,
"red_concrete_stairs" ,
"black_concrete_stairs" ] ;
static STONE_BRICKS_TAG_LIST : & [& str ] = & ["stone_bricks" ,
"mossy_stone_bricks" ,
"cracked_stone_bricks" ,
"chiseled_stone_bricks" ] ;
static STONE_BUTTONS_TAG_LIST : & [& str ] = & ["stone_button" ,
"polished_blackstone_button" ] ;
static STONE_CRAFTING_MATERIALS_TAG_LIST : & [& str ] = & ["cobblestone" ,
"blackstone" ,
"cobbled_deepslate" ] ;
static STONE_TOOL_MATERIALS_TAG_LIST : & [& str ] = & ["cobblestone" ,
"blackstone" ,
"cobbled_deepslate" ] ;
static STRIDER_FOOD_TAG_LIST : & [& str ] = & ["warped_fungus" ] ;
static STRIDER_TEMPT_ITEMS_TAG_LIST : & [& str ] = & ["warped_fungus" ,
"warped_fungus_on_a_stick" ] ;
static SULFUR_CUBE_ARCHETYPE_BOUNCY_TAG_LIST : & [& str ] = & ["oak_planks" ,
"spruce_planks" ,
"birch_planks" ,
"jungle_planks" ,
"acacia_planks" ,
"dark_oak_planks" ,
"pale_oak_planks" ,
"crimson_planks" ,
"warped_planks" ,
"mangrove_planks" ,
"bamboo_planks" ,
"cherry_planks" ,
"poplar_planks" ,
"bamboo_mosaic" ,
"dark_oak_log" ,
"dark_oak_wood" ,
"stripped_dark_oak_log" ,
"stripped_dark_oak_wood" ,
"pale_oak_log" ,
"pale_oak_wood" ,
"stripped_pale_oak_log" ,
"stripped_pale_oak_wood" ,
"oak_log" ,
"oak_wood" ,
"stripped_oak_log" ,
"stripped_oak_wood" ,
"acacia_log" ,
"acacia_wood" ,
"stripped_acacia_log" ,
"stripped_acacia_wood" ,
"birch_log" ,
"birch_wood" ,
"stripped_birch_log" ,
"stripped_birch_wood" ,
"jungle_log" ,
"jungle_wood" ,
"stripped_jungle_log" ,
"stripped_jungle_wood" ,
"spruce_log" ,
"spruce_wood" ,
"stripped_spruce_log" ,
"stripped_spruce_wood" ,
"mangrove_log" ,
"mangrove_wood" ,
"stripped_mangrove_log" ,
"stripped_mangrove_wood" ,
"cherry_log" ,
"cherry_wood" ,
"stripped_cherry_log" ,
"stripped_cherry_wood" ,
"poplar_log" ,
"poplar_wood" ,
"stripped_poplar_log" ,
"stripped_poplar_wood" ,
"crimson_stem" ,
"stripped_crimson_stem" ,
"crimson_hyphae" ,
"stripped_crimson_hyphae" ,
"warped_stem" ,
"stripped_warped_stem" ,
"warped_hyphae" ,
"stripped_warped_hyphae" ,
"bamboo_block" ,
"stripped_bamboo_block" ] ;
static SULFUR_CUBE_ARCHETYPE_EXPLOSIVE_TAG_LIST : & [& str ] = & ["tnt" ] ;
static SULFUR_CUBE_ARCHETYPE_FAST_FLAT_TAG_LIST : & [& str ] = & ["tube_coral_block" ,
"brain_coral_block" ,
"bubble_coral_block" ,
"fire_coral_block" ,
"horn_coral_block" ,
"dead_tube_coral_block" ,
"dead_brain_coral_block" ,
"dead_bubble_coral_block" ,
"dead_fire_coral_block" ,
"dead_horn_coral_block" ,
"sponge" ,
"wet_sponge" ,
"dried_kelp_block" ,
"moss_block" ,
"pale_moss_block" ,
"resin_block" ,
"resin_bricks" ,
"chiseled_resin_bricks" ,
"melon" ,
"hay_block" ,
"pumpkin" ,
"carved_pumpkin" ,
"jack_o_lantern" ,
"ochre_froglight" ,
"pearlescent_froglight" ,
"verdant_froglight" ] ;
static SULFUR_CUBE_ARCHETYPE_FAST_SLIDING_TAG_LIST : & [& str ] = & ["blue_ice" ,
"packed_ice" ,
"snow_block" ] ;
static SULFUR_CUBE_ARCHETYPE_HIGH_RESISTANCE_TAG_LIST : & [& str ] = & ["soul_sand" ,
"soul_soil" ] ;
static SULFUR_CUBE_ARCHETYPE_HOT_TAG_LIST : & [& str ] = & ["magma_block" ] ;
static SULFUR_CUBE_ARCHETYPE_LIGHT_TAG_LIST : & [& str ] = & ["white_wool" ,
"orange_wool" ,
"magenta_wool" ,
"light_blue_wool" ,
"yellow_wool" ,
"lime_wool" ,
"pink_wool" ,
"gray_wool" ,
"light_gray_wool" ,
"cyan_wool" ,
"purple_wool" ,
"blue_wool" ,
"brown_wool" ,
"green_wool" ,
"red_wool" ,
"black_wool" ] ;
static SULFUR_CUBE_ARCHETYPE_REGULAR_TAG_LIST : & [& str ] = & ["white_concrete_powder" ,
"orange_concrete_powder" ,
"magenta_concrete_powder" ,
"light_blue_concrete_powder" ,
"yellow_concrete_powder" ,
"lime_concrete_powder" ,
"pink_concrete_powder" ,
"gray_concrete_powder" ,
"light_gray_concrete_powder" ,
"cyan_concrete_powder" ,
"purple_concrete_powder" ,
"blue_concrete_powder" ,
"brown_concrete_powder" ,
"green_concrete_powder" ,
"red_concrete_powder" ,
"black_concrete_powder" ,
"mud" ,
"muddy_mangrove_roots" ,
"packed_mud" ,
"coal_block" ,
"dirt" ,
"coarse_dirt" ,
"rooted_dirt" ,
"podzol" ,
"grass_block" ,
"clay" ,
"bone_block" ] ;
static SULFUR_CUBE_ARCHETYPE_SLOW_BOUNCY_TAG_LIST : & [& str ] = & ["amethyst_block" ,
"andesite" ,
"basalt" ,
"blackstone" ,
"bricks" ,
"calcite" ,
"chiseled_cinnabar" ,
"chiseled_deepslate" ,
"chiseled_nether_bricks" ,
"chiseled_polished_blackstone" ,
"chiseled_quartz_block" ,
"chiseled_red_sandstone" ,
"chiseled_sandstone" ,
"chiseled_stone_bricks" ,
"chiseled_sulfur" ,
"chiseled_tuff" ,
"chiseled_tuff_bricks" ,
"cinnabar" ,
"cinnabar_bricks" ,
"cobbled_deepslate" ,
"cobblestone" ,
"cracked_deepslate_bricks" ,
"cracked_deepslate_tiles" ,
"cracked_nether_bricks" ,
"cracked_polished_blackstone_bricks" ,
"cracked_stone_bricks" ,
"crimson_nylium" ,
"crying_obsidian" ,
"cut_red_sandstone" ,
"cut_sandstone" ,
"dark_prismarine" ,
"deepslate" ,
"deepslate_bricks" ,
"deepslate_tiles" ,
"diamond_block" ,
"diorite" ,
"dripstone_block" ,
"emerald_block" ,
"end_stone" ,
"end_stone_bricks" ,
"gilded_blackstone" ,
"glowstone" ,
"granite" ,
"lapis_block" ,
"mossy_cobblestone" ,
"mossy_stone_bricks" ,
"mud_bricks" ,
"nether_bricks" ,
"netherrack" ,
"observer" ,
"obsidian" ,
"polished_andesite" ,
"polished_basalt" ,
"polished_blackstone" ,
"polished_blackstone_bricks" ,
"polished_cinnabar" ,
"polished_deepslate" ,
"polished_diorite" ,
"polished_granite" ,
"polished_sulfur" ,
"polished_tuff" ,
"prismarine" ,
"prismarine_bricks" ,
"purpur_block" ,
"purpur_pillar" ,
"quartz_block" ,
"quartz_bricks" ,
"nether_quartz_ore" ,
"quartz_pillar" ,
"red_nether_bricks" ,
"red_sandstone" ,
"redstone_lamp" ,
"sandstone" ,
"sea_lantern" ,
"smooth_basalt" ,
"smooth_quartz" ,
"smooth_red_sandstone" ,
"smooth_sandstone" ,
"smooth_stone" ,
"stone" ,
"stone_bricks" ,
"sulfur" ,
"sulfur_bricks" ,
"tuff" ,
"tuff_bricks" ,
"warped_nylium" ,
"white_concrete" ,
"orange_concrete" ,
"magenta_concrete" ,
"light_blue_concrete" ,
"yellow_concrete" ,
"lime_concrete" ,
"pink_concrete" ,
"gray_concrete" ,
"light_gray_concrete" ,
"cyan_concrete" ,
"purple_concrete" ,
"blue_concrete" ,
"brown_concrete" ,
"green_concrete" ,
"red_concrete" ,
"black_concrete" ,
"coal_ore" ,
"deepslate_coal_ore" ,
"lapis_ore" ,
"deepslate_lapis_ore" ,
"redstone_ore" ,
"deepslate_redstone_ore" ,
"diamond_ore" ,
"deepslate_diamond_ore" ,
"emerald_ore" ,
"deepslate_emerald_ore" ,
"terracotta" ,
"white_terracotta" ,
"orange_terracotta" ,
"magenta_terracotta" ,
"light_blue_terracotta" ,
"yellow_terracotta" ,
"lime_terracotta" ,
"pink_terracotta" ,
"gray_terracotta" ,
"light_gray_terracotta" ,
"cyan_terracotta" ,
"purple_terracotta" ,
"blue_terracotta" ,
"brown_terracotta" ,
"green_terracotta" ,
"red_terracotta" ,
"black_terracotta" ,
"white_glazed_terracotta" ,
"orange_glazed_terracotta" ,
"magenta_glazed_terracotta" ,
"light_blue_glazed_terracotta" ,
"yellow_glazed_terracotta" ,
"lime_glazed_terracotta" ,
"pink_glazed_terracotta" ,
"gray_glazed_terracotta" ,
"light_gray_glazed_terracotta" ,
"cyan_glazed_terracotta" ,
"purple_glazed_terracotta" ,
"blue_glazed_terracotta" ,
"brown_glazed_terracotta" ,
"green_glazed_terracotta" ,
"red_glazed_terracotta" ,
"black_glazed_terracotta" ] ;
static SULFUR_CUBE_ARCHETYPE_SLOW_FLAT_TAG_LIST : & [& str ] = & ["iron_block" ,
"gold_block" ,
"raw_copper_block" ,
"raw_gold_block" ,
"raw_iron_block" ,
"gold_ore" ,
"nether_gold_ore" ,
"deepslate_gold_ore" ,
"iron_ore" ,
"deepslate_iron_ore" ,
"copper_ore" ,
"deepslate_copper_ore" ,
"netherite_block" ,
"ancient_debris" ,
"copper_block" ,
"exposed_copper" ,
"weathered_copper" ,
"oxidized_copper" ,
"waxed_copper_block" ,
"waxed_exposed_copper" ,
"waxed_weathered_copper" ,
"waxed_oxidized_copper" ,
"copper_bulb" ,
"exposed_copper_bulb" ,
"weathered_copper_bulb" ,
"oxidized_copper_bulb" ,
"waxed_copper_bulb" ,
"waxed_exposed_copper_bulb" ,
"waxed_weathered_copper_bulb" ,
"waxed_oxidized_copper_bulb" ,
"cut_copper" ,
"exposed_cut_copper" ,
"weathered_cut_copper" ,
"oxidized_cut_copper" ,
"waxed_cut_copper" ,
"waxed_exposed_cut_copper" ,
"waxed_weathered_cut_copper" ,
"waxed_oxidized_cut_copper" ,
"chiseled_copper" ,
"exposed_chiseled_copper" ,
"weathered_chiseled_copper" ,
"oxidized_chiseled_copper" ,
"waxed_chiseled_copper" ,
"waxed_exposed_chiseled_copper" ,
"waxed_weathered_chiseled_copper" ,
"waxed_oxidized_chiseled_copper" ] ;
static SULFUR_CUBE_ARCHETYPE_SLOW_SLIDING_TAG_LIST : & [& str ] = & ["brown_mushroom_block" ,
"red_mushroom_block" ,
"mushroom_stem" ,
"mycelium" ,
"nether_wart_block" ,
"warped_wart_block" ,
"shroomlight" ] ;
static SULFUR_CUBE_ARCHETYPE_STICKY_TAG_LIST : & [& str ] = & ["honeycomb_block" ] ;
static SULFUR_CUBE_FOOD_TAG_LIST : & [& str ] = & ["slime_ball" ] ;
static SULFUR_CUBE_SWALLOWABLE_TAG_LIST : & [& str ] = & ["oak_planks" ,
"spruce_planks" ,
"birch_planks" ,
"jungle_planks" ,
"acacia_planks" ,
"dark_oak_planks" ,
"pale_oak_planks" ,
"crimson_planks" ,
"warped_planks" ,
"mangrove_planks" ,
"bamboo_planks" ,
"cherry_planks" ,
"poplar_planks" ,
"bamboo_mosaic" ,
"dark_oak_log" ,
"dark_oak_wood" ,
"stripped_dark_oak_log" ,
"stripped_dark_oak_wood" ,
"pale_oak_log" ,
"pale_oak_wood" ,
"stripped_pale_oak_log" ,
"stripped_pale_oak_wood" ,
"oak_log" ,
"oak_wood" ,
"stripped_oak_log" ,
"stripped_oak_wood" ,
"acacia_log" ,
"acacia_wood" ,
"stripped_acacia_log" ,
"stripped_acacia_wood" ,
"birch_log" ,
"birch_wood" ,
"stripped_birch_log" ,
"stripped_birch_wood" ,
"jungle_log" ,
"jungle_wood" ,
"stripped_jungle_log" ,
"stripped_jungle_wood" ,
"spruce_log" ,
"spruce_wood" ,
"stripped_spruce_log" ,
"stripped_spruce_wood" ,
"mangrove_log" ,
"mangrove_wood" ,
"stripped_mangrove_log" ,
"stripped_mangrove_wood" ,
"cherry_log" ,
"cherry_wood" ,
"stripped_cherry_log" ,
"stripped_cherry_wood" ,
"poplar_log" ,
"poplar_wood" ,
"stripped_poplar_log" ,
"stripped_poplar_wood" ,
"crimson_stem" ,
"stripped_crimson_stem" ,
"crimson_hyphae" ,
"stripped_crimson_hyphae" ,
"warped_stem" ,
"stripped_warped_stem" ,
"warped_hyphae" ,
"stripped_warped_hyphae" ,
"bamboo_block" ,
"stripped_bamboo_block" ,
"white_concrete_powder" ,
"orange_concrete_powder" ,
"magenta_concrete_powder" ,
"light_blue_concrete_powder" ,
"yellow_concrete_powder" ,
"lime_concrete_powder" ,
"pink_concrete_powder" ,
"gray_concrete_powder" ,
"light_gray_concrete_powder" ,
"cyan_concrete_powder" ,
"purple_concrete_powder" ,
"blue_concrete_powder" ,
"brown_concrete_powder" ,
"green_concrete_powder" ,
"red_concrete_powder" ,
"black_concrete_powder" ,
"mud" ,
"muddy_mangrove_roots" ,
"packed_mud" ,
"coal_block" ,
"dirt" ,
"coarse_dirt" ,
"rooted_dirt" ,
"podzol" ,
"grass_block" ,
"clay" ,
"bone_block" ,
"iron_block" ,
"gold_block" ,
"raw_copper_block" ,
"raw_gold_block" ,
"raw_iron_block" ,
"gold_ore" ,
"nether_gold_ore" ,
"deepslate_gold_ore" ,
"iron_ore" ,
"deepslate_iron_ore" ,
"copper_ore" ,
"deepslate_copper_ore" ,
"netherite_block" ,
"ancient_debris" ,
"copper_block" ,
"exposed_copper" ,
"weathered_copper" ,
"oxidized_copper" ,
"waxed_copper_block" ,
"waxed_exposed_copper" ,
"waxed_weathered_copper" ,
"waxed_oxidized_copper" ,
"copper_bulb" ,
"exposed_copper_bulb" ,
"weathered_copper_bulb" ,
"oxidized_copper_bulb" ,
"waxed_copper_bulb" ,
"waxed_exposed_copper_bulb" ,
"waxed_weathered_copper_bulb" ,
"waxed_oxidized_copper_bulb" ,
"cut_copper" ,
"exposed_cut_copper" ,
"weathered_cut_copper" ,
"oxidized_cut_copper" ,
"waxed_cut_copper" ,
"waxed_exposed_cut_copper" ,
"waxed_weathered_cut_copper" ,
"waxed_oxidized_cut_copper" ,
"chiseled_copper" ,
"exposed_chiseled_copper" ,
"weathered_chiseled_copper" ,
"oxidized_chiseled_copper" ,
"waxed_chiseled_copper" ,
"waxed_exposed_chiseled_copper" ,
"waxed_weathered_chiseled_copper" ,
"waxed_oxidized_chiseled_copper" ,
"tube_coral_block" ,
"brain_coral_block" ,
"bubble_coral_block" ,
"fire_coral_block" ,
"horn_coral_block" ,
"dead_tube_coral_block" ,
"dead_brain_coral_block" ,
"dead_bubble_coral_block" ,
"dead_fire_coral_block" ,
"dead_horn_coral_block" ,
"sponge" ,
"wet_sponge" ,
"dried_kelp_block" ,
"moss_block" ,
"pale_moss_block" ,
"resin_block" ,
"resin_bricks" ,
"chiseled_resin_bricks" ,
"melon" ,
"hay_block" ,
"pumpkin" ,
"carved_pumpkin" ,
"jack_o_lantern" ,
"ochre_froglight" ,
"pearlescent_froglight" ,
"verdant_froglight" ,
"white_wool" ,
"orange_wool" ,
"magenta_wool" ,
"light_blue_wool" ,
"yellow_wool" ,
"lime_wool" ,
"pink_wool" ,
"gray_wool" ,
"light_gray_wool" ,
"cyan_wool" ,
"purple_wool" ,
"blue_wool" ,
"brown_wool" ,
"green_wool" ,
"red_wool" ,
"black_wool" ,
"blue_ice" ,
"packed_ice" ,
"snow_block" ,
"brown_mushroom_block" ,
"red_mushroom_block" ,
"mushroom_stem" ,
"mycelium" ,
"nether_wart_block" ,
"warped_wart_block" ,
"shroomlight" ,
"honeycomb_block" ,
"soul_sand" ,
"soul_soil" ,
"tnt" ,
"magma_block" ,
"amethyst_block" ,
"andesite" ,
"basalt" ,
"blackstone" ,
"bricks" ,
"calcite" ,
"chiseled_cinnabar" ,
"chiseled_deepslate" ,
"chiseled_nether_bricks" ,
"chiseled_polished_blackstone" ,
"chiseled_quartz_block" ,
"chiseled_red_sandstone" ,
"chiseled_sandstone" ,
"chiseled_stone_bricks" ,
"chiseled_sulfur" ,
"chiseled_tuff" ,
"chiseled_tuff_bricks" ,
"cinnabar" ,
"cinnabar_bricks" ,
"cobbled_deepslate" ,
"cobblestone" ,
"cracked_deepslate_bricks" ,
"cracked_deepslate_tiles" ,
"cracked_nether_bricks" ,
"cracked_polished_blackstone_bricks" ,
"cracked_stone_bricks" ,
"crimson_nylium" ,
"crying_obsidian" ,
"cut_red_sandstone" ,
"cut_sandstone" ,
"dark_prismarine" ,
"deepslate" ,
"deepslate_bricks" ,
"deepslate_tiles" ,
"diamond_block" ,
"diorite" ,
"dripstone_block" ,
"emerald_block" ,
"end_stone" ,
"end_stone_bricks" ,
"gilded_blackstone" ,
"glowstone" ,
"granite" ,
"lapis_block" ,
"mossy_cobblestone" ,
"mossy_stone_bricks" ,
"mud_bricks" ,
"nether_bricks" ,
"netherrack" ,
"observer" ,
"obsidian" ,
"polished_andesite" ,
"polished_basalt" ,
"polished_blackstone" ,
"polished_blackstone_bricks" ,
"polished_cinnabar" ,
"polished_deepslate" ,
"polished_diorite" ,
"polished_granite" ,
"polished_sulfur" ,
"polished_tuff" ,
"prismarine" ,
"prismarine_bricks" ,
"purpur_block" ,
"purpur_pillar" ,
"quartz_block" ,
"quartz_bricks" ,
"nether_quartz_ore" ,
"quartz_pillar" ,
"red_nether_bricks" ,
"red_sandstone" ,
"redstone_lamp" ,
"sandstone" ,
"sea_lantern" ,
"smooth_basalt" ,
"smooth_quartz" ,
"smooth_red_sandstone" ,
"smooth_sandstone" ,
"smooth_stone" ,
"stone" ,
"stone_bricks" ,
"sulfur" ,
"sulfur_bricks" ,
"tuff" ,
"tuff_bricks" ,
"warped_nylium" ,
"white_concrete" ,
"orange_concrete" ,
"magenta_concrete" ,
"light_blue_concrete" ,
"yellow_concrete" ,
"lime_concrete" ,
"pink_concrete" ,
"gray_concrete" ,
"light_gray_concrete" ,
"cyan_concrete" ,
"purple_concrete" ,
"blue_concrete" ,
"brown_concrete" ,
"green_concrete" ,
"red_concrete" ,
"black_concrete" ,
"coal_ore" ,
"deepslate_coal_ore" ,
"lapis_ore" ,
"deepslate_lapis_ore" ,
"redstone_ore" ,
"deepslate_redstone_ore" ,
"diamond_ore" ,
"deepslate_diamond_ore" ,
"emerald_ore" ,
"deepslate_emerald_ore" ,
"terracotta" ,
"white_terracotta" ,
"orange_terracotta" ,
"magenta_terracotta" ,
"light_blue_terracotta" ,
"yellow_terracotta" ,
"lime_terracotta" ,
"pink_terracotta" ,
"gray_terracotta" ,
"light_gray_terracotta" ,
"cyan_terracotta" ,
"purple_terracotta" ,
"blue_terracotta" ,
"brown_terracotta" ,
"green_terracotta" ,
"red_terracotta" ,
"black_terracotta" ,
"white_glazed_terracotta" ,
"orange_glazed_terracotta" ,
"magenta_glazed_terracotta" ,
"light_blue_glazed_terracotta" ,
"yellow_glazed_terracotta" ,
"lime_glazed_terracotta" ,
"pink_glazed_terracotta" ,
"gray_glazed_terracotta" ,
"light_gray_glazed_terracotta" ,
"cyan_glazed_terracotta" ,
"purple_glazed_terracotta" ,
"blue_glazed_terracotta" ,
"brown_glazed_terracotta" ,
"green_glazed_terracotta" ,
"red_glazed_terracotta" ,
"black_glazed_terracotta" ] ;
static SWORDS_TAG_LIST : & [& str ] = & ["diamond_sword" ,
"stone_sword" ,
"golden_sword" ,
"netherite_sword" ,
"wooden_sword" ,
"iron_sword" ,
"copper_sword" ] ;
static TERRACOTTA_TAG_LIST : & [& str ] = & ["terracotta" ,
"white_terracotta" ,
"orange_terracotta" ,
"magenta_terracotta" ,
"light_blue_terracotta" ,
"yellow_terracotta" ,
"lime_terracotta" ,
"pink_terracotta" ,
"gray_terracotta" ,
"light_gray_terracotta" ,
"cyan_terracotta" ,
"purple_terracotta" ,
"blue_terracotta" ,
"brown_terracotta" ,
"green_terracotta" ,
"red_terracotta" ,
"black_terracotta" ] ;
static TRAPDOORS_TAG_LIST : & [& str ] = & ["acacia_trapdoor" ,
"birch_trapdoor" ,
"dark_oak_trapdoor" ,
"pale_oak_trapdoor" ,
"jungle_trapdoor" ,
"oak_trapdoor" ,
"spruce_trapdoor" ,
"crimson_trapdoor" ,
"warped_trapdoor" ,
"mangrove_trapdoor" ,
"bamboo_trapdoor" ,
"cherry_trapdoor" ,
"poplar_trapdoor" ,
"iron_trapdoor" ,
"copper_trapdoor" ,
"exposed_copper_trapdoor" ,
"weathered_copper_trapdoor" ,
"oxidized_copper_trapdoor" ,
"waxed_copper_trapdoor" ,
"waxed_exposed_copper_trapdoor" ,
"waxed_weathered_copper_trapdoor" ,
"waxed_oxidized_copper_trapdoor" ] ;
static TRIM_MATERIALS_TAG_LIST : & [& str ] = & ["amethyst_shard" ,
"copper_ingot" ,
"diamond" ,
"emerald" ,
"gold_ingot" ,
"iron_ingot" ,
"lapis_lazuli" ,
"netherite_ingot" ,
"quartz" ,
"redstone" ,
"resin_brick" ] ;
static TRIMMABLE_ARMOR_TAG_LIST : & [& str ] = & ["leather_boots" ,
"copper_boots" ,
"chainmail_boots" ,
"golden_boots" ,
"iron_boots" ,
"diamond_boots" ,
"netherite_boots" ,
"leather_leggings" ,
"copper_leggings" ,
"chainmail_leggings" ,
"golden_leggings" ,
"iron_leggings" ,
"diamond_leggings" ,
"netherite_leggings" ,
"leather_chestplate" ,
"copper_chestplate" ,
"chainmail_chestplate" ,
"golden_chestplate" ,
"iron_chestplate" ,
"diamond_chestplate" ,
"netherite_chestplate" ,
"leather_helmet" ,
"copper_helmet" ,
"chainmail_helmet" ,
"golden_helmet" ,
"iron_helmet" ,
"diamond_helmet" ,
"netherite_helmet" ,
"turtle_helmet" ] ;
static TURTLE_FOOD_TAG_LIST : & [& str ] = & ["seagrass" ] ;
static VILLAGER_PICKS_UP_TAG_LIST : & [& str ] = & ["wheat_seeds" ,
"potato" ,
"carrot" ,
"beetroot_seeds" ,
"torchflower_seeds" ,
"pitcher_pod" ,
"bread" ,
"wheat" ,
"beetroot" ] ;
static VILLAGER_PLANTABLE_SEEDS_TAG_LIST : & [& str ] = & ["wheat_seeds" ,
"potato" ,
"carrot" ,
"beetroot_seeds" ,
"torchflower_seeds" ,
"pitcher_pod" ] ;
static WALLS_TAG_LIST : & [& str ] = & ["cobblestone_wall" ,
"mossy_cobblestone_wall" ,
"brick_wall" ,
"prismarine_wall" ,
"red_sandstone_wall" ,
"mossy_stone_brick_wall" ,
"granite_wall" ,
"stone_brick_wall" ,
"nether_brick_wall" ,
"andesite_wall" ,
"red_nether_brick_wall" ,
"sandstone_wall" ,
"end_stone_brick_wall" ,
"diorite_wall" ,
"blackstone_wall" ,
"polished_blackstone_brick_wall" ,
"polished_blackstone_wall" ,
"cobbled_deepslate_wall" ,
"polished_deepslate_wall" ,
"deepslate_tile_wall" ,
"deepslate_brick_wall" ,
"mud_brick_wall" ,
"tuff_wall" ,
"polished_tuff_wall" ,
"tuff_brick_wall" ,
"resin_brick_wall" ,
"cinnabar_wall" ,
"polished_cinnabar_wall" ,
"cinnabar_brick_wall" ,
"sulfur_wall" ,
"polished_sulfur_wall" ,
"sulfur_brick_wall" ] ;
static WARPED_STEMS_TAG_LIST : & [& str ] = & ["warped_stem" ,
"stripped_warped_stem" ,
"warped_hyphae" ,
"stripped_warped_hyphae" ] ;
static WART_BLOCKS_TAG_LIST : & [& str ] = & ["nether_wart_block" ,
"warped_wart_block" ] ;
static WITHER_SKELETON_DISLIKED_WEAPONS_TAG_LIST : & [& str ] = & ["bow" ,
"crossbow" ] ;
static WOLF_COLLAR_DYES_TAG_LIST : & [& str ] = & ["white_dye" ,
"orange_dye" ,
"magenta_dye" ,
"light_blue_dye" ,
"yellow_dye" ,
"lime_dye" ,
"pink_dye" ,
"gray_dye" ,
"light_gray_dye" ,
"cyan_dye" ,
"purple_dye" ,
"blue_dye" ,
"brown_dye" ,
"green_dye" ,
"red_dye" ,
"black_dye" ] ;
static WOLF_FOOD_TAG_LIST : & [& str ] = & ["beef" ,
"chicken" ,
"cooked_beef" ,
"cooked_chicken" ,
"cooked_mutton" ,
"cooked_porkchop" ,
"cooked_rabbit" ,
"mutton" ,
"porkchop" ,
"rabbit" ,
"rotten_flesh" ,
"cod" ,
"cooked_cod" ,
"salmon" ,
"cooked_salmon" ,
"tropical_fish" ,
"pufferfish" ,
"rabbit_stew" ] ;
static WOODEN_BUTTONS_TAG_LIST : & [& str ] = & ["oak_button" ,
"spruce_button" ,
"birch_button" ,
"jungle_button" ,
"acacia_button" ,
"dark_oak_button" ,
"pale_oak_button" ,
"crimson_button" ,
"warped_button" ,
"mangrove_button" ,
"bamboo_button" ,
"cherry_button" ,
"poplar_button" ] ;
static WOODEN_DOORS_TAG_LIST : & [& str ] = & ["oak_door" ,
"spruce_door" ,
"birch_door" ,
"jungle_door" ,
"acacia_door" ,
"dark_oak_door" ,
"pale_oak_door" ,
"crimson_door" ,
"warped_door" ,
"mangrove_door" ,
"bamboo_door" ,
"cherry_door" ,
"poplar_door" ] ;
static WOODEN_FENCES_TAG_LIST : & [& str ] = & ["oak_fence" ,
"acacia_fence" ,
"dark_oak_fence" ,
"pale_oak_fence" ,
"spruce_fence" ,
"birch_fence" ,
"jungle_fence" ,
"crimson_fence" ,
"warped_fence" ,
"mangrove_fence" ,
"bamboo_fence" ,
"cherry_fence" ,
"poplar_fence" ] ;
static WOODEN_PRESSURE_PLATES_TAG_LIST : & [& str ] = & ["oak_pressure_plate" ,
"spruce_pressure_plate" ,
"birch_pressure_plate" ,
"jungle_pressure_plate" ,
"acacia_pressure_plate" ,
"dark_oak_pressure_plate" ,
"pale_oak_pressure_plate" ,
"crimson_pressure_plate" ,
"warped_pressure_plate" ,
"mangrove_pressure_plate" ,
"bamboo_pressure_plate" ,
"cherry_pressure_plate" ,
"poplar_pressure_plate" ] ;
static WOODEN_SHELVES_TAG_LIST : & [& str ] = & ["acacia_shelf" ,
"bamboo_shelf" ,
"birch_shelf" ,
"cherry_shelf" ,
"crimson_shelf" ,
"dark_oak_shelf" ,
"jungle_shelf" ,
"mangrove_shelf" ,
"oak_shelf" ,
"pale_oak_shelf" ,
"spruce_shelf" ,
"warped_shelf" ,
"poplar_shelf" ] ;
static WOODEN_SLABS_TAG_LIST : & [& str ] = & ["oak_slab" ,
"spruce_slab" ,
"birch_slab" ,
"jungle_slab" ,
"acacia_slab" ,
"dark_oak_slab" ,
"pale_oak_slab" ,
"crimson_slab" ,
"warped_slab" ,
"mangrove_slab" ,
"bamboo_slab" ,
"cherry_slab" ,
"poplar_slab" ] ;
static WOODEN_STAIRS_TAG_LIST : & [& str ] = & ["oak_stairs" ,
"spruce_stairs" ,
"birch_stairs" ,
"jungle_stairs" ,
"acacia_stairs" ,
"dark_oak_stairs" ,
"pale_oak_stairs" ,
"crimson_stairs" ,
"warped_stairs" ,
"mangrove_stairs" ,
"bamboo_stairs" ,
"cherry_stairs" ,
"poplar_stairs" ] ;
static WOODEN_TOOL_MATERIALS_TAG_LIST : & [& str ] = & ["oak_planks" ,
"spruce_planks" ,
"birch_planks" ,
"jungle_planks" ,
"acacia_planks" ,
"dark_oak_planks" ,
"pale_oak_planks" ,
"crimson_planks" ,
"warped_planks" ,
"mangrove_planks" ,
"bamboo_planks" ,
"cherry_planks" ,
"poplar_planks" ] ;
static WOODEN_TRAPDOORS_TAG_LIST : & [& str ] = & ["acacia_trapdoor" ,
"birch_trapdoor" ,
"dark_oak_trapdoor" ,
"pale_oak_trapdoor" ,
"jungle_trapdoor" ,
"oak_trapdoor" ,
"spruce_trapdoor" ,
"crimson_trapdoor" ,
"warped_trapdoor" ,
"mangrove_trapdoor" ,
"bamboo_trapdoor" ,
"cherry_trapdoor" ,
"poplar_trapdoor" ] ;
static WOOL_TAG_LIST : & [& str ] = & ["white_wool" ,
"orange_wool" ,
"magenta_wool" ,
"light_blue_wool" ,
"yellow_wool" ,
"lime_wool" ,
"pink_wool" ,
"gray_wool" ,
"light_gray_wool" ,
"cyan_wool" ,
"purple_wool" ,
"blue_wool" ,
"brown_wool" ,
"green_wool" ,
"red_wool" ,
"black_wool" ] ;
static WOOL_CARPETS_TAG_LIST : & [& str ] = & ["white_carpet" ,
"orange_carpet" ,
"magenta_carpet" ,
"light_blue_carpet" ,
"yellow_carpet" ,
"lime_carpet" ,
"pink_carpet" ,
"gray_carpet" ,
"light_gray_carpet" ,
"cyan_carpet" ,
"purple_carpet" ,
"blue_carpet" ,
"brown_carpet" ,
"green_carpet" ,
"red_carpet" ,
"black_carpet" ] ;
static WOOL_SLABS_TAG_LIST : & [& str ] = & ["white_wool_slab" ,
"orange_wool_slab" ,
"magenta_wool_slab" ,
"light_blue_wool_slab" ,
"yellow_wool_slab" ,
"lime_wool_slab" ,
"pink_wool_slab" ,
"gray_wool_slab" ,
"light_gray_wool_slab" ,
"cyan_wool_slab" ,
"purple_wool_slab" ,
"blue_wool_slab" ,
"brown_wool_slab" ,
"green_wool_slab" ,
"red_wool_slab" ,
"black_wool_slab" ] ;
static WOOL_STAIRS_TAG_LIST : & [& str ] = & ["white_wool_stairs" ,
"orange_wool_stairs" ,
"magenta_wool_stairs" ,
"light_blue_wool_stairs" ,
"yellow_wool_stairs" ,
"lime_wool_stairs" ,
"pink_wool_stairs" ,
"gray_wool_stairs" ,
"light_gray_wool_stairs" ,
"cyan_wool_stairs" ,
"purple_wool_stairs" ,
"blue_wool_stairs" ,
"brown_wool_stairs" ,
"green_wool_stairs" ,
"red_wool_stairs" ,
"black_wool_stairs" ] ;
static ZOMBIE_HORSE_FOOD_TAG_LIST : & [& str ] = & ["red_mushroom" ] ;
pub struct ItemTag {} impl ItemTag {pub const ACACIA_LOGS : Identifier = Identifier :: vanilla_static ("acacia_logs" ) ;
pub const ANVIL : Identifier = Identifier :: vanilla_static ("anvil" ) ;
pub const ARMADILLO_FOOD : Identifier = Identifier :: vanilla_static ("armadillo_food" ) ;
pub const ARROWS : Identifier = Identifier :: vanilla_static ("arrows" ) ;
pub const AXES : Identifier = Identifier :: vanilla_static ("axes" ) ;
pub const AXOLOTL_FOOD : Identifier = Identifier :: vanilla_static ("axolotl_food" ) ;
pub const BAMBOO_BLOCKS : Identifier = Identifier :: vanilla_static ("bamboo_blocks" ) ;
pub const BANNERS : Identifier = Identifier :: vanilla_static ("banners" ) ;
pub const BARS : Identifier = Identifier :: vanilla_static ("bars" ) ;
pub const BEACON_PAYMENT_ITEMS : Identifier = Identifier :: vanilla_static ("beacon_payment_items" ) ;
pub const BEDS : Identifier = Identifier :: vanilla_static ("beds" ) ;
pub const BEE_FOOD : Identifier = Identifier :: vanilla_static ("bee_food" ) ;
pub const BIRCH_LOGS : Identifier = Identifier :: vanilla_static ("birch_logs" ) ;
pub const BOATS : Identifier = Identifier :: vanilla_static ("boats" ) ;
pub const BOOK_CLONING_TARGET : Identifier = Identifier :: vanilla_static ("book_cloning_target" ) ;
pub const BOOKSHELF_BOOKS : Identifier = Identifier :: vanilla_static ("bookshelf_books" ) ;
pub const BREAKS_DECORATED_POTS : Identifier = Identifier :: vanilla_static ("breaks_decorated_pots" ) ;
pub const BREWING_POTION_INPUTS : Identifier = Identifier :: vanilla_static ("brewing_potion_inputs" ) ;
pub const BUNDLES : Identifier = Identifier :: vanilla_static ("bundles" ) ;
pub const BUTTONS : Identifier = Identifier :: vanilla_static ("buttons" ) ;
pub const C_ANIMAL_FOODS : Identifier = Identifier :: new_static ("c" ,
"animal_foods" ) ;
pub const C_ARMORS : Identifier = Identifier :: new_static ("c" ,
"armors" ) ;
pub const C_ARMORS_HORSE : Identifier = Identifier :: new_static ("c" ,
"armors/horse" ) ;
pub const C_ARMORS_HUMANOID : Identifier = Identifier :: new_static ("c" ,
"armors/humanoid" ) ;
pub const C_ARMORS_NAUTILUS : Identifier = Identifier :: new_static ("c" ,
"armors/nautilus" ) ;
pub const C_ARMORS_WOLF : Identifier = Identifier :: new_static ("c" ,
"armors/wolf" ) ;
pub const C_BARRELS : Identifier = Identifier :: new_static ("c" ,
"barrels" ) ;
pub const C_BARRELS_WOODEN : Identifier = Identifier :: new_static ("c" ,
"barrels/wooden" ) ;
pub const C_BARS : Identifier = Identifier :: new_static ("c" ,
"bars" ) ;
pub const C_BARS_COPPER : Identifier = Identifier :: new_static ("c" ,
"bars/copper" ) ;
pub const C_BARS_IRON : Identifier = Identifier :: new_static ("c" ,
"bars/iron" ) ;
pub const C_BONES : Identifier = Identifier :: new_static ("c" ,
"bones" ) ;
pub const C_BOOKSHELVES : Identifier = Identifier :: new_static ("c" ,
"bookshelves" ) ;
pub const C_BRICKS : Identifier = Identifier :: new_static ("c" ,
"bricks" ) ;
pub const C_BRICKS_NETHER : Identifier = Identifier :: new_static ("c" ,
"bricks/nether" ) ;
pub const C_BRICKS_NORMAL : Identifier = Identifier :: new_static ("c" ,
"bricks/normal" ) ;
pub const C_BRICKS_RESIN : Identifier = Identifier :: new_static ("c" ,
"bricks/resin" ) ;
pub const C_BUCKETS : Identifier = Identifier :: new_static ("c" ,
"buckets" ) ;
pub const C_BUCKETS_EMPTY : Identifier = Identifier :: new_static ("c" ,
"buckets/empty" ) ;
pub const C_BUCKETS_ENTITY_DRY : Identifier = Identifier :: new_static ("c" ,
"buckets/entity_dry" ) ;
pub const C_BUCKETS_ENTITY_WATER : Identifier = Identifier :: new_static ("c" ,
"buckets/entity_water" ) ;
pub const C_BUCKETS_LAVA : Identifier = Identifier :: new_static ("c" ,
"buckets/lava" ) ;
pub const C_BUCKETS_MILK : Identifier = Identifier :: new_static ("c" ,
"buckets/milk" ) ;
pub const C_BUCKETS_POWDER_SNOW : Identifier = Identifier :: new_static ("c" ,
"buckets/powder_snow" ) ;
pub const C_BUCKETS_WATER : Identifier = Identifier :: new_static ("c" ,
"buckets/water" ) ;
pub const C_BUDDING_BLOCKS : Identifier = Identifier :: new_static ("c" ,
"budding_blocks" ) ;
pub const C_BUDS : Identifier = Identifier :: new_static ("c" ,
"buds" ) ;
pub const C_CHAINS : Identifier = Identifier :: new_static ("c" ,
"chains" ) ;
pub const C_CHESTS : Identifier = Identifier :: new_static ("c" ,
"chests" ) ;
pub const C_CHESTS_ENDER : Identifier = Identifier :: new_static ("c" ,
"chests/ender" ) ;
pub const C_CHESTS_TRAPPED : Identifier = Identifier :: new_static ("c" ,
"chests/trapped" ) ;
pub const C_CHESTS_WOODEN : Identifier = Identifier :: new_static ("c" ,
"chests/wooden" ) ;
pub const C_CLUMPS : Identifier = Identifier :: new_static ("c" ,
"clumps" ) ;
pub const C_CLUMPS_RESIN : Identifier = Identifier :: new_static ("c" ,
"clumps/resin" ) ;
pub const C_CLUSTERS : Identifier = Identifier :: new_static ("c" ,
"clusters" ) ;
pub const C_COBBLESTONES : Identifier = Identifier :: new_static ("c" ,
"cobblestones" ) ;
pub const C_COBBLESTONES_DEEPSLATE : Identifier = Identifier :: new_static ("c" ,
"cobblestones/deepslate" ) ;
pub const C_COBBLESTONES_INFESTED : Identifier = Identifier :: new_static ("c" ,
"cobblestones/infested" ) ;
pub const C_COBBLESTONES_MOSSY : Identifier = Identifier :: new_static ("c" ,
"cobblestones/mossy" ) ;
pub const C_COBBLESTONES_NORMAL : Identifier = Identifier :: new_static ("c" ,
"cobblestones/normal" ) ;
pub const C_CONCRETE_POWDERS : Identifier = Identifier :: new_static ("c" ,
"concrete_powders" ) ;
pub const C_CONCRETES : Identifier = Identifier :: new_static ("c" ,
"concretes" ) ;
pub const C_CROPS : Identifier = Identifier :: new_static ("c" ,
"crops" ) ;
pub const C_CROPS_BEETROOT : Identifier = Identifier :: new_static ("c" ,
"crops/beetroot" ) ;
pub const C_CROPS_CACTUS : Identifier = Identifier :: new_static ("c" ,
"crops/cactus" ) ;
pub const C_CROPS_CARROT : Identifier = Identifier :: new_static ("c" ,
"crops/carrot" ) ;
pub const C_CROPS_COCOA_BEAN : Identifier = Identifier :: new_static ("c" ,
"crops/cocoa_bean" ) ;
pub const C_CROPS_MELON : Identifier = Identifier :: new_static ("c" ,
"crops/melon" ) ;
pub const C_CROPS_NETHER_WART : Identifier = Identifier :: new_static ("c" ,
"crops/nether_wart" ) ;
pub const C_CROPS_POTATO : Identifier = Identifier :: new_static ("c" ,
"crops/potato" ) ;
pub const C_CROPS_PUMPKIN : Identifier = Identifier :: new_static ("c" ,
"crops/pumpkin" ) ;
pub const C_CROPS_SUGAR_CANE : Identifier = Identifier :: new_static ("c" ,
"crops/sugar_cane" ) ;
pub const C_CROPS_WHEAT : Identifier = Identifier :: new_static ("c" ,
"crops/wheat" ) ;
pub const C_DRINK_CONTAINING_BOTTLE : Identifier = Identifier :: new_static ("c" ,
"drink_containing/bottle" ) ;
pub const C_DRINK_CONTAINING_BUCKET : Identifier = Identifier :: new_static ("c" ,
"drink_containing/bucket" ) ;
pub const C_DRINKS : Identifier = Identifier :: new_static ("c" ,
"drinks" ) ;
pub const C_DRINKS_HONEY : Identifier = Identifier :: new_static ("c" ,
"drinks/honey" ) ;
pub const C_DRINKS_MAGIC : Identifier = Identifier :: new_static ("c" ,
"drinks/magic" ) ;
pub const C_DRINKS_MILK : Identifier = Identifier :: new_static ("c" ,
"drinks/milk" ) ;
pub const C_DRINKS_OMINOUS : Identifier = Identifier :: new_static ("c" ,
"drinks/ominous" ) ;
pub const C_DRINKS_WATERY : Identifier = Identifier :: new_static ("c" ,
"drinks/watery" ) ;
pub const C_DUSTS : Identifier = Identifier :: new_static ("c" ,
"dusts" ) ;
pub const C_DUSTS_GLOWSTONE : Identifier = Identifier :: new_static ("c" ,
"dusts/glowstone" ) ;
pub const C_DUSTS_REDSTONE : Identifier = Identifier :: new_static ("c" ,
"dusts/redstone" ) ;
pub const C_DYEABLE : Identifier = Identifier :: new_static ("c" ,
"dyeable" ) ;
pub const C_DYEABLE_DYNAMIC : Identifier = Identifier :: new_static ("c" ,
"dyeable/dynamic" ) ;
pub const C_DYEABLE_SIMPLE : Identifier = Identifier :: new_static ("c" ,
"dyeable/simple" ) ;
pub const C_DYEABLE_SIMPLE_REDYEABLE : Identifier = Identifier :: new_static ("c" ,
"dyeable/simple/redyeable" ) ;
pub const C_DYEABLE_SIMPLE_UNDYED : Identifier = Identifier :: new_static ("c" ,
"dyeable/simple/undyed" ) ;
pub const C_DYED : Identifier = Identifier :: new_static ("c" ,
"dyed" ) ;
pub const C_DYED_BLACK : Identifier = Identifier :: new_static ("c" ,
"dyed/black" ) ;
pub const C_DYED_BLUE : Identifier = Identifier :: new_static ("c" ,
"dyed/blue" ) ;
pub const C_DYED_BROWN : Identifier = Identifier :: new_static ("c" ,
"dyed/brown" ) ;
pub const C_DYED_CYAN : Identifier = Identifier :: new_static ("c" ,
"dyed/cyan" ) ;
pub const C_DYED_GRAY : Identifier = Identifier :: new_static ("c" ,
"dyed/gray" ) ;
pub const C_DYED_GREEN : Identifier = Identifier :: new_static ("c" ,
"dyed/green" ) ;
pub const C_DYED_LIGHT_BLUE : Identifier = Identifier :: new_static ("c" ,
"dyed/light_blue" ) ;
pub const C_DYED_LIGHT_GRAY : Identifier = Identifier :: new_static ("c" ,
"dyed/light_gray" ) ;
pub const C_DYED_LIME : Identifier = Identifier :: new_static ("c" ,
"dyed/lime" ) ;
pub const C_DYED_MAGENTA : Identifier = Identifier :: new_static ("c" ,
"dyed/magenta" ) ;
pub const C_DYED_ORANGE : Identifier = Identifier :: new_static ("c" ,
"dyed/orange" ) ;
pub const C_DYED_PINK : Identifier = Identifier :: new_static ("c" ,
"dyed/pink" ) ;
pub const C_DYED_PURPLE : Identifier = Identifier :: new_static ("c" ,
"dyed/purple" ) ;
pub const C_DYED_RED : Identifier = Identifier :: new_static ("c" ,
"dyed/red" ) ;
pub const C_DYED_WHITE : Identifier = Identifier :: new_static ("c" ,
"dyed/white" ) ;
pub const C_DYED_YELLOW : Identifier = Identifier :: new_static ("c" ,
"dyed/yellow" ) ;
pub const C_DYES : Identifier = Identifier :: new_static ("c" ,
"dyes" ) ;
pub const C_DYES_BLACK : Identifier = Identifier :: new_static ("c" ,
"dyes/black" ) ;
pub const C_DYES_BLUE : Identifier = Identifier :: new_static ("c" ,
"dyes/blue" ) ;
pub const C_DYES_BROWN : Identifier = Identifier :: new_static ("c" ,
"dyes/brown" ) ;
pub const C_DYES_CYAN : Identifier = Identifier :: new_static ("c" ,
"dyes/cyan" ) ;
pub const C_DYES_GRAY : Identifier = Identifier :: new_static ("c" ,
"dyes/gray" ) ;
pub const C_DYES_GREEN : Identifier = Identifier :: new_static ("c" ,
"dyes/green" ) ;
pub const C_DYES_LIGHT_BLUE : Identifier = Identifier :: new_static ("c" ,
"dyes/light_blue" ) ;
pub const C_DYES_LIGHT_GRAY : Identifier = Identifier :: new_static ("c" ,
"dyes/light_gray" ) ;
pub const C_DYES_LIME : Identifier = Identifier :: new_static ("c" ,
"dyes/lime" ) ;
pub const C_DYES_MAGENTA : Identifier = Identifier :: new_static ("c" ,
"dyes/magenta" ) ;
pub const C_DYES_ORANGE : Identifier = Identifier :: new_static ("c" ,
"dyes/orange" ) ;
pub const C_DYES_PINK : Identifier = Identifier :: new_static ("c" ,
"dyes/pink" ) ;
pub const C_DYES_PURPLE : Identifier = Identifier :: new_static ("c" ,
"dyes/purple" ) ;
pub const C_DYES_RED : Identifier = Identifier :: new_static ("c" ,
"dyes/red" ) ;
pub const C_DYES_WHITE : Identifier = Identifier :: new_static ("c" ,
"dyes/white" ) ;
pub const C_DYES_YELLOW : Identifier = Identifier :: new_static ("c" ,
"dyes/yellow" ) ;
pub const C_EGGS : Identifier = Identifier :: new_static ("c" ,
"eggs" ) ;
pub const C_ENCHANTABLES : Identifier = Identifier :: new_static ("c" ,
"enchantables" ) ;
pub const C_END_STONES : Identifier = Identifier :: new_static ("c" ,
"end_stones" ) ;
pub const C_ENDER_PEARLS : Identifier = Identifier :: new_static ("c" ,
"ender_pearls" ) ;
pub const C_FEATHERS : Identifier = Identifier :: new_static ("c" ,
"feathers" ) ;
pub const C_FENCE_GATES : Identifier = Identifier :: new_static ("c" ,
"fence_gates" ) ;
pub const C_FENCE_GATES_WOODEN : Identifier = Identifier :: new_static ("c" ,
"fence_gates/wooden" ) ;
pub const C_FENCES : Identifier = Identifier :: new_static ("c" ,
"fences" ) ;
pub const C_FENCES_NETHER_BRICK : Identifier = Identifier :: new_static ("c" ,
"fences/nether_brick" ) ;
pub const C_FENCES_WOODEN : Identifier = Identifier :: new_static ("c" ,
"fences/wooden" ) ;
pub const C_FERTILIZERS : Identifier = Identifier :: new_static ("c" ,
"fertilizers" ) ;
pub const C_FLOWERS : Identifier = Identifier :: new_static ("c" ,
"flowers" ) ;
pub const C_FLOWERS_SMALL : Identifier = Identifier :: new_static ("c" ,
"flowers/small" ) ;
pub const C_FLOWERS_TALL : Identifier = Identifier :: new_static ("c" ,
"flowers/tall" ) ;
pub const C_FOODS : Identifier = Identifier :: new_static ("c" ,
"foods" ) ;
pub const C_FOODS_BERRY : Identifier = Identifier :: new_static ("c" ,
"foods/berry" ) ;
pub const C_FOODS_BREAD : Identifier = Identifier :: new_static ("c" ,
"foods/bread" ) ;
pub const C_FOODS_COOKED_FISH : Identifier = Identifier :: new_static ("c" ,
"foods/cooked_fish" ) ;
pub const C_FOODS_COOKED_MEAT : Identifier = Identifier :: new_static ("c" ,
"foods/cooked_meat" ) ;
pub const C_FOODS_COOKIE : Identifier = Identifier :: new_static ("c" ,
"foods/cookie" ) ;
pub const C_FOODS_EDIBLE_WHEN_PLACED : Identifier = Identifier :: new_static ("c" ,
"foods/edible_when_placed" ) ;
pub const C_FOODS_FOOD_POISONING : Identifier = Identifier :: new_static ("c" ,
"foods/food_poisoning" ) ;
pub const C_FOODS_FRUIT : Identifier = Identifier :: new_static ("c" ,
"foods/fruit" ) ;
pub const C_FOODS_GOLDEN : Identifier = Identifier :: new_static ("c" ,
"foods/golden" ) ;
pub const C_FOODS_PIE : Identifier = Identifier :: new_static ("c" ,
"foods/pie" ) ;
pub const C_FOODS_RAW_FISH : Identifier = Identifier :: new_static ("c" ,
"foods/raw_fish" ) ;
pub const C_FOODS_RAW_MEAT : Identifier = Identifier :: new_static ("c" ,
"foods/raw_meat" ) ;
pub const C_FOODS_SOUP : Identifier = Identifier :: new_static ("c" ,
"foods/soup" ) ;
pub const C_FOODS_VEGETABLE : Identifier = Identifier :: new_static ("c" ,
"foods/vegetable" ) ;
pub const C_FROGLIGHTS : Identifier = Identifier :: new_static ("c" ,
"froglights" ) ;
pub const C_GEMS : Identifier = Identifier :: new_static ("c" ,
"gems" ) ;
pub const C_GEMS_AMETHYST : Identifier = Identifier :: new_static ("c" ,
"gems/amethyst" ) ;
pub const C_GEMS_DIAMOND : Identifier = Identifier :: new_static ("c" ,
"gems/diamond" ) ;
pub const C_GEMS_EMERALD : Identifier = Identifier :: new_static ("c" ,
"gems/emerald" ) ;
pub const C_GEMS_LAPIS : Identifier = Identifier :: new_static ("c" ,
"gems/lapis" ) ;
pub const C_GEMS_PRISMARINE : Identifier = Identifier :: new_static ("c" ,
"gems/prismarine" ) ;
pub const C_GEMS_QUARTZ : Identifier = Identifier :: new_static ("c" ,
"gems/quartz" ) ;
pub const C_GLASS_BLOCKS : Identifier = Identifier :: new_static ("c" ,
"glass_blocks" ) ;
pub const C_GLASS_BLOCKS_CHEAP : Identifier = Identifier :: new_static ("c" ,
"glass_blocks/cheap" ) ;
pub const C_GLASS_BLOCKS_COLORLESS : Identifier = Identifier :: new_static ("c" ,
"glass_blocks/colorless" ) ;
pub const C_GLASS_BLOCKS_TINTED : Identifier = Identifier :: new_static ("c" ,
"glass_blocks/tinted" ) ;
pub const C_GLASS_PANES : Identifier = Identifier :: new_static ("c" ,
"glass_panes" ) ;
pub const C_GLASS_PANES_COLORLESS : Identifier = Identifier :: new_static ("c" ,
"glass_panes/colorless" ) ;
pub const C_GLAZED_TERRACOTTAS : Identifier = Identifier :: new_static ("c" ,
"glazed_terracottas" ) ;
pub const C_GRAVELS : Identifier = Identifier :: new_static ("c" ,
"gravels" ) ;
pub const C_GUNPOWDERS : Identifier = Identifier :: new_static ("c" ,
"gunpowders" ) ;
pub const C_INGOTS : Identifier = Identifier :: new_static ("c" ,
"ingots" ) ;
pub const C_INGOTS_COPPER : Identifier = Identifier :: new_static ("c" ,
"ingots/copper" ) ;
pub const C_INGOTS_GOLD : Identifier = Identifier :: new_static ("c" ,
"ingots/gold" ) ;
pub const C_INGOTS_IRON : Identifier = Identifier :: new_static ("c" ,
"ingots/iron" ) ;
pub const C_INGOTS_NETHERITE : Identifier = Identifier :: new_static ("c" ,
"ingots/netherite" ) ;
pub const C_LEATHERS : Identifier = Identifier :: new_static ("c" ,
"leathers" ) ;
pub const C_MUSHROOMS : Identifier = Identifier :: new_static ("c" ,
"mushrooms" ) ;
pub const C_MUSIC_DISCS : Identifier = Identifier :: new_static ("c" ,
"music_discs" ) ;
pub const C_NATURAL_LOGS : Identifier = Identifier :: new_static ("c" ,
"natural_logs" ) ;
pub const C_NATURAL_LOGS_NETHER : Identifier = Identifier :: new_static ("c" ,
"natural_logs/nether" ) ;
pub const C_NATURAL_LOGS_OVERWORLD : Identifier = Identifier :: new_static ("c" ,
"natural_logs/overworld" ) ;
pub const C_NATURAL_WOODS : Identifier = Identifier :: new_static ("c" ,
"natural_woods" ) ;
pub const C_NETHER_STARS : Identifier = Identifier :: new_static ("c" ,
"nether_stars" ) ;
pub const C_NETHERRACKS : Identifier = Identifier :: new_static ("c" ,
"netherracks" ) ;
pub const C_NUGGETS : Identifier = Identifier :: new_static ("c" ,
"nuggets" ) ;
pub const C_NUGGETS_COPPER : Identifier = Identifier :: new_static ("c" ,
"nuggets/copper" ) ;
pub const C_NUGGETS_GOLD : Identifier = Identifier :: new_static ("c" ,
"nuggets/gold" ) ;
pub const C_NUGGETS_IRON : Identifier = Identifier :: new_static ("c" ,
"nuggets/iron" ) ;
pub const C_OBSIDIANS : Identifier = Identifier :: new_static ("c" ,
"obsidians" ) ;
pub const C_OBSIDIANS_CRYING : Identifier = Identifier :: new_static ("c" ,
"obsidians/crying" ) ;
pub const C_OBSIDIANS_NORMAL : Identifier = Identifier :: new_static ("c" ,
"obsidians/normal" ) ;
pub const C_ORE_BEARING_GROUND_DEEPSLATE : Identifier = Identifier :: new_static ("c" ,
"ore_bearing_ground/deepslate" ) ;
pub const C_ORE_BEARING_GROUND_NETHERRACK : Identifier = Identifier :: new_static ("c" ,
"ore_bearing_ground/netherrack" ) ;
pub const C_ORE_BEARING_GROUND_STONE : Identifier = Identifier :: new_static ("c" ,
"ore_bearing_ground/stone" ) ;
pub const C_ORE_RATES_DENSE : Identifier = Identifier :: new_static ("c" ,
"ore_rates/dense" ) ;
pub const C_ORE_RATES_SINGULAR : Identifier = Identifier :: new_static ("c" ,
"ore_rates/singular" ) ;
pub const C_ORE_RATES_SPARSE : Identifier = Identifier :: new_static ("c" ,
"ore_rates/sparse" ) ;
pub const C_ORES : Identifier = Identifier :: new_static ("c" ,
"ores" ) ;
pub const C_ORES_COAL : Identifier = Identifier :: new_static ("c" ,
"ores/coal" ) ;
pub const C_ORES_COPPER : Identifier = Identifier :: new_static ("c" ,
"ores/copper" ) ;
pub const C_ORES_DIAMOND : Identifier = Identifier :: new_static ("c" ,
"ores/diamond" ) ;
pub const C_ORES_EMERALD : Identifier = Identifier :: new_static ("c" ,
"ores/emerald" ) ;
pub const C_ORES_GOLD : Identifier = Identifier :: new_static ("c" ,
"ores/gold" ) ;
pub const C_ORES_IRON : Identifier = Identifier :: new_static ("c" ,
"ores/iron" ) ;
pub const C_ORES_LAPIS : Identifier = Identifier :: new_static ("c" ,
"ores/lapis" ) ;
pub const C_ORES_NETHERITE_SCRAP : Identifier = Identifier :: new_static ("c" ,
"ores/netherite_scrap" ) ;
pub const C_ORES_QUARTZ : Identifier = Identifier :: new_static ("c" ,
"ores/quartz" ) ;
pub const C_ORES_REDSTONE : Identifier = Identifier :: new_static ("c" ,
"ores/redstone" ) ;
pub const C_ORES_IN_GROUND_DEEPSLATE : Identifier = Identifier :: new_static ("c" ,
"ores_in_ground/deepslate" ) ;
pub const C_ORES_IN_GROUND_NETHERRACK : Identifier = Identifier :: new_static ("c" ,
"ores_in_ground/netherrack" ) ;
pub const C_ORES_IN_GROUND_STONE : Identifier = Identifier :: new_static ("c" ,
"ores_in_ground/stone" ) ;
pub const C_PLAYER_WORKSTATIONS_CRAFTING_TABLES : Identifier = Identifier :: new_static ("c" ,
"player_workstations/crafting_tables" ) ;
pub const C_PLAYER_WORKSTATIONS_FURNACES : Identifier = Identifier :: new_static ("c" ,
"player_workstations/furnaces" ) ;
pub const C_POTIONS : Identifier = Identifier :: new_static ("c" ,
"potions" ) ;
pub const C_POTIONS_BOTTLE : Identifier = Identifier :: new_static ("c" ,
"potions/bottle" ) ;
pub const C_PUMPKINS : Identifier = Identifier :: new_static ("c" ,
"pumpkins" ) ;
pub const C_PUMPKINS_CARVED : Identifier = Identifier :: new_static ("c" ,
"pumpkins/carved" ) ;
pub const C_PUMPKINS_JACK_O_LANTERNS : Identifier = Identifier :: new_static ("c" ,
"pumpkins/jack_o_lanterns" ) ;
pub const C_PUMPKINS_NORMAL : Identifier = Identifier :: new_static ("c" ,
"pumpkins/normal" ) ;
pub const C_RAW_MATERIALS : Identifier = Identifier :: new_static ("c" ,
"raw_materials" ) ;
pub const C_RAW_MATERIALS_COPPER : Identifier = Identifier :: new_static ("c" ,
"raw_materials/copper" ) ;
pub const C_RAW_MATERIALS_GOLD : Identifier = Identifier :: new_static ("c" ,
"raw_materials/gold" ) ;
pub const C_RAW_MATERIALS_IRON : Identifier = Identifier :: new_static ("c" ,
"raw_materials/iron" ) ;
pub const C_RODS : Identifier = Identifier :: new_static ("c" ,
"rods" ) ;
pub const C_RODS_BLAZE : Identifier = Identifier :: new_static ("c" ,
"rods/blaze" ) ;
pub const C_RODS_BREEZE : Identifier = Identifier :: new_static ("c" ,
"rods/breeze" ) ;
pub const C_RODS_WOODEN : Identifier = Identifier :: new_static ("c" ,
"rods/wooden" ) ;
pub const C_SANDS : Identifier = Identifier :: new_static ("c" ,
"sands" ) ;
pub const C_SANDS_COLORLESS : Identifier = Identifier :: new_static ("c" ,
"sands/colorless" ) ;
pub const C_SANDS_RED : Identifier = Identifier :: new_static ("c" ,
"sands/red" ) ;
pub const C_SANDSTONE_BLOCKS : Identifier = Identifier :: new_static ("c" ,
"sandstone/blocks" ) ;
pub const C_SANDSTONE_RED_BLOCKS : Identifier = Identifier :: new_static ("c" ,
"sandstone/red_blocks" ) ;
pub const C_SANDSTONE_RED_SLABS : Identifier = Identifier :: new_static ("c" ,
"sandstone/red_slabs" ) ;
pub const C_SANDSTONE_RED_STAIRS : Identifier = Identifier :: new_static ("c" ,
"sandstone/red_stairs" ) ;
pub const C_SANDSTONE_SLABS : Identifier = Identifier :: new_static ("c" ,
"sandstone/slabs" ) ;
pub const C_SANDSTONE_STAIRS : Identifier = Identifier :: new_static ("c" ,
"sandstone/stairs" ) ;
pub const C_SANDSTONE_UNCOLORED_BLOCKS : Identifier = Identifier :: new_static ("c" ,
"sandstone/uncolored_blocks" ) ;
pub const C_SANDSTONE_UNCOLORED_SLABS : Identifier = Identifier :: new_static ("c" ,
"sandstone/uncolored_slabs" ) ;
pub const C_SANDSTONE_UNCOLORED_STAIRS : Identifier = Identifier :: new_static ("c" ,
"sandstone/uncolored_stairs" ) ;
pub const C_SEEDS : Identifier = Identifier :: new_static ("c" ,
"seeds" ) ;
pub const C_SEEDS_BEETROOT : Identifier = Identifier :: new_static ("c" ,
"seeds/beetroot" ) ;
pub const C_SEEDS_MELON : Identifier = Identifier :: new_static ("c" ,
"seeds/melon" ) ;
pub const C_SEEDS_PITCHER_PLANT : Identifier = Identifier :: new_static ("c" ,
"seeds/pitcher_plant" ) ;
pub const C_SEEDS_PUMPKIN : Identifier = Identifier :: new_static ("c" ,
"seeds/pumpkin" ) ;
pub const C_SEEDS_TORCHFLOWER : Identifier = Identifier :: new_static ("c" ,
"seeds/torchflower" ) ;
pub const C_SEEDS_WHEAT : Identifier = Identifier :: new_static ("c" ,
"seeds/wheat" ) ;
pub const C_SHULKER_BOXES : Identifier = Identifier :: new_static ("c" ,
"shulker_boxes" ) ;
pub const C_SLIME_BALLS : Identifier = Identifier :: new_static ("c" ,
"slime_balls" ) ;
pub const C_STONES : Identifier = Identifier :: new_static ("c" ,
"stones" ) ;
pub const C_STORAGE_BLOCKS : Identifier = Identifier :: new_static ("c" ,
"storage_blocks" ) ;
pub const C_STORAGE_BLOCKS_BONE_MEAL : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/bone_meal" ) ;
pub const C_STORAGE_BLOCKS_COAL : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/coal" ) ;
pub const C_STORAGE_BLOCKS_COPPER : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/copper" ) ;
pub const C_STORAGE_BLOCKS_DIAMOND : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/diamond" ) ;
pub const C_STORAGE_BLOCKS_DRIED_KELP : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/dried_kelp" ) ;
pub const C_STORAGE_BLOCKS_EMERALD : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/emerald" ) ;
pub const C_STORAGE_BLOCKS_GOLD : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/gold" ) ;
pub const C_STORAGE_BLOCKS_IRON : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/iron" ) ;
pub const C_STORAGE_BLOCKS_LAPIS : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/lapis" ) ;
pub const C_STORAGE_BLOCKS_NETHERITE : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/netherite" ) ;
pub const C_STORAGE_BLOCKS_RAW_COPPER : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/raw_copper" ) ;
pub const C_STORAGE_BLOCKS_RAW_GOLD : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/raw_gold" ) ;
pub const C_STORAGE_BLOCKS_RAW_IRON : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/raw_iron" ) ;
pub const C_STORAGE_BLOCKS_REDSTONE : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/redstone" ) ;
pub const C_STORAGE_BLOCKS_RESIN : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/resin" ) ;
pub const C_STORAGE_BLOCKS_SLIME : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/slime" ) ;
pub const C_STORAGE_BLOCKS_WHEAT : Identifier = Identifier :: new_static ("c" ,
"storage_blocks/wheat" ) ;
pub const C_STRINGS : Identifier = Identifier :: new_static ("c" ,
"strings" ) ;
pub const C_STRIPPED_LOGS : Identifier = Identifier :: new_static ("c" ,
"stripped_logs" ) ;
pub const C_STRIPPED_WOODS : Identifier = Identifier :: new_static ("c" ,
"stripped_woods" ) ;
pub const C_TOOLS : Identifier = Identifier :: new_static ("c" ,
"tools" ) ;
pub const C_TOOLS_BOW : Identifier = Identifier :: new_static ("c" ,
"tools/bow" ) ;
pub const C_TOOLS_BRUSH : Identifier = Identifier :: new_static ("c" ,
"tools/brush" ) ;
pub const C_TOOLS_CROSSBOW : Identifier = Identifier :: new_static ("c" ,
"tools/crossbow" ) ;
pub const C_TOOLS_FISHING_ROD : Identifier = Identifier :: new_static ("c" ,
"tools/fishing_rod" ) ;
pub const C_TOOLS_IGNITER : Identifier = Identifier :: new_static ("c" ,
"tools/igniter" ) ;
pub const C_TOOLS_MACE : Identifier = Identifier :: new_static ("c" ,
"tools/mace" ) ;
pub const C_TOOLS_MELEE_WEAPON : Identifier = Identifier :: new_static ("c" ,
"tools/melee_weapon" ) ;
pub const C_TOOLS_MINING_TOOL : Identifier = Identifier :: new_static ("c" ,
"tools/mining_tool" ) ;
pub const C_TOOLS_RANGED_WEAPON : Identifier = Identifier :: new_static ("c" ,
"tools/ranged_weapon" ) ;
pub const C_TOOLS_SHEAR : Identifier = Identifier :: new_static ("c" ,
"tools/shear" ) ;
pub const C_TOOLS_SHIELD : Identifier = Identifier :: new_static ("c" ,
"tools/shield" ) ;
pub const C_TOOLS_TRIDENT : Identifier = Identifier :: new_static ("c" ,
"tools/trident" ) ;
pub const C_VILLAGER_JOB_SITES : Identifier = Identifier :: new_static ("c" ,
"villager_job_sites" ) ;
pub const CAMEL_FOOD : Identifier = Identifier :: vanilla_static ("camel_food" ) ;
pub const CAMEL_HUSK_FOOD : Identifier = Identifier :: vanilla_static ("camel_husk_food" ) ;
pub const CANDLES : Identifier = Identifier :: vanilla_static ("candles" ) ;
pub const CAT_COLLAR_DYES : Identifier = Identifier :: vanilla_static ("cat_collar_dyes" ) ;
pub const CAT_FOOD : Identifier = Identifier :: vanilla_static ("cat_food" ) ;
pub const CAULDRON_CAN_REMOVE_DYE : Identifier = Identifier :: vanilla_static ("cauldron_can_remove_dye" ) ;
pub const CHAINS : Identifier = Identifier :: vanilla_static ("chains" ) ;
pub const CHERRY_LOGS : Identifier = Identifier :: vanilla_static ("cherry_logs" ) ;
pub const CHEST_ARMOR : Identifier = Identifier :: vanilla_static ("chest_armor" ) ;
pub const CHEST_BOATS : Identifier = Identifier :: vanilla_static ("chest_boats" ) ;
pub const CHICKEN_FOOD : Identifier = Identifier :: vanilla_static ("chicken_food" ) ;
pub const CLONABLE_MAPS : Identifier = Identifier :: vanilla_static ("clonable_maps" ) ;
pub const CLUSTER_MAX_HARVESTABLES : Identifier = Identifier :: vanilla_static ("cluster_max_harvestables" ) ;
pub const COAL_ORES : Identifier = Identifier :: vanilla_static ("coal_ores" ) ;
pub const COALS : Identifier = Identifier :: vanilla_static ("coals" ) ;
pub const COMPASSES : Identifier = Identifier :: vanilla_static ("compasses" ) ;
pub const COMPLETES_FIND_TREE_TUTORIAL : Identifier = Identifier :: vanilla_static ("completes_find_tree_tutorial" ) ;
pub const CONCRETE : Identifier = Identifier :: vanilla_static ("concrete" ) ;
pub const CONCRETE_POWDERS : Identifier = Identifier :: vanilla_static ("concrete_powders" ) ;
pub const CONCRETE_SLABS : Identifier = Identifier :: vanilla_static ("concrete_slabs" ) ;
pub const CONCRETE_STAIRS : Identifier = Identifier :: vanilla_static ("concrete_stairs" ) ;
pub const COPPER : Identifier = Identifier :: vanilla_static ("copper" ) ;
pub const COPPER_CHESTS : Identifier = Identifier :: vanilla_static ("copper_chests" ) ;
pub const COPPER_GOLEM_STATUES : Identifier = Identifier :: vanilla_static ("copper_golem_statues" ) ;
pub const COPPER_ORES : Identifier = Identifier :: vanilla_static ("copper_ores" ) ;
pub const COPPER_TOOL_MATERIALS : Identifier = Identifier :: vanilla_static ("copper_tool_materials" ) ;
pub const COW_FOOD : Identifier = Identifier :: vanilla_static ("cow_food" ) ;
pub const CREEPER_DROP_MUSIC_DISCS : Identifier = Identifier :: vanilla_static ("creeper_drop_music_discs" ) ;
pub const CREEPER_IGNITERS : Identifier = Identifier :: vanilla_static ("creeper_igniters" ) ;
pub const CRIMSON_STEMS : Identifier = Identifier :: vanilla_static ("crimson_stems" ) ;
pub const CUSHIONS : Identifier = Identifier :: vanilla_static ("cushions" ) ;
pub const DAMPENS_VIBRATIONS : Identifier = Identifier :: vanilla_static ("dampens_vibrations" ) ;
pub const DARK_OAK_LOGS : Identifier = Identifier :: vanilla_static ("dark_oak_logs" ) ;
pub const DECORATED_POT_INGREDIENTS : Identifier = Identifier :: vanilla_static ("decorated_pot_ingredients" ) ;
pub const DECORATED_POT_SHERDS : Identifier = Identifier :: vanilla_static ("decorated_pot_sherds" ) ;
pub const DIAMOND_ORES : Identifier = Identifier :: vanilla_static ("diamond_ores" ) ;
pub const DIAMOND_TOOL_MATERIALS : Identifier = Identifier :: vanilla_static ("diamond_tool_materials" ) ;
pub const DIRT : Identifier = Identifier :: vanilla_static ("dirt" ) ;
pub const DOORS : Identifier = Identifier :: vanilla_static ("doors" ) ;
pub const DOUSES_CAMPFIRES : Identifier = Identifier :: vanilla_static ("douses_campfires" ) ;
pub const DROWNED_PREFERRED_WEAPONS : Identifier = Identifier :: vanilla_static ("drowned_preferred_weapons" ) ;
pub const DUPLICATES_ALLAYS : Identifier = Identifier :: vanilla_static ("duplicates_allays" ) ;
pub const DYES : Identifier = Identifier :: vanilla_static ("dyes" ) ;
pub const EGGS : Identifier = Identifier :: vanilla_static ("eggs" ) ;
pub const EMERALD_ORES : Identifier = Identifier :: vanilla_static ("emerald_ores" ) ;
pub const ENCHANTABLE_ARMOR : Identifier = Identifier :: vanilla_static ("enchantable/armor" ) ;
pub const ENCHANTABLE_BOW : Identifier = Identifier :: vanilla_static ("enchantable/bow" ) ;
pub const ENCHANTABLE_CHEST_ARMOR : Identifier = Identifier :: vanilla_static ("enchantable/chest_armor" ) ;
pub const ENCHANTABLE_CROSSBOW : Identifier = Identifier :: vanilla_static ("enchantable/crossbow" ) ;
pub const ENCHANTABLE_DURABILITY : Identifier = Identifier :: vanilla_static ("enchantable/durability" ) ;
pub const ENCHANTABLE_EQUIPPABLE : Identifier = Identifier :: vanilla_static ("enchantable/equippable" ) ;
pub const ENCHANTABLE_FIRE_ASPECT : Identifier = Identifier :: vanilla_static ("enchantable/fire_aspect" ) ;
pub const ENCHANTABLE_FISHING : Identifier = Identifier :: vanilla_static ("enchantable/fishing" ) ;
pub const ENCHANTABLE_FOOT_ARMOR : Identifier = Identifier :: vanilla_static ("enchantable/foot_armor" ) ;
pub const ENCHANTABLE_HEAD_ARMOR : Identifier = Identifier :: vanilla_static ("enchantable/head_armor" ) ;
pub const ENCHANTABLE_LEG_ARMOR : Identifier = Identifier :: vanilla_static ("enchantable/leg_armor" ) ;
pub const ENCHANTABLE_LUNGE : Identifier = Identifier :: vanilla_static ("enchantable/lunge" ) ;
pub const ENCHANTABLE_MACE : Identifier = Identifier :: vanilla_static ("enchantable/mace" ) ;
pub const ENCHANTABLE_MELEE_WEAPON : Identifier = Identifier :: vanilla_static ("enchantable/melee_weapon" ) ;
pub const ENCHANTABLE_MINING : Identifier = Identifier :: vanilla_static ("enchantable/mining" ) ;
pub const ENCHANTABLE_MINING_LOOT : Identifier = Identifier :: vanilla_static ("enchantable/mining_loot" ) ;
pub const ENCHANTABLE_SHARP_WEAPON : Identifier = Identifier :: vanilla_static ("enchantable/sharp_weapon" ) ;
pub const ENCHANTABLE_SWEEPING : Identifier = Identifier :: vanilla_static ("enchantable/sweeping" ) ;
pub const ENCHANTABLE_TRIDENT : Identifier = Identifier :: vanilla_static ("enchantable/trident" ) ;
pub const ENCHANTABLE_VANISHING : Identifier = Identifier :: vanilla_static ("enchantable/vanishing" ) ;
pub const ENCHANTABLE_WEAPON : Identifier = Identifier :: vanilla_static ("enchantable/weapon" ) ;
pub const EXTENDABLE_MAPS : Identifier = Identifier :: vanilla_static ("extendable_maps" ) ;
pub const FENCE_GATES : Identifier = Identifier :: vanilla_static ("fence_gates" ) ;
pub const FENCES : Identifier = Identifier :: vanilla_static ("fences" ) ;
pub const FISHES : Identifier = Identifier :: vanilla_static ("fishes" ) ;
pub const FLOWERS : Identifier = Identifier :: vanilla_static ("flowers" ) ;
pub const FOOT_ARMOR : Identifier = Identifier :: vanilla_static ("foot_armor" ) ;
pub const FOX_FOOD : Identifier = Identifier :: vanilla_static ("fox_food" ) ;
pub const FREEZE_IMMUNE_WEARABLES : Identifier = Identifier :: vanilla_static ("freeze_immune_wearables" ) ;
pub const FROG_FOOD : Identifier = Identifier :: vanilla_static ("frog_food" ) ;
pub const FURNACE_FUEL_BOTTOM_TAKEABLE : Identifier = Identifier :: vanilla_static ("furnace_fuel_bottom_takeable" ) ;
pub const FURNACE_MINECART_FUEL : Identifier = Identifier :: vanilla_static ("furnace_minecart_fuel" ) ;
pub const GAZE_DISGUISE_EQUIPMENT : Identifier = Identifier :: vanilla_static ("gaze_disguise_equipment" ) ;
pub const GLAZED_TERRACOTTA : Identifier = Identifier :: vanilla_static ("glazed_terracotta" ) ;
pub const GOAT_FOOD : Identifier = Identifier :: vanilla_static ("goat_food" ) ;
pub const GOLD_ORES : Identifier = Identifier :: vanilla_static ("gold_ores" ) ;
pub const GOLD_TOOL_MATERIALS : Identifier = Identifier :: vanilla_static ("gold_tool_materials" ) ;
pub const GRASS_BLOCKS : Identifier = Identifier :: vanilla_static ("grass_blocks" ) ;
pub const HANGING_SIGNS : Identifier = Identifier :: vanilla_static ("hanging_signs" ) ;
pub const HAPPY_GHAST_FOOD : Identifier = Identifier :: vanilla_static ("happy_ghast_food" ) ;
pub const HAPPY_GHAST_TEMPT_ITEMS : Identifier = Identifier :: vanilla_static ("happy_ghast_tempt_items" ) ;
pub const HARNESSES : Identifier = Identifier :: vanilla_static ("harnesses" ) ;
pub const HEAD_ARMOR : Identifier = Identifier :: vanilla_static ("head_armor" ) ;
pub const HOES : Identifier = Identifier :: vanilla_static ("hoes" ) ;
pub const HOGLIN_FOOD : Identifier = Identifier :: vanilla_static ("hoglin_food" ) ;
pub const HORSE_FOOD : Identifier = Identifier :: vanilla_static ("horse_food" ) ;
pub const HORSE_TEMPT_ITEMS : Identifier = Identifier :: vanilla_static ("horse_tempt_items" ) ;
pub const IGNORED_BY_PIGLIN_BABIES : Identifier = Identifier :: vanilla_static ("ignored_by_piglin_babies" ) ;
pub const IRON_ORES : Identifier = Identifier :: vanilla_static ("iron_ores" ) ;
pub const IRON_TOOL_MATERIALS : Identifier = Identifier :: vanilla_static ("iron_tool_materials" ) ;
pub const JUNGLE_LOGS : Identifier = Identifier :: vanilla_static ("jungle_logs" ) ;
pub const LANTERNS : Identifier = Identifier :: vanilla_static ("lanterns" ) ;
pub const LAPIS_ORES : Identifier = Identifier :: vanilla_static ("lapis_ores" ) ;
pub const LEAVES : Identifier = Identifier :: vanilla_static ("leaves" ) ;
pub const LECTERN_BOOKS : Identifier = Identifier :: vanilla_static ("lectern_books" ) ;
pub const LEG_ARMOR : Identifier = Identifier :: vanilla_static ("leg_armor" ) ;
pub const LIGHTNING_RODS : Identifier = Identifier :: vanilla_static ("lightning_rods" ) ;
pub const LLAMA_FOOD : Identifier = Identifier :: vanilla_static ("llama_food" ) ;
pub const LLAMA_TEMPT_ITEMS : Identifier = Identifier :: vanilla_static ("llama_tempt_items" ) ;
pub const LOGS : Identifier = Identifier :: vanilla_static ("logs" ) ;
pub const LOGS_THAT_BURN : Identifier = Identifier :: vanilla_static ("logs_that_burn" ) ;
pub const LOOM_DYES : Identifier = Identifier :: vanilla_static ("loom_dyes" ) ;
pub const LOOM_PATTERNS : Identifier = Identifier :: vanilla_static ("loom_patterns" ) ;
pub const MANGROVE_LOGS : Identifier = Identifier :: vanilla_static ("mangrove_logs" ) ;
pub const MAP_INVISIBILITY_EQUIPMENT : Identifier = Identifier :: vanilla_static ("map_invisibility_equipment" ) ;
pub const MEAT : Identifier = Identifier :: vanilla_static ("meat" ) ;
pub const METAL_NUGGETS : Identifier = Identifier :: vanilla_static ("metal_nuggets" ) ;
pub const MOSS_BLOCKS : Identifier = Identifier :: vanilla_static ("moss_blocks" ) ;
pub const MUD : Identifier = Identifier :: vanilla_static ("mud" ) ;
pub const MUSHROOMS : Identifier = Identifier :: vanilla_static ("mushrooms" ) ;
pub const NAUTILUS_BUCKET_FOOD : Identifier = Identifier :: vanilla_static ("nautilus_bucket_food" ) ;
pub const NAUTILUS_FOOD : Identifier = Identifier :: vanilla_static ("nautilus_food" ) ;
pub const NAUTILUS_TAMING_ITEMS : Identifier = Identifier :: vanilla_static ("nautilus_taming_items" ) ;
pub const NETHERITE_TOOL_MATERIALS : Identifier = Identifier :: vanilla_static ("netherite_tool_materials" ) ;
pub const NON_FLAMMABLE_WOOD : Identifier = Identifier :: vanilla_static ("non_flammable_wood" ) ;
pub const NOTEBLOCK_TOP_INSTRUMENTS : Identifier = Identifier :: vanilla_static ("noteblock_top_instruments" ) ;
pub const OAK_LOGS : Identifier = Identifier :: vanilla_static ("oak_logs" ) ;
pub const OCELOT_FOOD : Identifier = Identifier :: vanilla_static ("ocelot_food" ) ;
pub const ORES : Identifier = Identifier :: vanilla_static ("ores" ) ;
pub const PALE_OAK_LOGS : Identifier = Identifier :: vanilla_static ("pale_oak_logs" ) ;
pub const PANDA_EATS_FROM_GROUND : Identifier = Identifier :: vanilla_static ("panda_eats_from_ground" ) ;
pub const PANDA_FOOD : Identifier = Identifier :: vanilla_static ("panda_food" ) ;
pub const PARROT_FOOD : Identifier = Identifier :: vanilla_static ("parrot_food" ) ;
pub const PARROT_POISONOUS_FOOD : Identifier = Identifier :: vanilla_static ("parrot_poisonous_food" ) ;
pub const PICKAXES : Identifier = Identifier :: vanilla_static ("pickaxes" ) ;
pub const PIG_FOOD : Identifier = Identifier :: vanilla_static ("pig_food" ) ;
pub const PIGLIN_FOOD : Identifier = Identifier :: vanilla_static ("piglin_food" ) ;
pub const PIGLIN_LOVED : Identifier = Identifier :: vanilla_static ("piglin_loved" ) ;
pub const PIGLIN_PREFERRED_WEAPONS : Identifier = Identifier :: vanilla_static ("piglin_preferred_weapons" ) ;
pub const PIGLIN_REPELLENTS : Identifier = Identifier :: vanilla_static ("piglin_repellents" ) ;
pub const PIGLIN_SAFE_ARMOR : Identifier = Identifier :: vanilla_static ("piglin_safe_armor" ) ;
pub const PILLAGER_PREFERRED_WEAPONS : Identifier = Identifier :: vanilla_static ("pillager_preferred_weapons" ) ;
pub const PLANKS : Identifier = Identifier :: vanilla_static ("planks" ) ;
pub const POPLAR_LOGS : Identifier = Identifier :: vanilla_static ("poplar_logs" ) ;
pub const RABBIT_FOOD : Identifier = Identifier :: vanilla_static ("rabbit_food" ) ;
pub const RAILS : Identifier = Identifier :: vanilla_static ("rails" ) ;
pub const REDSTONE_ORES : Identifier = Identifier :: vanilla_static ("redstone_ores" ) ;
pub const REPAIRS_CHAIN_ARMOR : Identifier = Identifier :: vanilla_static ("repairs_chain_armor" ) ;
pub const REPAIRS_COPPER_ARMOR : Identifier = Identifier :: vanilla_static ("repairs_copper_armor" ) ;
pub const REPAIRS_DIAMOND_ARMOR : Identifier = Identifier :: vanilla_static ("repairs_diamond_armor" ) ;
pub const REPAIRS_GOLD_ARMOR : Identifier = Identifier :: vanilla_static ("repairs_gold_armor" ) ;
pub const REPAIRS_IRON_ARMOR : Identifier = Identifier :: vanilla_static ("repairs_iron_armor" ) ;
pub const REPAIRS_LEATHER_ARMOR : Identifier = Identifier :: vanilla_static ("repairs_leather_armor" ) ;
pub const REPAIRS_NETHERITE_ARMOR : Identifier = Identifier :: vanilla_static ("repairs_netherite_armor" ) ;
pub const REPAIRS_TURTLE_HELMET : Identifier = Identifier :: vanilla_static ("repairs_turtle_helmet" ) ;
pub const REPAIRS_WOLF_ARMOR : Identifier = Identifier :: vanilla_static ("repairs_wolf_armor" ) ;
pub const SAND : Identifier = Identifier :: vanilla_static ("sand" ) ;
pub const SAPLINGS : Identifier = Identifier :: vanilla_static ("saplings" ) ;
pub const SHEARABLE_FROM_COPPER_GOLEM : Identifier = Identifier :: vanilla_static ("shearable_from_copper_golem" ) ;
pub const SHEEP_FOOD : Identifier = Identifier :: vanilla_static ("sheep_food" ) ;
pub const SHOVELS : Identifier = Identifier :: vanilla_static ("shovels" ) ;
pub const SHULKER_BOXES : Identifier = Identifier :: vanilla_static ("shulker_boxes" ) ;
pub const SIGNS : Identifier = Identifier :: vanilla_static ("signs" ) ;
pub const SKELETON_PREFERRED_WEAPONS : Identifier = Identifier :: vanilla_static ("skeleton_preferred_weapons" ) ;
pub const SKULLS : Identifier = Identifier :: vanilla_static ("skulls" ) ;
pub const SLABS : Identifier = Identifier :: vanilla_static ("slabs" ) ;
pub const SMALL_FLOWERS : Identifier = Identifier :: vanilla_static ("small_flowers" ) ;
pub const SMELTS_TO_GLASS : Identifier = Identifier :: vanilla_static ("smelts_to_glass" ) ;
pub const SNIFFER_FOOD : Identifier = Identifier :: vanilla_static ("sniffer_food" ) ;
pub const SOUL_FIRE_BASE_BLOCKS : Identifier = Identifier :: vanilla_static ("soul_fire_base_blocks" ) ;
pub const SPEARS : Identifier = Identifier :: vanilla_static ("spears" ) ;
pub const SPRUCE_LOGS : Identifier = Identifier :: vanilla_static ("spruce_logs" ) ;
pub const STAIRS : Identifier = Identifier :: vanilla_static ("stairs" ) ;
pub const STONE_BRICKS : Identifier = Identifier :: vanilla_static ("stone_bricks" ) ;
pub const STONE_BUTTONS : Identifier = Identifier :: vanilla_static ("stone_buttons" ) ;
pub const STONE_CRAFTING_MATERIALS : Identifier = Identifier :: vanilla_static ("stone_crafting_materials" ) ;
pub const STONE_TOOL_MATERIALS : Identifier = Identifier :: vanilla_static ("stone_tool_materials" ) ;
pub const STRIDER_FOOD : Identifier = Identifier :: vanilla_static ("strider_food" ) ;
pub const STRIDER_TEMPT_ITEMS : Identifier = Identifier :: vanilla_static ("strider_tempt_items" ) ;
pub const SULFUR_CUBE_ARCHETYPE_BOUNCY : Identifier = Identifier :: vanilla_static ("sulfur_cube_archetype/bouncy" ) ;
pub const SULFUR_CUBE_ARCHETYPE_EXPLOSIVE : Identifier = Identifier :: vanilla_static ("sulfur_cube_archetype/explosive" ) ;
pub const SULFUR_CUBE_ARCHETYPE_FAST_FLAT : Identifier = Identifier :: vanilla_static ("sulfur_cube_archetype/fast_flat" ) ;
pub const SULFUR_CUBE_ARCHETYPE_FAST_SLIDING : Identifier = Identifier :: vanilla_static ("sulfur_cube_archetype/fast_sliding" ) ;
pub const SULFUR_CUBE_ARCHETYPE_HIGH_RESISTANCE : Identifier = Identifier :: vanilla_static ("sulfur_cube_archetype/high_resistance" ) ;
pub const SULFUR_CUBE_ARCHETYPE_HOT : Identifier = Identifier :: vanilla_static ("sulfur_cube_archetype/hot" ) ;
pub const SULFUR_CUBE_ARCHETYPE_LIGHT : Identifier = Identifier :: vanilla_static ("sulfur_cube_archetype/light" ) ;
pub const SULFUR_CUBE_ARCHETYPE_REGULAR : Identifier = Identifier :: vanilla_static ("sulfur_cube_archetype/regular" ) ;
pub const SULFUR_CUBE_ARCHETYPE_SLOW_BOUNCY : Identifier = Identifier :: vanilla_static ("sulfur_cube_archetype/slow_bouncy" ) ;
pub const SULFUR_CUBE_ARCHETYPE_SLOW_FLAT : Identifier = Identifier :: vanilla_static ("sulfur_cube_archetype/slow_flat" ) ;
pub const SULFUR_CUBE_ARCHETYPE_SLOW_SLIDING : Identifier = Identifier :: vanilla_static ("sulfur_cube_archetype/slow_sliding" ) ;
pub const SULFUR_CUBE_ARCHETYPE_STICKY : Identifier = Identifier :: vanilla_static ("sulfur_cube_archetype/sticky" ) ;
pub const SULFUR_CUBE_FOOD : Identifier = Identifier :: vanilla_static ("sulfur_cube_food" ) ;
pub const SULFUR_CUBE_SWALLOWABLE : Identifier = Identifier :: vanilla_static ("sulfur_cube_swallowable" ) ;
pub const SWORDS : Identifier = Identifier :: vanilla_static ("swords" ) ;
pub const TERRACOTTA : Identifier = Identifier :: vanilla_static ("terracotta" ) ;
pub const TRAPDOORS : Identifier = Identifier :: vanilla_static ("trapdoors" ) ;
pub const TRIM_MATERIALS : Identifier = Identifier :: vanilla_static ("trim_materials" ) ;
pub const TRIMMABLE_ARMOR : Identifier = Identifier :: vanilla_static ("trimmable_armor" ) ;
pub const TURTLE_FOOD : Identifier = Identifier :: vanilla_static ("turtle_food" ) ;
pub const VILLAGER_PICKS_UP : Identifier = Identifier :: vanilla_static ("villager_picks_up" ) ;
pub const VILLAGER_PLANTABLE_SEEDS : Identifier = Identifier :: vanilla_static ("villager_plantable_seeds" ) ;
pub const WALLS : Identifier = Identifier :: vanilla_static ("walls" ) ;
pub const WARPED_STEMS : Identifier = Identifier :: vanilla_static ("warped_stems" ) ;
pub const WART_BLOCKS : Identifier = Identifier :: vanilla_static ("wart_blocks" ) ;
pub const WITHER_SKELETON_DISLIKED_WEAPONS : Identifier = Identifier :: vanilla_static ("wither_skeleton_disliked_weapons" ) ;
pub const WOLF_COLLAR_DYES : Identifier = Identifier :: vanilla_static ("wolf_collar_dyes" ) ;
pub const WOLF_FOOD : Identifier = Identifier :: vanilla_static ("wolf_food" ) ;
pub const WOODEN_BUTTONS : Identifier = Identifier :: vanilla_static ("wooden_buttons" ) ;
pub const WOODEN_DOORS : Identifier = Identifier :: vanilla_static ("wooden_doors" ) ;
pub const WOODEN_FENCES : Identifier = Identifier :: vanilla_static ("wooden_fences" ) ;
pub const WOODEN_PRESSURE_PLATES : Identifier = Identifier :: vanilla_static ("wooden_pressure_plates" ) ;
pub const WOODEN_SHELVES : Identifier = Identifier :: vanilla_static ("wooden_shelves" ) ;
pub const WOODEN_SLABS : Identifier = Identifier :: vanilla_static ("wooden_slabs" ) ;
pub const WOODEN_STAIRS : Identifier = Identifier :: vanilla_static ("wooden_stairs" ) ;
pub const WOODEN_TOOL_MATERIALS : Identifier = Identifier :: vanilla_static ("wooden_tool_materials" ) ;
pub const WOODEN_TRAPDOORS : Identifier = Identifier :: vanilla_static ("wooden_trapdoors" ) ;
pub const WOOL : Identifier = Identifier :: vanilla_static ("wool" ) ;
pub const WOOL_CARPETS : Identifier = Identifier :: vanilla_static ("wool_carpets" ) ;
pub const WOOL_SLABS : Identifier = Identifier :: vanilla_static ("wool_slabs" ) ;
pub const WOOL_STAIRS : Identifier = Identifier :: vanilla_static ("wool_stairs" ) ;
pub const ZOMBIE_HORSE_FOOD : Identifier = Identifier :: vanilla_static ("zombie_horse_food" ) ;
pub fn register_item_tags (registry : & mut ItemRegistry ) {registry . register_tag (Self :: ACACIA_LOGS ,
ACACIA_LOGS_TAG_LIST ) ;
registry . register_tag (Self :: ANVIL ,
ANVIL_TAG_LIST ) ;
registry . register_tag (Self :: ARMADILLO_FOOD ,
ARMADILLO_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: ARROWS ,
ARROWS_TAG_LIST ) ;
registry . register_tag (Self :: AXES ,
AXES_TAG_LIST ) ;
registry . register_tag (Self :: AXOLOTL_FOOD ,
AXOLOTL_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: BAMBOO_BLOCKS ,
BAMBOO_BLOCKS_TAG_LIST ) ;
registry . register_tag (Self :: BANNERS ,
BANNERS_TAG_LIST ) ;
registry . register_tag (Self :: BARS ,
BARS_TAG_LIST ) ;
registry . register_tag (Self :: BEACON_PAYMENT_ITEMS ,
BEACON_PAYMENT_ITEMS_TAG_LIST ) ;
registry . register_tag (Self :: BEDS ,
BEDS_TAG_LIST ) ;
registry . register_tag (Self :: BEE_FOOD ,
BEE_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: BIRCH_LOGS ,
BIRCH_LOGS_TAG_LIST ) ;
registry . register_tag (Self :: BOATS ,
BOATS_TAG_LIST ) ;
registry . register_tag (Self :: BOOK_CLONING_TARGET ,
BOOK_CLONING_TARGET_TAG_LIST ) ;
registry . register_tag (Self :: BOOKSHELF_BOOKS ,
BOOKSHELF_BOOKS_TAG_LIST ) ;
registry . register_tag (Self :: BREAKS_DECORATED_POTS ,
BREAKS_DECORATED_POTS_TAG_LIST ) ;
registry . register_tag (Self :: BREWING_POTION_INPUTS ,
BREWING_POTION_INPUTS_TAG_LIST ) ;
registry . register_tag (Self :: BUNDLES ,
BUNDLES_TAG_LIST ) ;
registry . register_tag (Self :: BUTTONS ,
BUTTONS_TAG_LIST ) ;
registry . register_tag (Self :: C_ANIMAL_FOODS ,
C_ANIMAL_FOODS_TAG_LIST ) ;
registry . register_tag (Self :: C_ARMORS ,
C_ARMORS_TAG_LIST ) ;
registry . register_tag (Self :: C_ARMORS_HORSE ,
C_ARMORS_HORSE_TAG_LIST ) ;
registry . register_tag (Self :: C_ARMORS_HUMANOID ,
C_ARMORS_HUMANOID_TAG_LIST ) ;
registry . register_tag (Self :: C_ARMORS_NAUTILUS ,
C_ARMORS_NAUTILUS_TAG_LIST ) ;
registry . register_tag (Self :: C_ARMORS_WOLF ,
C_ARMORS_WOLF_TAG_LIST ) ;
registry . register_tag (Self :: C_BARRELS ,
C_BARRELS_TAG_LIST ) ;
registry . register_tag (Self :: C_BARRELS_WOODEN ,
C_BARRELS_WOODEN_TAG_LIST ) ;
registry . register_tag (Self :: C_BARS ,
C_BARS_TAG_LIST ) ;
registry . register_tag (Self :: C_BARS_COPPER ,
C_BARS_COPPER_TAG_LIST ) ;
registry . register_tag (Self :: C_BARS_IRON ,
C_BARS_IRON_TAG_LIST ) ;
registry . register_tag (Self :: C_BONES ,
C_BONES_TAG_LIST ) ;
registry . register_tag (Self :: C_BOOKSHELVES ,
C_BOOKSHELVES_TAG_LIST ) ;
registry . register_tag (Self :: C_BRICKS ,
C_BRICKS_TAG_LIST ) ;
registry . register_tag (Self :: C_BRICKS_NETHER ,
C_BRICKS_NETHER_TAG_LIST ) ;
registry . register_tag (Self :: C_BRICKS_NORMAL ,
C_BRICKS_NORMAL_TAG_LIST ) ;
registry . register_tag (Self :: C_BRICKS_RESIN ,
C_BRICKS_RESIN_TAG_LIST ) ;
registry . register_tag (Self :: C_BUCKETS ,
C_BUCKETS_TAG_LIST ) ;
registry . register_tag (Self :: C_BUCKETS_EMPTY ,
C_BUCKETS_EMPTY_TAG_LIST ) ;
registry . register_tag (Self :: C_BUCKETS_ENTITY_DRY ,
C_BUCKETS_ENTITY_DRY_TAG_LIST ) ;
registry . register_tag (Self :: C_BUCKETS_ENTITY_WATER ,
C_BUCKETS_ENTITY_WATER_TAG_LIST ) ;
registry . register_tag (Self :: C_BUCKETS_LAVA ,
C_BUCKETS_LAVA_TAG_LIST ) ;
registry . register_tag (Self :: C_BUCKETS_MILK ,
C_BUCKETS_MILK_TAG_LIST ) ;
registry . register_tag (Self :: C_BUCKETS_POWDER_SNOW ,
C_BUCKETS_POWDER_SNOW_TAG_LIST ) ;
registry . register_tag (Self :: C_BUCKETS_WATER ,
C_BUCKETS_WATER_TAG_LIST ) ;
registry . register_tag (Self :: C_BUDDING_BLOCKS ,
C_BUDDING_BLOCKS_TAG_LIST ) ;
registry . register_tag (Self :: C_BUDS ,
C_BUDS_TAG_LIST ) ;
registry . register_tag (Self :: C_CHAINS ,
C_CHAINS_TAG_LIST ) ;
registry . register_tag (Self :: C_CHESTS ,
C_CHESTS_TAG_LIST ) ;
registry . register_tag (Self :: C_CHESTS_ENDER ,
C_CHESTS_ENDER_TAG_LIST ) ;
registry . register_tag (Self :: C_CHESTS_TRAPPED ,
C_CHESTS_TRAPPED_TAG_LIST ) ;
registry . register_tag (Self :: C_CHESTS_WOODEN ,
C_CHESTS_WOODEN_TAG_LIST ) ;
registry . register_tag (Self :: C_CLUMPS ,
C_CLUMPS_TAG_LIST ) ;
registry . register_tag (Self :: C_CLUMPS_RESIN ,
C_CLUMPS_RESIN_TAG_LIST ) ;
registry . register_tag (Self :: C_CLUSTERS ,
C_CLUSTERS_TAG_LIST ) ;
registry . register_tag (Self :: C_COBBLESTONES ,
C_COBBLESTONES_TAG_LIST ) ;
registry . register_tag (Self :: C_COBBLESTONES_DEEPSLATE ,
C_COBBLESTONES_DEEPSLATE_TAG_LIST ) ;
registry . register_tag (Self :: C_COBBLESTONES_INFESTED ,
C_COBBLESTONES_INFESTED_TAG_LIST ) ;
registry . register_tag (Self :: C_COBBLESTONES_MOSSY ,
C_COBBLESTONES_MOSSY_TAG_LIST ) ;
registry . register_tag (Self :: C_COBBLESTONES_NORMAL ,
C_COBBLESTONES_NORMAL_TAG_LIST ) ;
registry . register_tag (Self :: C_CONCRETE_POWDERS ,
C_CONCRETE_POWDERS_TAG_LIST ) ;
registry . register_tag (Self :: C_CONCRETES ,
C_CONCRETES_TAG_LIST ) ;
registry . register_tag (Self :: C_CROPS ,
C_CROPS_TAG_LIST ) ;
registry . register_tag (Self :: C_CROPS_BEETROOT ,
C_CROPS_BEETROOT_TAG_LIST ) ;
registry . register_tag (Self :: C_CROPS_CACTUS ,
C_CROPS_CACTUS_TAG_LIST ) ;
registry . register_tag (Self :: C_CROPS_CARROT ,
C_CROPS_CARROT_TAG_LIST ) ;
registry . register_tag (Self :: C_CROPS_COCOA_BEAN ,
C_CROPS_COCOA_BEAN_TAG_LIST ) ;
registry . register_tag (Self :: C_CROPS_MELON ,
C_CROPS_MELON_TAG_LIST ) ;
registry . register_tag (Self :: C_CROPS_NETHER_WART ,
C_CROPS_NETHER_WART_TAG_LIST ) ;
registry . register_tag (Self :: C_CROPS_POTATO ,
C_CROPS_POTATO_TAG_LIST ) ;
registry . register_tag (Self :: C_CROPS_PUMPKIN ,
C_CROPS_PUMPKIN_TAG_LIST ) ;
registry . register_tag (Self :: C_CROPS_SUGAR_CANE ,
C_CROPS_SUGAR_CANE_TAG_LIST ) ;
registry . register_tag (Self :: C_CROPS_WHEAT ,
C_CROPS_WHEAT_TAG_LIST ) ;
registry . register_tag (Self :: C_DRINK_CONTAINING_BOTTLE ,
C_DRINK_CONTAINING_BOTTLE_TAG_LIST ) ;
registry . register_tag (Self :: C_DRINK_CONTAINING_BUCKET ,
C_DRINK_CONTAINING_BUCKET_TAG_LIST ) ;
registry . register_tag (Self :: C_DRINKS ,
C_DRINKS_TAG_LIST ) ;
registry . register_tag (Self :: C_DRINKS_HONEY ,
C_DRINKS_HONEY_TAG_LIST ) ;
registry . register_tag (Self :: C_DRINKS_MAGIC ,
C_DRINKS_MAGIC_TAG_LIST ) ;
registry . register_tag (Self :: C_DRINKS_MILK ,
C_DRINKS_MILK_TAG_LIST ) ;
registry . register_tag (Self :: C_DRINKS_OMINOUS ,
C_DRINKS_OMINOUS_TAG_LIST ) ;
registry . register_tag (Self :: C_DRINKS_WATERY ,
C_DRINKS_WATERY_TAG_LIST ) ;
registry . register_tag (Self :: C_DUSTS ,
C_DUSTS_TAG_LIST ) ;
registry . register_tag (Self :: C_DUSTS_GLOWSTONE ,
C_DUSTS_GLOWSTONE_TAG_LIST ) ;
registry . register_tag (Self :: C_DUSTS_REDSTONE ,
C_DUSTS_REDSTONE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYEABLE ,
C_DYEABLE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYEABLE_DYNAMIC ,
C_DYEABLE_DYNAMIC_TAG_LIST ) ;
registry . register_tag (Self :: C_DYEABLE_SIMPLE ,
C_DYEABLE_SIMPLE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYEABLE_SIMPLE_REDYEABLE ,
C_DYEABLE_SIMPLE_REDYEABLE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYEABLE_SIMPLE_UNDYED ,
C_DYEABLE_SIMPLE_UNDYED_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED ,
C_DYED_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_BLACK ,
C_DYED_BLACK_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_BLUE ,
C_DYED_BLUE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_BROWN ,
C_DYED_BROWN_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_CYAN ,
C_DYED_CYAN_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_GRAY ,
C_DYED_GRAY_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_GREEN ,
C_DYED_GREEN_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_LIGHT_BLUE ,
C_DYED_LIGHT_BLUE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_LIGHT_GRAY ,
C_DYED_LIGHT_GRAY_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_LIME ,
C_DYED_LIME_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_MAGENTA ,
C_DYED_MAGENTA_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_ORANGE ,
C_DYED_ORANGE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_PINK ,
C_DYED_PINK_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_PURPLE ,
C_DYED_PURPLE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_RED ,
C_DYED_RED_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_WHITE ,
C_DYED_WHITE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYED_YELLOW ,
C_DYED_YELLOW_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES ,
C_DYES_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_BLACK ,
C_DYES_BLACK_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_BLUE ,
C_DYES_BLUE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_BROWN ,
C_DYES_BROWN_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_CYAN ,
C_DYES_CYAN_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_GRAY ,
C_DYES_GRAY_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_GREEN ,
C_DYES_GREEN_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_LIGHT_BLUE ,
C_DYES_LIGHT_BLUE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_LIGHT_GRAY ,
C_DYES_LIGHT_GRAY_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_LIME ,
C_DYES_LIME_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_MAGENTA ,
C_DYES_MAGENTA_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_ORANGE ,
C_DYES_ORANGE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_PINK ,
C_DYES_PINK_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_PURPLE ,
C_DYES_PURPLE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_RED ,
C_DYES_RED_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_WHITE ,
C_DYES_WHITE_TAG_LIST ) ;
registry . register_tag (Self :: C_DYES_YELLOW ,
C_DYES_YELLOW_TAG_LIST ) ;
registry . register_tag (Self :: C_EGGS ,
C_EGGS_TAG_LIST ) ;
registry . register_tag (Self :: C_ENCHANTABLES ,
C_ENCHANTABLES_TAG_LIST ) ;
registry . register_tag (Self :: C_END_STONES ,
C_END_STONES_TAG_LIST ) ;
registry . register_tag (Self :: C_ENDER_PEARLS ,
C_ENDER_PEARLS_TAG_LIST ) ;
registry . register_tag (Self :: C_FEATHERS ,
C_FEATHERS_TAG_LIST ) ;
registry . register_tag (Self :: C_FENCE_GATES ,
C_FENCE_GATES_TAG_LIST ) ;
registry . register_tag (Self :: C_FENCE_GATES_WOODEN ,
C_FENCE_GATES_WOODEN_TAG_LIST ) ;
registry . register_tag (Self :: C_FENCES ,
C_FENCES_TAG_LIST ) ;
registry . register_tag (Self :: C_FENCES_NETHER_BRICK ,
C_FENCES_NETHER_BRICK_TAG_LIST ) ;
registry . register_tag (Self :: C_FENCES_WOODEN ,
C_FENCES_WOODEN_TAG_LIST ) ;
registry . register_tag (Self :: C_FERTILIZERS ,
C_FERTILIZERS_TAG_LIST ) ;
registry . register_tag (Self :: C_FLOWERS ,
C_FLOWERS_TAG_LIST ) ;
registry . register_tag (Self :: C_FLOWERS_SMALL ,
C_FLOWERS_SMALL_TAG_LIST ) ;
registry . register_tag (Self :: C_FLOWERS_TALL ,
C_FLOWERS_TALL_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS ,
C_FOODS_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_BERRY ,
C_FOODS_BERRY_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_BREAD ,
C_FOODS_BREAD_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_COOKED_FISH ,
C_FOODS_COOKED_FISH_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_COOKED_MEAT ,
C_FOODS_COOKED_MEAT_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_COOKIE ,
C_FOODS_COOKIE_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_EDIBLE_WHEN_PLACED ,
C_FOODS_EDIBLE_WHEN_PLACED_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_FOOD_POISONING ,
C_FOODS_FOOD_POISONING_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_FRUIT ,
C_FOODS_FRUIT_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_GOLDEN ,
C_FOODS_GOLDEN_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_PIE ,
C_FOODS_PIE_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_RAW_FISH ,
C_FOODS_RAW_FISH_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_RAW_MEAT ,
C_FOODS_RAW_MEAT_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_SOUP ,
C_FOODS_SOUP_TAG_LIST ) ;
registry . register_tag (Self :: C_FOODS_VEGETABLE ,
C_FOODS_VEGETABLE_TAG_LIST ) ;
registry . register_tag (Self :: C_FROGLIGHTS ,
C_FROGLIGHTS_TAG_LIST ) ;
registry . register_tag (Self :: C_GEMS ,
C_GEMS_TAG_LIST ) ;
registry . register_tag (Self :: C_GEMS_AMETHYST ,
C_GEMS_AMETHYST_TAG_LIST ) ;
registry . register_tag (Self :: C_GEMS_DIAMOND ,
C_GEMS_DIAMOND_TAG_LIST ) ;
registry . register_tag (Self :: C_GEMS_EMERALD ,
C_GEMS_EMERALD_TAG_LIST ) ;
registry . register_tag (Self :: C_GEMS_LAPIS ,
C_GEMS_LAPIS_TAG_LIST ) ;
registry . register_tag (Self :: C_GEMS_PRISMARINE ,
C_GEMS_PRISMARINE_TAG_LIST ) ;
registry . register_tag (Self :: C_GEMS_QUARTZ ,
C_GEMS_QUARTZ_TAG_LIST ) ;
registry . register_tag (Self :: C_GLASS_BLOCKS ,
C_GLASS_BLOCKS_TAG_LIST ) ;
registry . register_tag (Self :: C_GLASS_BLOCKS_CHEAP ,
C_GLASS_BLOCKS_CHEAP_TAG_LIST ) ;
registry . register_tag (Self :: C_GLASS_BLOCKS_COLORLESS ,
C_GLASS_BLOCKS_COLORLESS_TAG_LIST ) ;
registry . register_tag (Self :: C_GLASS_BLOCKS_TINTED ,
C_GLASS_BLOCKS_TINTED_TAG_LIST ) ;
registry . register_tag (Self :: C_GLASS_PANES ,
C_GLASS_PANES_TAG_LIST ) ;
registry . register_tag (Self :: C_GLASS_PANES_COLORLESS ,
C_GLASS_PANES_COLORLESS_TAG_LIST ) ;
registry . register_tag (Self :: C_GLAZED_TERRACOTTAS ,
C_GLAZED_TERRACOTTAS_TAG_LIST ) ;
registry . register_tag (Self :: C_GRAVELS ,
C_GRAVELS_TAG_LIST ) ;
registry . register_tag (Self :: C_GUNPOWDERS ,
C_GUNPOWDERS_TAG_LIST ) ;
registry . register_tag (Self :: C_INGOTS ,
C_INGOTS_TAG_LIST ) ;
registry . register_tag (Self :: C_INGOTS_COPPER ,
C_INGOTS_COPPER_TAG_LIST ) ;
registry . register_tag (Self :: C_INGOTS_GOLD ,
C_INGOTS_GOLD_TAG_LIST ) ;
registry . register_tag (Self :: C_INGOTS_IRON ,
C_INGOTS_IRON_TAG_LIST ) ;
registry . register_tag (Self :: C_INGOTS_NETHERITE ,
C_INGOTS_NETHERITE_TAG_LIST ) ;
registry . register_tag (Self :: C_LEATHERS ,
C_LEATHERS_TAG_LIST ) ;
registry . register_tag (Self :: C_MUSHROOMS ,
C_MUSHROOMS_TAG_LIST ) ;
registry . register_tag (Self :: C_MUSIC_DISCS ,
C_MUSIC_DISCS_TAG_LIST ) ;
registry . register_tag (Self :: C_NATURAL_LOGS ,
C_NATURAL_LOGS_TAG_LIST ) ;
registry . register_tag (Self :: C_NATURAL_LOGS_NETHER ,
C_NATURAL_LOGS_NETHER_TAG_LIST ) ;
registry . register_tag (Self :: C_NATURAL_LOGS_OVERWORLD ,
C_NATURAL_LOGS_OVERWORLD_TAG_LIST ) ;
registry . register_tag (Self :: C_NATURAL_WOODS ,
C_NATURAL_WOODS_TAG_LIST ) ;
registry . register_tag (Self :: C_NETHER_STARS ,
C_NETHER_STARS_TAG_LIST ) ;
registry . register_tag (Self :: C_NETHERRACKS ,
C_NETHERRACKS_TAG_LIST ) ;
registry . register_tag (Self :: C_NUGGETS ,
C_NUGGETS_TAG_LIST ) ;
registry . register_tag (Self :: C_NUGGETS_COPPER ,
C_NUGGETS_COPPER_TAG_LIST ) ;
registry . register_tag (Self :: C_NUGGETS_GOLD ,
C_NUGGETS_GOLD_TAG_LIST ) ;
registry . register_tag (Self :: C_NUGGETS_IRON ,
C_NUGGETS_IRON_TAG_LIST ) ;
registry . register_tag (Self :: C_OBSIDIANS ,
C_OBSIDIANS_TAG_LIST ) ;
registry . register_tag (Self :: C_OBSIDIANS_CRYING ,
C_OBSIDIANS_CRYING_TAG_LIST ) ;
registry . register_tag (Self :: C_OBSIDIANS_NORMAL ,
C_OBSIDIANS_NORMAL_TAG_LIST ) ;
registry . register_tag (Self :: C_ORE_BEARING_GROUND_DEEPSLATE ,
C_ORE_BEARING_GROUND_DEEPSLATE_TAG_LIST ) ;
registry . register_tag (Self :: C_ORE_BEARING_GROUND_NETHERRACK ,
C_ORE_BEARING_GROUND_NETHERRACK_TAG_LIST ) ;
registry . register_tag (Self :: C_ORE_BEARING_GROUND_STONE ,
C_ORE_BEARING_GROUND_STONE_TAG_LIST ) ;
registry . register_tag (Self :: C_ORE_RATES_DENSE ,
C_ORE_RATES_DENSE_TAG_LIST ) ;
registry . register_tag (Self :: C_ORE_RATES_SINGULAR ,
C_ORE_RATES_SINGULAR_TAG_LIST ) ;
registry . register_tag (Self :: C_ORE_RATES_SPARSE ,
C_ORE_RATES_SPARSE_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES ,
C_ORES_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_COAL ,
C_ORES_COAL_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_COPPER ,
C_ORES_COPPER_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_DIAMOND ,
C_ORES_DIAMOND_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_EMERALD ,
C_ORES_EMERALD_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_GOLD ,
C_ORES_GOLD_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_IRON ,
C_ORES_IRON_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_LAPIS ,
C_ORES_LAPIS_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_NETHERITE_SCRAP ,
C_ORES_NETHERITE_SCRAP_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_QUARTZ ,
C_ORES_QUARTZ_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_REDSTONE ,
C_ORES_REDSTONE_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_IN_GROUND_DEEPSLATE ,
C_ORES_IN_GROUND_DEEPSLATE_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_IN_GROUND_NETHERRACK ,
C_ORES_IN_GROUND_NETHERRACK_TAG_LIST ) ;
registry . register_tag (Self :: C_ORES_IN_GROUND_STONE ,
C_ORES_IN_GROUND_STONE_TAG_LIST ) ;
registry . register_tag (Self :: C_PLAYER_WORKSTATIONS_CRAFTING_TABLES ,
C_PLAYER_WORKSTATIONS_CRAFTING_TABLES_TAG_LIST ) ;
registry . register_tag (Self :: C_PLAYER_WORKSTATIONS_FURNACES ,
C_PLAYER_WORKSTATIONS_FURNACES_TAG_LIST ) ;
registry . register_tag (Self :: C_POTIONS ,
C_POTIONS_TAG_LIST ) ;
registry . register_tag (Self :: C_POTIONS_BOTTLE ,
C_POTIONS_BOTTLE_TAG_LIST ) ;
registry . register_tag (Self :: C_PUMPKINS ,
C_PUMPKINS_TAG_LIST ) ;
registry . register_tag (Self :: C_PUMPKINS_CARVED ,
C_PUMPKINS_CARVED_TAG_LIST ) ;
registry . register_tag (Self :: C_PUMPKINS_JACK_O_LANTERNS ,
C_PUMPKINS_JACK_O_LANTERNS_TAG_LIST ) ;
registry . register_tag (Self :: C_PUMPKINS_NORMAL ,
C_PUMPKINS_NORMAL_TAG_LIST ) ;
registry . register_tag (Self :: C_RAW_MATERIALS ,
C_RAW_MATERIALS_TAG_LIST ) ;
registry . register_tag (Self :: C_RAW_MATERIALS_COPPER ,
C_RAW_MATERIALS_COPPER_TAG_LIST ) ;
registry . register_tag (Self :: C_RAW_MATERIALS_GOLD ,
C_RAW_MATERIALS_GOLD_TAG_LIST ) ;
registry . register_tag (Self :: C_RAW_MATERIALS_IRON ,
C_RAW_MATERIALS_IRON_TAG_LIST ) ;
registry . register_tag (Self :: C_RODS ,
C_RODS_TAG_LIST ) ;
registry . register_tag (Self :: C_RODS_BLAZE ,
C_RODS_BLAZE_TAG_LIST ) ;
registry . register_tag (Self :: C_RODS_BREEZE ,
C_RODS_BREEZE_TAG_LIST ) ;
registry . register_tag (Self :: C_RODS_WOODEN ,
C_RODS_WOODEN_TAG_LIST ) ;
registry . register_tag (Self :: C_SANDS ,
C_SANDS_TAG_LIST ) ;
registry . register_tag (Self :: C_SANDS_COLORLESS ,
C_SANDS_COLORLESS_TAG_LIST ) ;
registry . register_tag (Self :: C_SANDS_RED ,
C_SANDS_RED_TAG_LIST ) ;
registry . register_tag (Self :: C_SANDSTONE_BLOCKS ,
C_SANDSTONE_BLOCKS_TAG_LIST ) ;
registry . register_tag (Self :: C_SANDSTONE_RED_BLOCKS ,
C_SANDSTONE_RED_BLOCKS_TAG_LIST ) ;
registry . register_tag (Self :: C_SANDSTONE_RED_SLABS ,
C_SANDSTONE_RED_SLABS_TAG_LIST ) ;
registry . register_tag (Self :: C_SANDSTONE_RED_STAIRS ,
C_SANDSTONE_RED_STAIRS_TAG_LIST ) ;
registry . register_tag (Self :: C_SANDSTONE_SLABS ,
C_SANDSTONE_SLABS_TAG_LIST ) ;
registry . register_tag (Self :: C_SANDSTONE_STAIRS ,
C_SANDSTONE_STAIRS_TAG_LIST ) ;
registry . register_tag (Self :: C_SANDSTONE_UNCOLORED_BLOCKS ,
C_SANDSTONE_UNCOLORED_BLOCKS_TAG_LIST ) ;
registry . register_tag (Self :: C_SANDSTONE_UNCOLORED_SLABS ,
C_SANDSTONE_UNCOLORED_SLABS_TAG_LIST ) ;
registry . register_tag (Self :: C_SANDSTONE_UNCOLORED_STAIRS ,
C_SANDSTONE_UNCOLORED_STAIRS_TAG_LIST ) ;
registry . register_tag (Self :: C_SEEDS ,
C_SEEDS_TAG_LIST ) ;
registry . register_tag (Self :: C_SEEDS_BEETROOT ,
C_SEEDS_BEETROOT_TAG_LIST ) ;
registry . register_tag (Self :: C_SEEDS_MELON ,
C_SEEDS_MELON_TAG_LIST ) ;
registry . register_tag (Self :: C_SEEDS_PITCHER_PLANT ,
C_SEEDS_PITCHER_PLANT_TAG_LIST ) ;
registry . register_tag (Self :: C_SEEDS_PUMPKIN ,
C_SEEDS_PUMPKIN_TAG_LIST ) ;
registry . register_tag (Self :: C_SEEDS_TORCHFLOWER ,
C_SEEDS_TORCHFLOWER_TAG_LIST ) ;
registry . register_tag (Self :: C_SEEDS_WHEAT ,
C_SEEDS_WHEAT_TAG_LIST ) ;
registry . register_tag (Self :: C_SHULKER_BOXES ,
C_SHULKER_BOXES_TAG_LIST ) ;
registry . register_tag (Self :: C_SLIME_BALLS ,
C_SLIME_BALLS_TAG_LIST ) ;
registry . register_tag (Self :: C_STONES ,
C_STONES_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS ,
C_STORAGE_BLOCKS_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_BONE_MEAL ,
C_STORAGE_BLOCKS_BONE_MEAL_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_COAL ,
C_STORAGE_BLOCKS_COAL_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_COPPER ,
C_STORAGE_BLOCKS_COPPER_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_DIAMOND ,
C_STORAGE_BLOCKS_DIAMOND_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_DRIED_KELP ,
C_STORAGE_BLOCKS_DRIED_KELP_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_EMERALD ,
C_STORAGE_BLOCKS_EMERALD_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_GOLD ,
C_STORAGE_BLOCKS_GOLD_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_IRON ,
C_STORAGE_BLOCKS_IRON_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_LAPIS ,
C_STORAGE_BLOCKS_LAPIS_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_NETHERITE ,
C_STORAGE_BLOCKS_NETHERITE_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_RAW_COPPER ,
C_STORAGE_BLOCKS_RAW_COPPER_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_RAW_GOLD ,
C_STORAGE_BLOCKS_RAW_GOLD_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_RAW_IRON ,
C_STORAGE_BLOCKS_RAW_IRON_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_REDSTONE ,
C_STORAGE_BLOCKS_REDSTONE_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_RESIN ,
C_STORAGE_BLOCKS_RESIN_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_SLIME ,
C_STORAGE_BLOCKS_SLIME_TAG_LIST ) ;
registry . register_tag (Self :: C_STORAGE_BLOCKS_WHEAT ,
C_STORAGE_BLOCKS_WHEAT_TAG_LIST ) ;
registry . register_tag (Self :: C_STRINGS ,
C_STRINGS_TAG_LIST ) ;
registry . register_tag (Self :: C_STRIPPED_LOGS ,
C_STRIPPED_LOGS_TAG_LIST ) ;
registry . register_tag (Self :: C_STRIPPED_WOODS ,
C_STRIPPED_WOODS_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS ,
C_TOOLS_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS_BOW ,
C_TOOLS_BOW_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS_BRUSH ,
C_TOOLS_BRUSH_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS_CROSSBOW ,
C_TOOLS_CROSSBOW_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS_FISHING_ROD ,
C_TOOLS_FISHING_ROD_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS_IGNITER ,
C_TOOLS_IGNITER_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS_MACE ,
C_TOOLS_MACE_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS_MELEE_WEAPON ,
C_TOOLS_MELEE_WEAPON_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS_MINING_TOOL ,
C_TOOLS_MINING_TOOL_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS_RANGED_WEAPON ,
C_TOOLS_RANGED_WEAPON_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS_SHEAR ,
C_TOOLS_SHEAR_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS_SHIELD ,
C_TOOLS_SHIELD_TAG_LIST ) ;
registry . register_tag (Self :: C_TOOLS_TRIDENT ,
C_TOOLS_TRIDENT_TAG_LIST ) ;
registry . register_tag (Self :: C_VILLAGER_JOB_SITES ,
C_VILLAGER_JOB_SITES_TAG_LIST ) ;
registry . register_tag (Self :: CAMEL_FOOD ,
CAMEL_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: CAMEL_HUSK_FOOD ,
CAMEL_HUSK_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: CANDLES ,
CANDLES_TAG_LIST ) ;
registry . register_tag (Self :: CAT_COLLAR_DYES ,
CAT_COLLAR_DYES_TAG_LIST ) ;
registry . register_tag (Self :: CAT_FOOD ,
CAT_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: CAULDRON_CAN_REMOVE_DYE ,
CAULDRON_CAN_REMOVE_DYE_TAG_LIST ) ;
registry . register_tag (Self :: CHAINS ,
CHAINS_TAG_LIST ) ;
registry . register_tag (Self :: CHERRY_LOGS ,
CHERRY_LOGS_TAG_LIST ) ;
registry . register_tag (Self :: CHEST_ARMOR ,
CHEST_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: CHEST_BOATS ,
CHEST_BOATS_TAG_LIST ) ;
registry . register_tag (Self :: CHICKEN_FOOD ,
CHICKEN_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: CLONABLE_MAPS ,
CLONABLE_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: CLUSTER_MAX_HARVESTABLES ,
CLUSTER_MAX_HARVESTABLES_TAG_LIST ) ;
registry . register_tag (Self :: COAL_ORES ,
COAL_ORES_TAG_LIST ) ;
registry . register_tag (Self :: COALS ,
COALS_TAG_LIST ) ;
registry . register_tag (Self :: COMPASSES ,
COMPASSES_TAG_LIST ) ;
registry . register_tag (Self :: COMPLETES_FIND_TREE_TUTORIAL ,
COMPLETES_FIND_TREE_TUTORIAL_TAG_LIST ) ;
registry . register_tag (Self :: CONCRETE ,
CONCRETE_TAG_LIST ) ;
registry . register_tag (Self :: CONCRETE_POWDERS ,
CONCRETE_POWDERS_TAG_LIST ) ;
registry . register_tag (Self :: CONCRETE_SLABS ,
CONCRETE_SLABS_TAG_LIST ) ;
registry . register_tag (Self :: CONCRETE_STAIRS ,
CONCRETE_STAIRS_TAG_LIST ) ;
registry . register_tag (Self :: COPPER ,
COPPER_TAG_LIST ) ;
registry . register_tag (Self :: COPPER_CHESTS ,
COPPER_CHESTS_TAG_LIST ) ;
registry . register_tag (Self :: COPPER_GOLEM_STATUES ,
COPPER_GOLEM_STATUES_TAG_LIST ) ;
registry . register_tag (Self :: COPPER_ORES ,
COPPER_ORES_TAG_LIST ) ;
registry . register_tag (Self :: COPPER_TOOL_MATERIALS ,
COPPER_TOOL_MATERIALS_TAG_LIST ) ;
registry . register_tag (Self :: COW_FOOD ,
COW_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: CREEPER_DROP_MUSIC_DISCS ,
CREEPER_DROP_MUSIC_DISCS_TAG_LIST ) ;
registry . register_tag (Self :: CREEPER_IGNITERS ,
CREEPER_IGNITERS_TAG_LIST ) ;
registry . register_tag (Self :: CRIMSON_STEMS ,
CRIMSON_STEMS_TAG_LIST ) ;
registry . register_tag (Self :: CUSHIONS ,
CUSHIONS_TAG_LIST ) ;
registry . register_tag (Self :: DAMPENS_VIBRATIONS ,
DAMPENS_VIBRATIONS_TAG_LIST ) ;
registry . register_tag (Self :: DARK_OAK_LOGS ,
DARK_OAK_LOGS_TAG_LIST ) ;
registry . register_tag (Self :: DECORATED_POT_INGREDIENTS ,
DECORATED_POT_INGREDIENTS_TAG_LIST ) ;
registry . register_tag (Self :: DECORATED_POT_SHERDS ,
DECORATED_POT_SHERDS_TAG_LIST ) ;
registry . register_tag (Self :: DIAMOND_ORES ,
DIAMOND_ORES_TAG_LIST ) ;
registry . register_tag (Self :: DIAMOND_TOOL_MATERIALS ,
DIAMOND_TOOL_MATERIALS_TAG_LIST ) ;
registry . register_tag (Self :: DIRT ,
DIRT_TAG_LIST ) ;
registry . register_tag (Self :: DOORS ,
DOORS_TAG_LIST ) ;
registry . register_tag (Self :: DOUSES_CAMPFIRES ,
DOUSES_CAMPFIRES_TAG_LIST ) ;
registry . register_tag (Self :: DROWNED_PREFERRED_WEAPONS ,
DROWNED_PREFERRED_WEAPONS_TAG_LIST ) ;
registry . register_tag (Self :: DUPLICATES_ALLAYS ,
DUPLICATES_ALLAYS_TAG_LIST ) ;
registry . register_tag (Self :: DYES ,
DYES_TAG_LIST ) ;
registry . register_tag (Self :: EGGS ,
EGGS_TAG_LIST ) ;
registry . register_tag (Self :: EMERALD_ORES ,
EMERALD_ORES_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_ARMOR ,
ENCHANTABLE_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_BOW ,
ENCHANTABLE_BOW_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_CHEST_ARMOR ,
ENCHANTABLE_CHEST_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_CROSSBOW ,
ENCHANTABLE_CROSSBOW_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_DURABILITY ,
ENCHANTABLE_DURABILITY_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_EQUIPPABLE ,
ENCHANTABLE_EQUIPPABLE_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_FIRE_ASPECT ,
ENCHANTABLE_FIRE_ASPECT_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_FISHING ,
ENCHANTABLE_FISHING_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_FOOT_ARMOR ,
ENCHANTABLE_FOOT_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_HEAD_ARMOR ,
ENCHANTABLE_HEAD_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_LEG_ARMOR ,
ENCHANTABLE_LEG_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_LUNGE ,
ENCHANTABLE_LUNGE_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_MACE ,
ENCHANTABLE_MACE_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_MELEE_WEAPON ,
ENCHANTABLE_MELEE_WEAPON_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_MINING ,
ENCHANTABLE_MINING_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_MINING_LOOT ,
ENCHANTABLE_MINING_LOOT_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_SHARP_WEAPON ,
ENCHANTABLE_SHARP_WEAPON_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_SWEEPING ,
ENCHANTABLE_SWEEPING_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_TRIDENT ,
ENCHANTABLE_TRIDENT_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_VANISHING ,
ENCHANTABLE_VANISHING_TAG_LIST ) ;
registry . register_tag (Self :: ENCHANTABLE_WEAPON ,
ENCHANTABLE_WEAPON_TAG_LIST ) ;
registry . register_tag (Self :: EXTENDABLE_MAPS ,
EXTENDABLE_MAPS_TAG_LIST ) ;
registry . register_tag (Self :: FENCE_GATES ,
FENCE_GATES_TAG_LIST ) ;
registry . register_tag (Self :: FENCES ,
FENCES_TAG_LIST ) ;
registry . register_tag (Self :: FISHES ,
FISHES_TAG_LIST ) ;
registry . register_tag (Self :: FLOWERS ,
FLOWERS_TAG_LIST ) ;
registry . register_tag (Self :: FOOT_ARMOR ,
FOOT_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: FOX_FOOD ,
FOX_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: FREEZE_IMMUNE_WEARABLES ,
FREEZE_IMMUNE_WEARABLES_TAG_LIST ) ;
registry . register_tag (Self :: FROG_FOOD ,
FROG_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: FURNACE_FUEL_BOTTOM_TAKEABLE ,
FURNACE_FUEL_BOTTOM_TAKEABLE_TAG_LIST ) ;
registry . register_tag (Self :: FURNACE_MINECART_FUEL ,
FURNACE_MINECART_FUEL_TAG_LIST ) ;
registry . register_tag (Self :: GAZE_DISGUISE_EQUIPMENT ,
GAZE_DISGUISE_EQUIPMENT_TAG_LIST ) ;
registry . register_tag (Self :: GLAZED_TERRACOTTA ,
GLAZED_TERRACOTTA_TAG_LIST ) ;
registry . register_tag (Self :: GOAT_FOOD ,
GOAT_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: GOLD_ORES ,
GOLD_ORES_TAG_LIST ) ;
registry . register_tag (Self :: GOLD_TOOL_MATERIALS ,
GOLD_TOOL_MATERIALS_TAG_LIST ) ;
registry . register_tag (Self :: GRASS_BLOCKS ,
GRASS_BLOCKS_TAG_LIST ) ;
registry . register_tag (Self :: HANGING_SIGNS ,
HANGING_SIGNS_TAG_LIST ) ;
registry . register_tag (Self :: HAPPY_GHAST_FOOD ,
HAPPY_GHAST_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: HAPPY_GHAST_TEMPT_ITEMS ,
HAPPY_GHAST_TEMPT_ITEMS_TAG_LIST ) ;
registry . register_tag (Self :: HARNESSES ,
HARNESSES_TAG_LIST ) ;
registry . register_tag (Self :: HEAD_ARMOR ,
HEAD_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: HOES ,
HOES_TAG_LIST ) ;
registry . register_tag (Self :: HOGLIN_FOOD ,
HOGLIN_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: HORSE_FOOD ,
HORSE_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: HORSE_TEMPT_ITEMS ,
HORSE_TEMPT_ITEMS_TAG_LIST ) ;
registry . register_tag (Self :: IGNORED_BY_PIGLIN_BABIES ,
IGNORED_BY_PIGLIN_BABIES_TAG_LIST ) ;
registry . register_tag (Self :: IRON_ORES ,
IRON_ORES_TAG_LIST ) ;
registry . register_tag (Self :: IRON_TOOL_MATERIALS ,
IRON_TOOL_MATERIALS_TAG_LIST ) ;
registry . register_tag (Self :: JUNGLE_LOGS ,
JUNGLE_LOGS_TAG_LIST ) ;
registry . register_tag (Self :: LANTERNS ,
LANTERNS_TAG_LIST ) ;
registry . register_tag (Self :: LAPIS_ORES ,
LAPIS_ORES_TAG_LIST ) ;
registry . register_tag (Self :: LEAVES ,
LEAVES_TAG_LIST ) ;
registry . register_tag (Self :: LECTERN_BOOKS ,
LECTERN_BOOKS_TAG_LIST ) ;
registry . register_tag (Self :: LEG_ARMOR ,
LEG_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: LIGHTNING_RODS ,
LIGHTNING_RODS_TAG_LIST ) ;
registry . register_tag (Self :: LLAMA_FOOD ,
LLAMA_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: LLAMA_TEMPT_ITEMS ,
LLAMA_TEMPT_ITEMS_TAG_LIST ) ;
registry . register_tag (Self :: LOGS ,
LOGS_TAG_LIST ) ;
registry . register_tag (Self :: LOGS_THAT_BURN ,
LOGS_THAT_BURN_TAG_LIST ) ;
registry . register_tag (Self :: LOOM_DYES ,
LOOM_DYES_TAG_LIST ) ;
registry . register_tag (Self :: LOOM_PATTERNS ,
LOOM_PATTERNS_TAG_LIST ) ;
registry . register_tag (Self :: MANGROVE_LOGS ,
MANGROVE_LOGS_TAG_LIST ) ;
registry . register_tag (Self :: MAP_INVISIBILITY_EQUIPMENT ,
MAP_INVISIBILITY_EQUIPMENT_TAG_LIST ) ;
registry . register_tag (Self :: MEAT ,
MEAT_TAG_LIST ) ;
registry . register_tag (Self :: METAL_NUGGETS ,
METAL_NUGGETS_TAG_LIST ) ;
registry . register_tag (Self :: MOSS_BLOCKS ,
MOSS_BLOCKS_TAG_LIST ) ;
registry . register_tag (Self :: MUD ,
MUD_TAG_LIST ) ;
registry . register_tag (Self :: MUSHROOMS ,
MUSHROOMS_TAG_LIST ) ;
registry . register_tag (Self :: NAUTILUS_BUCKET_FOOD ,
NAUTILUS_BUCKET_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: NAUTILUS_FOOD ,
NAUTILUS_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: NAUTILUS_TAMING_ITEMS ,
NAUTILUS_TAMING_ITEMS_TAG_LIST ) ;
registry . register_tag (Self :: NETHERITE_TOOL_MATERIALS ,
NETHERITE_TOOL_MATERIALS_TAG_LIST ) ;
registry . register_tag (Self :: NON_FLAMMABLE_WOOD ,
NON_FLAMMABLE_WOOD_TAG_LIST ) ;
registry . register_tag (Self :: NOTEBLOCK_TOP_INSTRUMENTS ,
NOTEBLOCK_TOP_INSTRUMENTS_TAG_LIST ) ;
registry . register_tag (Self :: OAK_LOGS ,
OAK_LOGS_TAG_LIST ) ;
registry . register_tag (Self :: OCELOT_FOOD ,
OCELOT_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: ORES ,
ORES_TAG_LIST ) ;
registry . register_tag (Self :: PALE_OAK_LOGS ,
PALE_OAK_LOGS_TAG_LIST ) ;
registry . register_tag (Self :: PANDA_EATS_FROM_GROUND ,
PANDA_EATS_FROM_GROUND_TAG_LIST ) ;
registry . register_tag (Self :: PANDA_FOOD ,
PANDA_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: PARROT_FOOD ,
PARROT_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: PARROT_POISONOUS_FOOD ,
PARROT_POISONOUS_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: PICKAXES ,
PICKAXES_TAG_LIST ) ;
registry . register_tag (Self :: PIG_FOOD ,
PIG_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: PIGLIN_FOOD ,
PIGLIN_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: PIGLIN_LOVED ,
PIGLIN_LOVED_TAG_LIST ) ;
registry . register_tag (Self :: PIGLIN_PREFERRED_WEAPONS ,
PIGLIN_PREFERRED_WEAPONS_TAG_LIST ) ;
registry . register_tag (Self :: PIGLIN_REPELLENTS ,
PIGLIN_REPELLENTS_TAG_LIST ) ;
registry . register_tag (Self :: PIGLIN_SAFE_ARMOR ,
PIGLIN_SAFE_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: PILLAGER_PREFERRED_WEAPONS ,
PILLAGER_PREFERRED_WEAPONS_TAG_LIST ) ;
registry . register_tag (Self :: PLANKS ,
PLANKS_TAG_LIST ) ;
registry . register_tag (Self :: POPLAR_LOGS ,
POPLAR_LOGS_TAG_LIST ) ;
registry . register_tag (Self :: RABBIT_FOOD ,
RABBIT_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: RAILS ,
RAILS_TAG_LIST ) ;
registry . register_tag (Self :: REDSTONE_ORES ,
REDSTONE_ORES_TAG_LIST ) ;
registry . register_tag (Self :: REPAIRS_CHAIN_ARMOR ,
REPAIRS_CHAIN_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: REPAIRS_COPPER_ARMOR ,
REPAIRS_COPPER_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: REPAIRS_DIAMOND_ARMOR ,
REPAIRS_DIAMOND_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: REPAIRS_GOLD_ARMOR ,
REPAIRS_GOLD_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: REPAIRS_IRON_ARMOR ,
REPAIRS_IRON_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: REPAIRS_LEATHER_ARMOR ,
REPAIRS_LEATHER_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: REPAIRS_NETHERITE_ARMOR ,
REPAIRS_NETHERITE_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: REPAIRS_TURTLE_HELMET ,
REPAIRS_TURTLE_HELMET_TAG_LIST ) ;
registry . register_tag (Self :: REPAIRS_WOLF_ARMOR ,
REPAIRS_WOLF_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: SAND ,
SAND_TAG_LIST ) ;
registry . register_tag (Self :: SAPLINGS ,
SAPLINGS_TAG_LIST ) ;
registry . register_tag (Self :: SHEARABLE_FROM_COPPER_GOLEM ,
SHEARABLE_FROM_COPPER_GOLEM_TAG_LIST ) ;
registry . register_tag (Self :: SHEEP_FOOD ,
SHEEP_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: SHOVELS ,
SHOVELS_TAG_LIST ) ;
registry . register_tag (Self :: SHULKER_BOXES ,
SHULKER_BOXES_TAG_LIST ) ;
registry . register_tag (Self :: SIGNS ,
SIGNS_TAG_LIST ) ;
registry . register_tag (Self :: SKELETON_PREFERRED_WEAPONS ,
SKELETON_PREFERRED_WEAPONS_TAG_LIST ) ;
registry . register_tag (Self :: SKULLS ,
SKULLS_TAG_LIST ) ;
registry . register_tag (Self :: SLABS ,
SLABS_TAG_LIST ) ;
registry . register_tag (Self :: SMALL_FLOWERS ,
SMALL_FLOWERS_TAG_LIST ) ;
registry . register_tag (Self :: SMELTS_TO_GLASS ,
SMELTS_TO_GLASS_TAG_LIST ) ;
registry . register_tag (Self :: SNIFFER_FOOD ,
SNIFFER_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: SOUL_FIRE_BASE_BLOCKS ,
SOUL_FIRE_BASE_BLOCKS_TAG_LIST ) ;
registry . register_tag (Self :: SPEARS ,
SPEARS_TAG_LIST ) ;
registry . register_tag (Self :: SPRUCE_LOGS ,
SPRUCE_LOGS_TAG_LIST ) ;
registry . register_tag (Self :: STAIRS ,
STAIRS_TAG_LIST ) ;
registry . register_tag (Self :: STONE_BRICKS ,
STONE_BRICKS_TAG_LIST ) ;
registry . register_tag (Self :: STONE_BUTTONS ,
STONE_BUTTONS_TAG_LIST ) ;
registry . register_tag (Self :: STONE_CRAFTING_MATERIALS ,
STONE_CRAFTING_MATERIALS_TAG_LIST ) ;
registry . register_tag (Self :: STONE_TOOL_MATERIALS ,
STONE_TOOL_MATERIALS_TAG_LIST ) ;
registry . register_tag (Self :: STRIDER_FOOD ,
STRIDER_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: STRIDER_TEMPT_ITEMS ,
STRIDER_TEMPT_ITEMS_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_ARCHETYPE_BOUNCY ,
SULFUR_CUBE_ARCHETYPE_BOUNCY_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_ARCHETYPE_EXPLOSIVE ,
SULFUR_CUBE_ARCHETYPE_EXPLOSIVE_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_ARCHETYPE_FAST_FLAT ,
SULFUR_CUBE_ARCHETYPE_FAST_FLAT_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_ARCHETYPE_FAST_SLIDING ,
SULFUR_CUBE_ARCHETYPE_FAST_SLIDING_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_ARCHETYPE_HIGH_RESISTANCE ,
SULFUR_CUBE_ARCHETYPE_HIGH_RESISTANCE_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_ARCHETYPE_HOT ,
SULFUR_CUBE_ARCHETYPE_HOT_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_ARCHETYPE_LIGHT ,
SULFUR_CUBE_ARCHETYPE_LIGHT_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_ARCHETYPE_REGULAR ,
SULFUR_CUBE_ARCHETYPE_REGULAR_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_ARCHETYPE_SLOW_BOUNCY ,
SULFUR_CUBE_ARCHETYPE_SLOW_BOUNCY_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_ARCHETYPE_SLOW_FLAT ,
SULFUR_CUBE_ARCHETYPE_SLOW_FLAT_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_ARCHETYPE_SLOW_SLIDING ,
SULFUR_CUBE_ARCHETYPE_SLOW_SLIDING_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_ARCHETYPE_STICKY ,
SULFUR_CUBE_ARCHETYPE_STICKY_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_FOOD ,
SULFUR_CUBE_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: SULFUR_CUBE_SWALLOWABLE ,
SULFUR_CUBE_SWALLOWABLE_TAG_LIST ) ;
registry . register_tag (Self :: SWORDS ,
SWORDS_TAG_LIST ) ;
registry . register_tag (Self :: TERRACOTTA ,
TERRACOTTA_TAG_LIST ) ;
registry . register_tag (Self :: TRAPDOORS ,
TRAPDOORS_TAG_LIST ) ;
registry . register_tag (Self :: TRIM_MATERIALS ,
TRIM_MATERIALS_TAG_LIST ) ;
registry . register_tag (Self :: TRIMMABLE_ARMOR ,
TRIMMABLE_ARMOR_TAG_LIST ) ;
registry . register_tag (Self :: TURTLE_FOOD ,
TURTLE_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: VILLAGER_PICKS_UP ,
VILLAGER_PICKS_UP_TAG_LIST ) ;
registry . register_tag (Self :: VILLAGER_PLANTABLE_SEEDS ,
VILLAGER_PLANTABLE_SEEDS_TAG_LIST ) ;
registry . register_tag (Self :: WALLS ,
WALLS_TAG_LIST ) ;
registry . register_tag (Self :: WARPED_STEMS ,
WARPED_STEMS_TAG_LIST ) ;
registry . register_tag (Self :: WART_BLOCKS ,
WART_BLOCKS_TAG_LIST ) ;
registry . register_tag (Self :: WITHER_SKELETON_DISLIKED_WEAPONS ,
WITHER_SKELETON_DISLIKED_WEAPONS_TAG_LIST ) ;
registry . register_tag (Self :: WOLF_COLLAR_DYES ,
WOLF_COLLAR_DYES_TAG_LIST ) ;
registry . register_tag (Self :: WOLF_FOOD ,
WOLF_FOOD_TAG_LIST ) ;
registry . register_tag (Self :: WOODEN_BUTTONS ,
WOODEN_BUTTONS_TAG_LIST ) ;
registry . register_tag (Self :: WOODEN_DOORS ,
WOODEN_DOORS_TAG_LIST ) ;
registry . register_tag (Self :: WOODEN_FENCES ,
WOODEN_FENCES_TAG_LIST ) ;
registry . register_tag (Self :: WOODEN_PRESSURE_PLATES ,
WOODEN_PRESSURE_PLATES_TAG_LIST ) ;
registry . register_tag (Self :: WOODEN_SHELVES ,
WOODEN_SHELVES_TAG_LIST ) ;
registry . register_tag (Self :: WOODEN_SLABS ,
WOODEN_SLABS_TAG_LIST ) ;
registry . register_tag (Self :: WOODEN_STAIRS ,
WOODEN_STAIRS_TAG_LIST ) ;
registry . register_tag (Self :: WOODEN_TOOL_MATERIALS ,
WOODEN_TOOL_MATERIALS_TAG_LIST ) ;
registry . register_tag (Self :: WOODEN_TRAPDOORS ,
WOODEN_TRAPDOORS_TAG_LIST ) ;
registry . register_tag (Self :: WOOL ,
WOOL_TAG_LIST ) ;
registry . register_tag (Self :: WOOL_CARPETS ,
WOOL_CARPETS_TAG_LIST ) ;
registry . register_tag (Self :: WOOL_SLABS ,
WOOL_SLABS_TAG_LIST ) ;
registry . register_tag (Self :: WOOL_STAIRS ,
WOOL_STAIRS_TAG_LIST ) ;
registry . register_tag (Self :: ZOMBIE_HORSE_FOOD ,
ZOMBIE_HORSE_FOOD_TAG_LIST ) ;
} } 