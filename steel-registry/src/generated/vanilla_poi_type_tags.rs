use crate :: poi :: PoiTypeRegistry ;
use crate :: TaggedRegistryExt ;
use steel_utils :: Identifier ;
static ACQUIRABLE_JOB_SITE_TAG_LIST : & [& str ] = & ["armorer" ,
"butcher" ,
"cartographer" ,
"cleric" ,
"farmer" ,
"fisherman" ,
"fletcher" ,
"leatherworker" ,
"librarian" ,
"mason" ,
"shepherd" ,
"toolsmith" ,
"weaponsmith" ] ;
static BEE_HOME_TAG_LIST : & [& str ] = & ["beehive" ,
"bee_nest" ] ;
static VILLAGE_TAG_LIST : & [& str ] = & ["armorer" ,
"butcher" ,
"cartographer" ,
"cleric" ,
"farmer" ,
"fisherman" ,
"fletcher" ,
"leatherworker" ,
"librarian" ,
"mason" ,
"shepherd" ,
"toolsmith" ,
"weaponsmith" ,
"home" ,
"meeting" ] ;
pub struct PoiTag {} impl PoiTag {pub const ACQUIRABLE_JOB_SITE : Identifier = Identifier :: vanilla_static ("acquirable_job_site" ) ;
pub const BEE_HOME : Identifier = Identifier :: vanilla_static ("bee_home" ) ;
pub const VILLAGE : Identifier = Identifier :: vanilla_static ("village" ) ;
pub fn register_poi_tags (registry : & mut PoiTypeRegistry ) {registry . register_tag (Self :: ACQUIRABLE_JOB_SITE ,
ACQUIRABLE_JOB_SITE_TAG_LIST ) ;
registry . register_tag (Self :: BEE_HOME ,
BEE_HOME_TAG_LIST ) ;
registry . register_tag (Self :: VILLAGE ,
VILLAGE_TAG_LIST ) ;
} } 