//! A development aid: the native build draws and plays the 2013 closed alpha's models, sounds,
//! voices and menu music when `g2-tools alpha DIR import` has decoded a copy of it on this
//! machine, to hold our own art against. The browser game never does. Without the cache
//! everything is our own, and the game plays the same either way.
//!
//! The cache is EA's content decoded on the player's machine. Nothing from it is part of
//! this project, and the mapping below names asset paths only.

use std::collections::BTreeMap;
use std::path::PathBuf;

use bevy::prelude::*;
use g2_sim::Def;

use crate::audio::{Cue, Gun, Sound};

/// Before `DefaultPlugins`: when there is an import, it becomes the `alpha://` asset source
/// and the `Cache` resource. Without one, nothing changes.
pub fn register(app: &mut App) {
    let Some(cache) = Cache::find() else { return };
    cache.source(app);
    app.insert_resource(cache);
}

/// The folder of the decoded copy. Names in it are relative, with slashes.
#[derive(Resource, Clone)]
pub struct Cache(pub PathBuf);

impl Cache {
    /// `$G2_ALPHA_CACHE`, else the importer's default folder; `None` when it holds no
    /// import (the client then runs on its own content), and always in a browser.
    pub fn find() -> Option<Cache> {
        if crate::platform::WEB {
            return None;
        }
        let cache = Cache(g2_frostbite::import::default_cache()?);
        cache.has("manifest.txt").then_some(cache)
    }

    /// Makes it the app's `alpha://`.
    pub fn source(&self, app: &mut App) {
        let root = self.0.to_string_lossy();
        app.register_asset_source("alpha", bevy::asset::io::AssetSourceBuilder::platform_default(&root, None));
    }

    pub fn has(&self, name: &str) -> bool {
        self.0.join(name).is_file()
    }

    /// A list, a layout or a sound, whole.
    pub fn read(&self, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.0.join(name)).ok()
    }

    /// Every file under a folder of it, by name, sorted.
    pub fn names(&self, folder: &str) -> Vec<String> {
        let files = g2_frostbite::disk::files(&self.0.join(folder)).unwrap_or_default();
        let name = |p: &PathBuf| Some(p.strip_prefix(&self.0).ok()?.to_string_lossy().replace('\\', "/"));
        files.iter().filter_map(name).collect()
    }
}

impl Cache {
    fn text(&self, name: &str) -> Option<String> {
        String::from_utf8(self.read(name)?).ok()
    }

    pub fn wav(&self, name: &str) -> Option<Wav> {
        read_wav(&self.read(name)?).map_err(|e| warn!("{name}: {e}")).ok()
    }

    /// The model for one of our defs: its path in the `alpha` asset source and its bounding
    /// box (min, max) from the importer's `models/bounds.txt`.
    pub fn model(&self, def: &Def, bounds: &BTreeMap<String, (Vec3, Vec3)>) -> Option<(String, (Vec3, Vec3))> {
        let rel = model_for(def.name)?;
        let asset = format!("_rts/art/{rel}");
        let b = *bounds.get(&asset)?;
        self.has(&format!("models/{asset}.glb")).then(|| (format!("models/{asset}.glb"), b))
    }

    /// The clips of the model drawn for `def`, from the import's `animations/` (see
    /// `g2_frostbite::import`): the skeleton's clip file in the `alpha` asset source and
    /// every clip as (index in that file, seconds, root-motion travel, name). `None` when
    /// the model has no animated skeleton (or the import predates animations).
    pub fn clips(&self, def: &Def) -> Option<(String, Vec<ClipInfo>)> {
        let model = format!("_rts/art/{}", model_for(def.name)?);
        let index = self.text("animations/index.txt")?;
        let skeleton = index.lines().find_map(|l| l.strip_prefix(&model)?.strip_prefix(' '))?;
        let list = self.text(&format!("animations/{skeleton}.txt"))?;
        let clips = list
            .lines()
            .filter_map(|l| {
                let mut it = l.splitn(4, ' ');
                Some(ClipInfo {
                    index: it.next()?.parse().ok()?,
                    seconds: it.next()?.parse().ok()?,
                    travel: it.next()?.parse().ok()?,
                    name: it.next()?.to_owned(),
                })
            })
            .collect();
        Some((format!("animations/{skeleton}.glb"), clips))
    }

    /// `models/bounds.txt`: asset path → (min, max).
    pub fn bounds(&self) -> BTreeMap<String, (Vec3, Vec3)> {
        let text = self.text("models/bounds.txt").unwrap_or_default();
        text.lines()
            .filter_map(|l| {
                let mut it = l.split(' ');
                let name = it.next()?.to_owned();
                let v: Vec<f32> = it.map(str::parse).collect::<Result<_, _>>().ok()?;
                (v.len() == 6).then(|| (name, (Vec3::new(v[0], v[1], v[2]), Vec3::new(v[3], v[4], v[5]))))
            })
            .collect()
    }

    /// Every variation of one sound asset (`<path>.wav` or `<path> N.wav`), in order.
    fn variations(&self, asset: &str) -> Vec<String> {
        let one = format!("{asset}.wav");
        if self.has(&one) {
            return vec![one];
        }
        (0..).map(|i| format!("{asset} {i}.wav")).take_while(|n| self.has(n)).collect()
    }
}

/// One of the alpha's clips in the import.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipInfo {
    pub index: usize,
    pub seconds: f32,
    /// How far its root motion carries the unit over one play (0 in place).
    pub travel: f32,
    pub name: String,
}

/// What a unit's or building's model shows, by what its sim entity is doing (`rig.rs`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Action {
    /// Standing, or a building at work. Units with no idle clip hold their bind pose.
    Idle,
    Moving,
    Attacking,
    Dying,
}

impl Action {
    pub const ALL: [Action; 4] = [Action::Idle, Action::Moving, Action::Attacking, Action::Dying];
}

/// The alpha's clip for each of a model's actions, by clip name: its controllers' names
/// say what each is for (`AtnA` attention, the standing idle; `Run`/`Mov` moving; `AtkA`
/// firing; `Die`; `Hvr` a helicopter's hover; a derrick's `Looping` pump). Soldiers of one
/// skeleton share the `RifleShared`/`RPGShared` runs and deaths, as the alpha's blueprints
/// do (`RifleShared_Die*` is reached from every rifle soldier's actor). `None` where the
/// alpha has no clip for it, or none worth playing: ground vehicles' `Mov` clips only rock
/// the chassis, and their wheels and turrets already follow the sim in `rig.rs`.
pub fn clip_for(def: &str, action: Action) -> Option<&'static str> {
    let def = stands_for(def);
    use Action::*;
    let rifle = |a: Action| match a {
        Moving => Some("RifleShared_RunFwd"),
        Dying => Some("RifleShared_DieA"),
        _ => None,
    };
    let rocket = |a: Action| match a {
        Moving => Some("RPGShared_RunFwd"),
        Dying => Some("RPGShared_DieA"),
        _ => None,
    };
    Some(match (def, action) {
        ("EU Recon Trooper", Idle) => "EU_RifleSoldier_AtnA",
        ("EU Recon Trooper", Attacking) => "EU_RifleSoldier_AtkA",
        ("EU Recon Trooper", a) => rifle(a)?,
        ("EU Rocket Trooper", Idle) => "EU_RocketSoldier_AtnA",
        ("EU Rocket Trooper", Attacking) => "EU_RocketSoldier_AtkA",
        ("EU Rocket Trooper", a) => rocket(a)?,
        ("APA Red Guard", Idle) => "AU_RifleSoldier_AtnA",
        ("APA Red Guard", Attacking) => "AU_RifleSoldier_AtkA",
        ("APA Red Guard", a) => rifle(a)?,
        ("APA Tank Hunter", Idle) => "AU_RocketSoldier_AtnA",
        ("APA Tank Hunter", Attacking) => "AU_RocketSoldier_AtkA",
        ("APA Tank Hunter", a) => rocket(a)?,
        ("GLA Rebel", Idle) => "GU_RebelSoldier_AtnA",
        ("GLA Rebel", Moving) => "GU_RebelSoldier_RunFwd1",
        ("GLA Rebel", Attacking) => "GU_RebelSoldier_AtkA",
        ("GLA Rebel", a) => rifle(a)?,
        ("GLA RPG Trooper", Idle) => "GU_LightRPGTrooper_AtnB",
        ("GLA RPG Trooper", Moving) => "GU_LightRPGTrooper_RunFwd1",
        ("GLA RPG Trooper", Attacking) => "GU_LightRPGTrooper_AtkA",
        ("GLA RPG Trooper", a) => rocket(a)?,
        ("EU Commando", Idle) => "EU_Commando_AtnA",
        ("EU Commando", Moving) => "EU_Commando_RunFwdA",
        ("EU Commando", Attacking) => "EU_Commando_AtkA",
        ("EU Commando", Dying) => "EU_Commando_DieA",
        ("APA Commando", Idle) => "AU_Commando_AtnA",
        ("APA Commando", Moving) => "AU_Commando_RunFwdA",
        ("APA Commando", Attacking) => "AU_Commando_AtkA",
        ("APA Commando", Dying) => "AU_Commando_DieA",
        ("GLA Agent", Idle) => "GU_Commando_AtnA",
        ("GLA Agent", Moving) => "GU_Commando_RunFwd",
        ("GLA Agent", Attacking) => "GU_Commando_AtkA",
        ("GLA Agent", Dying) => "GU_Commando_DieA",
        ("EU Sniper", Idle) => "EU_EliteSniperSoldier_AtnA",
        ("EU Sniper", Moving) => "EU_EliteSniperSoldier_Run0A",
        ("EU Sniper", Attacking) => "EU_EliteSniperSoldier_AtkA",
        ("EU Sniper", Dying) => "EU_EliteSniperSoldier_DieA",
        ("APA Saboteur", Idle) => "AU_Saboteur_AtnB",
        ("APA Saboteur", Moving) => "AU_Saboteur_RunFwd",
        ("APA Saboteur", Attacking) => "AU_Saboteur_AtkA",
        ("APA Saboteur", Dying) => "AU_Saboteur_DieA",
        ("GLA Worker", Idle) => "GU_ConstructionUnit_AtnA",
        ("GLA Worker", Moving) => "GU_ConstructionUnit_MovA",
        ("GLA Worker", Attacking) => "GU_ConstructionUnit_BldA",
        ("GLA Worker", Dying) => "GU_ConstructionUnit_DieA",
        ("EU Bulldozer", Attacking) => "EU_ConstructionUnit_BldA",
        ("APA Crane", Attacking) => "AU_ConstructionUnit_BldA",
        ("EU Harvester", Idle | Moving) => "EU_Harvester_Hvr1",
        ("EU Harvester", Attacking) => "EU_Harvester_PicA",
        ("EU Stealth Helicopter", Idle | Moving) => "EU_HeavyRocketHelo_Hvr1",
        ("EU Stealth Helicopter", Attacking) => "EU_HeavyRocketHelo_Atka",
        ("EU Longbow", Idle | Moving) => "EU_LightRocketHelo_HvrA",
        ("EU Longbow", Attacking) => "EU_LightRocketHelo_Atka",
        ("EU Power Plant", Idle) => "ES_PowerPlant_IdlA",
        ("APA Power Plant", Idle) => "AS_Powerplant_IdlA",
        ("APA Command Center", Idle) => "AS_CommandCenter_IdleMainRadar",
        ("EU Command Center", Idle) => "ES_CommandCenter_MainRadar_RotA",
        ("GLA Command Center", Idle) => "GS_CommandCenter_Idle_RodaA",
        ("EU Supply Center", Idle) => "ES_SupplyCenter_IdlA",
        ("APA Supply Center", Idle) => "AS_SupplyCenter_IdlA",
        ("GLA Supply Stash", Idle) => "GS_SupplyCenter_IdleA",
        ("EU War Factory", Idle) => "ES_WarFactory_FanSpin",
        ("APA War Factory", Idle) => "AS_WarFactory_IdlA",
        ("GLA War Factory", Idle) => "GS_WarFactory_IdlA",
        ("APA Barracks", Idle) => "AS_Barracks_IdlA",
        ("GLA Barracks", Idle) => "GS_Barracks_IdlA",
        ("EU Tech Lab", Idle) => "ES_TechStructureA_IdlA",
        ("EU Airfield", Idle) => "ES_Airfield_IdleA",
        ("APA Airfield", Idle) => "AS_Airfield_IdlA",
        ("GLA Battle Bus", Idle) => "GU_BattleBus_Radar",
        ("APA Sunstorm", Idle | Moving | Attacking) => "AU_HeavyNukeArtillery_CoreSpin",
        _ => return None,
    })
}

/// What the alpha knows the def called `name` as: a general's own version under a name of its own
/// goes by the side's it stands in for.
pub(crate) fn stands_for(name: &str) -> &str {
    use std::sync::OnceLock;
    static RENAMED: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    let renamed = RENAMED.get_or_init(|| {
        let r = g2_rules::rules();
        let own = r.defs.iter().filter_map(|d| Some((d.name, r.def(d.like?).name)));
        own.filter(|(own, base)| own != base).collect()
    });
    renamed.iter().find(|(own, _)| *own == name).map_or(name, |&(_, base)| base)
}

/// Our defs' look-alikes in the alpha, by role: each faction's own building or the unit of
/// the same job (an Aegis Tank is the EU medium cannon tank). Infantry use one soldier;
/// the client places it three times as a squad.
pub(crate) fn model_for(def: &str) -> Option<&'static str> {
    Some(match stands_for(def) {
        "EU Command Center" => "_eur/es_commandcenter/es_commandcenter_mesh",
        "EU Bulldozer" => "_eur/eu_constructionunit/eu_constructionunit_skn_mesh",
        "EU Supply Center" => "_eur/es_supplycenter/es_supplycenter_mesh",
        "EU Harvester" => "_eur/eu_harvester/eu_harvester_skn_mesh",
        "EU Power Plant" => "_eur/es_powerplant/es_powerplant_mesh",
        "EU Barracks" => "_eur/es_barracks/es_barracks_mesh",
        "EU War Factory" => "_eur/es_warfactory/es_warfactory_mesh",
        "EU Recon Trooper" => "_eur/eu_riflesoldier/eu_riflesoldier_skn_mesh",
        "EU Rocket Trooper" => "_eur/eu_rocketsoldier/eu_rocketsoldier_skn_mesh",
        "EU Aegis Tank" => "_eur/eu_mediumcannontank/eu_mediumcannontank_skn_mesh",
        "EU Howitzer" => "_eur/eu_mediumrocketvehicle/eu_mediumrocketvehicle_skn_mesh",
        "EU APC" => "_eur/eu_apc/eu_apc_skn_mesh",
        "APA Command Center" => "_asia/as_commandcenter/as_commandcenter_mesh",
        "APA Crane" => "_asia/au_constructionunit/au_constructionunit_skn_mesh",
        "APA Supply Center" => "_asia/as_supplycenter/as_supplycenter_mesh",
        "APA Harvester" => "_asia/au_harvester/au_harvester_skn_mesh",
        "APA Power Plant" => "_asia/as_powerplant/as_powerplant_mesh",
        "APA Barracks" => "_asia/as_barracks/as_barracks_mesh",
        "APA War Factory" => "_asia/as_warfactory/as_warfactory_mesh",
        "APA Red Guard" => "_asia/au_riflesoldier/au_riflesoldier01_skn_mesh",
        "APA Tank Hunter" => "_asia/au_rocketsoldier/au_rocketsoldier_skn_mesh",
        "APA Warlord Tank" => "_asia/au_mediumcannontank/au_mediumcannontank_skn_mesh",
        "APA Thunderfist" => "_asia/au_heavycannonartillery/au_heavycannonartillery_skn_mesh",
        "APA Gatling Tank" => "_asia/au_mediumguntank/au_mediumguntank_skn_mesh",
        "GLA Command Center" => "_gla/gs_commandcenter/gs_commandcenter_mesh",
        "GLA Worker" => "_gla/gu_constructionunit/gu_constructionunit01_skn_mesh",
        "GLA Supply Stash" => "_gla/gs_supplycenter/gs_supplycenter_mesh",
        "GLA Barracks" => "_gla/gs_barracks/gs_barracks_mesh",
        "GLA War Factory" => "_gla/gs_warfactory/gs_warfactory_mesh",
        "GLA Rebel" => "_gla/gu_rebelsoldier/gu_rebelsoldier01_skn_mesh",
        "GLA RPG Trooper" => "_gla/gu_rocketsoldier/gu_rocketsoldier01_skn_mesh",
        "GLA Scorpion Tank" => "_gla/gu_mediumcannontank/gu_mediumcannontank_skn_mesh",
        "GLA Technical" => "_gla/gu_lightreconvehicle/gu_lightreconvehicle_skn_mesh",
        "EU Tech Lab" => "_eur/es_techstructurea/es_techstructurea_mesh",
        "EU Airfield" => "_eur/es_airfield/es_airfield_mesh",
        "APA Airfield" => "_asia/as_airfield/as_airfield_mesh",
        "EU Stealth Helicopter" => "_eur/eu_heavyrockethelo/eu_heavyrockethelo_skn_mesh",
        "EU Bomber" => "_eur/eu_airbomber/eu_airbomber_airraid_mesh",
        "APA Bomber" => "_asia/au_airbomber/au_airbomber_mesh",
        "APA Fighter" => "_asia/au_airfighter/au_airfighter_spysortie2_mesh",
        "EU Spy Drone" => "_eur/eu_spydrone/eu_spydrone_skn_mesh",
        "GLA Scud Storm" => "_gla/gs_scudstorm/gs_scudstorm_mesh",
        "EU Fox LRV" => "_eur/eu_lightreconvehicle/eu_lightreconvehicle_skn_mesh",
        "EU Longbow" => "_eur/eu_lightrockethelo/eu_lightrockethelo_skn_mesh",
        "EU Sniper" => "_eur/eu_elitesnipersoldier/eu_elitesnipersoldier_skn_mesh",
        "EU Assault APC" => "_eur/eu_apcassault/eu_apcassault_skn_mesh",
        "EU Heavy Assault Laser" => "_eur/eu_heavylasertank/eu_heavylasertank_skn_mesh",
        "EU Railgun Tank" => "_eur/eu_heavyrailguntank_exp/eu_heavyrailguntank_exp_skn_mesh",
        "APA Dragon Tank" => "_asia/au_mediumflametank/au_mediumflametank_skn_mesh",
        "APA Saboteur" => "_asia/au_saboteur/au_saboteur01_skn_mesh",
        "APA Sunstorm" => "_asia/au_heavynukeartillery/au_heavynukeartillery_skn_mesh",
        "APA Shadow Tank" => "_asia/au_mediumstealthtank/au_mediumstealthtank_skn_mesh",
        "GLA Battle Bus" => "_gla/gu_battlebus/gu_battlebus_mesh",
        "GLA Rocket Artillery" => "_gla/gu_heavyrocketartillery/gu_heavyrocketartillery_skn_mesh",
        "GLA Shrapnel Tank" => "_gla/gu_heavyshrapneltank/gu_heavyshrapneltank_skn_mesh",
        "GLA Mobile Chemist" => "_gla/gu_lightchemicalvehicle/gu_lightchemicalvehicle_skn_mesh",
        "GLA Bomb Truck" => "_gla/gu_lightbombvehicle/gu_lightbombvehicle_skn_mesh",
        "EU Commando" => "_eur/eu_commando/eu_commando_skn_mesh",
        "APA Commando" => "_asia/au_commando/au_commando_skn_mesh",
        "GLA Agent" => "_gla/gu_commando/gu_commando_skn_mesh",
        "GLA Tunnel Network" => "_gla/gs_tunnelnetwork/gs_tunnelnetwork_entrance_mesh",
        "Shanty" => "civilian/africa/afri_cb_shanty/afri_cb_shanty_05_mesh",
        "Town House" => "civilian/africa/afri_cb_town/afri_cb_town_09_mesh",
        "Urban Block" => "civilian/africa/afri_cb_urban/afri_cb_urban_03_mesh",
        "EU Cannon Turret" => "_eur/es_basedefensegun/es_basedefensegun_mesh",
        "GLA Rocket Site" => "_gla/gs_basedefenserocket/gs_basedefenserocket_mesh",
        _ => return None,
    })
}

/// The voice lines for our units: (folder under `sound/vo/eng/waves/unit_responses/`,
/// line prefix). The prefix is the folder's unit name except where the alpha's files differ.
fn voice_for(def: &str) -> Option<(&'static str, &'static str)> {
    Some(match stands_for(def) {
        "EU Bulldozer" => ("eu/eu_constructionunit", "eu_constructionunit"),
        "EU Harvester" => ("eu/eu_harvester", "eu_harvester"),
        "EU Recon Trooper" => ("eu/eu_riflesoldiersquad", "eu_riflesoldiersquad"),
        "EU Rocket Trooper" => ("eu/eu_rocketsoldier", "eu_rocketsoldiersquad"),
        "EU Aegis Tank" => ("eu/eu_mediumcannontank", "eu_mediumcannontank"),
        "EU Howitzer" => ("eu/eu_mediumrocketvehicle", "eu_mediumrocketvehicle"),
        "EU APC" => ("eu/eu_apc", "eu_apc"),
        "APA Crane" => ("apa/au_constructionunit", "au_constructionunit"),
        "APA Harvester" => ("apa/au_harvester", "au_harvester"),
        "APA Red Guard" => ("apa/au_riflesoldiersquad", "au_riflesoldiersquad"),
        "APA Tank Hunter" => ("apa/au_rocketsoldiersquad", "au_rocketsoldiersquad"),
        "APA Warlord Tank" => ("apa/au_mediumcannontank", "au_mediumcannontank"),
        "APA Thunderfist" => ("apa/au_heavycannonartillery", "au_heavycannonartillery"),
        "APA Gatling Tank" => ("apa/au_mediumguntank", "au_mediumguntank"),
        "GLA Worker" => ("gla/gu_constructionunit", "gu_constructionunit"),
        "GLA Rebel" => ("gla/gu_rebelsoldiersquad", "gu_rebelsoldiersquad"),
        "GLA RPG Trooper" => ("gla/gu_rocketsoldiersquad", "gu_rocketsoldiersquad"),
        "GLA Scorpion Tank" => ("gla/gu_mediumcannontank", "gu_mediumcannontank"),
        "GLA Technical" => ("gla/gu_lightreconvehicle", "gu_lightreconvehicle"),
        "EU Stealth Helicopter" => ("eu/eu_heavyrockethelo", "eu_heavyrockethelo"),
        "EU Fox LRV" => ("eu/eu_lightreconvehicle", "eu_lightreconvehicle"),
        "EU Longbow" => ("eu/eu_lightrockethelo", "eu_lightrockethelo"),
        "EU Sniper" => ("eu/eu_elitesniperteam", "eu_elitesniperteam"),
        "EU Assault APC" => ("eu/eu_assaultapc", "eu_assaultapc"),
        "EU Heavy Assault Laser" => ("eu/eu_heavylasertank", "eu_heavylasertank"),
        "EU Railgun Tank" => ("eu/eu_experimentalrailguntank", "eu_experimentalrailguntank"),
        "APA Dragon Tank" => ("apa/au_mediumflametank", "au_mediumflametank"),
        "APA Saboteur" => ("apa/au_saboteursquad", "au_saboteursquad"),
        "APA Sunstorm" => ("apa/au_heavynukeartillery", "au_heavynukeartillery"),
        "APA Shadow Tank" => ("apa/au_mediumstealthtank", "au_mediumstealthtank"),
        "GLA Battle Bus" => ("gla/gu_battlebus", "gu_battlebus"),
        "GLA Rocket Artillery" => ("gla/gu_heavyrocketartillery", "gu_heavyrocketartillery"),
        "GLA Shrapnel Tank" => ("gla/gu_heavyshrapneltank", "gu_heavyshrapneltank"),
        "GLA Mobile Chemist" => ("gla/gu_mediumchemicalvehicles", "gu_mediumchemicalvehicles"),
        "GLA Bomb Truck" => ("gla/gu_lightbombvehicle", "gu_lightbombvehicle"),
        "EU Commando" => ("eu/eu_commando", "eu_commando"),
        "APA Commando" => ("apa/au_commando", "au_commando"),
        "GLA Agent" => ("gla/gu_commando", "gu_commando"),
        _ => return None,
    })
}

/// What a unit says.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Response {
    Create,
    Select,
    Move,
    Attack,
}

impl Response {
    pub const ALL: [Response; 4] = [Response::Create, Response::Select, Response::Move, Response::Attack];

    pub fn suffix(self) -> &'static str {
        match self {
            Response::Create => "create",
            Response::Select => "select",
            Response::Move => "move",
            Response::Attack => "attack",
        }
    }
}

/// The asset of a voice line, from `voice_for`.
fn line(folder: &str, unit: &str, r: Response) -> String {
    format!("sound/vo/eng/waves/unit_responses/{folder}/{unit}_{}", r.suffix())
}

/// The alpha's sound for each of our cues, by asset path; `None` keeps ours.
fn effect_for(cue: Cue) -> Option<&'static str> {
    Some(match cue {
        Cue::Shot(Gun::Rifle | Gun::Machine | Gun::Gatling | Gun::Sniper) => {
            "sound/sfx/eu/eu_riflesoldier/waves/eu_riflesoldier_wpnfire"
        }
        Cue::Shot(Gun::Cannon | Gun::Heavy) => "sound/sfx/eu/eu_mediumcannontank/waves/eu_mediumcannontank_wpnfire",
        Cue::Launch => "sound/sfx/apa/au_heavycannonartillery/waves/au_heavycannonartillery_wpnfire",
        Cue::Blast => "sound/sfx/neutral/weapon_impacts/waves/shell_dirt_impact",
        Cue::Kill { building: false } => "sound/sfx/eu/eu_mediumcannontank/waves/eu_mediumcannontank_death",
        Cue::Kill { building: true } => "sound/sfx/neutral/structures/waves/structure_destruction_metal",
        Cue::Ready => "sound/sfx/neutral/ui/waves/ui_production_complete",
        Cue::Built => "sound/sfx/neutral/structures/waves/eu_structure_deploy",
        Cue::Cash => "sound/sfx/neutral/structures/waves/np_supplycrate_pickup",
        Cue::Click => "sound/sfx/neutral/ui/waves/ui_default",
        Cue::Refused => "sound/sfx/neutral/ui/waves/ui_error",
        Cue::Promoted => "sound/sfx/neutral/ui/waves/ui_upgrade_unlocked",
        Cue::Alert => "sound/sfx/neutral/ui/waves/ui_minimap_ping",
        Cue::Shot(_)
        | Cue::Burst
        | Cue::Ping
        | Cue::Strike
        | Cue::Crush
        | Cue::Fall
        | Cue::Off(_)
        | Cue::Dive
        | Cue::Static
        | Cue::Rails
        | Cue::Horn
        | Cue::News => {
            return None;
        }
    })
}

/// The menu's music: the alpha's main-menu loop.
pub const MENU_MUSIC: &str = "sound/music/waves/xlevel_menumusic_loop_v1";

/// Decoded alpha sounds, each at its own channels and rate: the cue effects and every
/// unit's voice lines, as variations, and the menu music.
#[derive(Resource, Default)]
pub struct Sounds {
    pub effects: BTreeMap<Cue, Vec<Sound>>,
    pub voices: BTreeMap<(&'static str, Response), Vec<Sound>>,
    /// Plays its intro once, then repeats its loop.
    pub music: Option<Sound>,
}

impl Sounds {
    pub fn load(cache: &Cache) -> Sounds {
        let read = |names: Vec<String>| -> Vec<Sound> {
            names.iter().filter_map(|n| cache.wav(n)).map(Wav::into_sound).collect()
        };
        let mut s = Sounds::default();
        for cue in Cue::ALL {
            let v = effect_for(cue).map_or(Vec::new(), |e| read(cache.variations(e)));
            if !v.is_empty() {
                s.effects.insert(cue, v);
            }
        }
        for def in g2_rules::rules().defs {
            let Some((folder, unit)) = voice_for(def.name) else { continue };
            for r in Response::ALL {
                let v = read(cache.variations(&line(folder, unit, r)));
                if !v.is_empty() {
                    s.voices.insert((def.name, r), v);
                }
            }
        }
        // The track is an intro then a loop: it repeats from the loop's start, or from the top
        // when the file names no loop. Whatever follows the loop (nothing, in the alpha's
        // menu music) is never reached, so it is cut.
        s.music = cache.variations(MENU_MUSIC).first().and_then(|n| cache.wav(n)).map(|mut w| {
            let (from, to) = w.looped.clone().map_or((0, w.frames()), |l| (l.start, l.end));
            w.samples.truncate(to * usize::from(w.channels));
            w.into_sound().looping(from)
        });
        s
    }
}

/// A WAV read by [`read_wav`]: its samples (interleaved, at most two channels), its rate,
/// and the frames its loop covers, if any.
pub struct Wav {
    pub samples: Vec<f32>,
    pub channels: u16,
    pub rate: u32,
    pub looped: Option<std::ops::Range<usize>>,
}

impl Wav {
    pub fn frames(&self) -> usize {
        self.samples.len() / usize::from(self.channels)
    }

    pub fn into_sound(self) -> Sound {
        Sound::new(self.samples.into(), self.channels, self.rate)
    }
}

/// IMA ADPCM, four bits a sample, as Generals keeps many of its sounds: each block of `block`
/// bytes starts with every channel's first sample and step, then eight samples a channel in turn.
/// `None` unless it is mono or stereo.
fn adpcm(data: &[u8], channels: usize, block: usize) -> Option<Vec<f32>> {
    #[rustfmt::skip]
    const STEPS: [i32; 89] = [
        7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97,
        107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796,
        876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871,
        5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623,
        27086, 29794, 32767,
    ];
    if !matches!(channels, 1 | 2) || block <= 4 * channels {
        return None;
    }
    let mut out = Vec::with_capacity(data.len() * 2);
    for b in data.chunks(block).filter(|b| b.len() >= 4 * channels) {
        let (head, body) = b.split_at(4 * channels);
        let mut at: Vec<(i32, i32)> = head
            .as_chunks::<4>()
            .0
            .iter()
            .map(|h| (i16::from_le_bytes([h[0], h[1]]).into(), i32::from(h[2]).min(88)))
            .collect();
        out.extend(at.iter().map(|a| a.0 as f32 / 32768.0));
        for group in body.chunks_exact(4 * channels) {
            let from = out.len();
            out.resize(from + 8 * channels, 0.0);
            for (c, (value, index)) in at.iter_mut().enumerate() {
                for k in 0..8 {
                    let code = i32::from(group[4 * c + k / 2] >> (4 * (k % 2)) & 15);
                    let step = STEPS[*index as usize];
                    let mut by = step >> 3;
                    for (bit, part) in [(4, step), (2, step >> 1), (1, step >> 2)] {
                        by += if code & bit > 0 { part } else { 0 };
                    }
                    *value = (*value + if code & 8 > 0 { -by } else { by }).clamp(-32768, 32767);
                    *index = (*index + [-1, -1, -1, -1, 2, 4, 6, 8][(code & 7) as usize]).clamp(0, 88);
                    out[from + k * channels + c] = *value as f32 / 32768.0;
                }
            }
        }
    }
    Some(out)
}

/// A 16-bit PCM or IMA ADPCM WAV, kept at its own rate. Mono and stereo stay as they are; more channels
/// (two of the alpha's ambience loops are quad) fold to stereo, front and rear summed per
/// side. A `smpl` chunk's first loop (frames, last one inclusive) is kept.
pub fn read_wav(bytes: &[u8]) -> Result<Wav, &'static str> {
    let bad = || "not a 16-bit PCM or IMA ADPCM WAV";
    if bytes.get(..4) != Some(b"RIFF") || bytes.get(8..12) != Some(b"WAVE") {
        return Err(bad());
    }
    let (mut channels, mut src_rate, mut data, mut looped) = (0usize, 0u32, None, None);
    // Bytes in a block of ADPCM; none for plain samples.
    let mut block = 0;
    let mut p = 12;
    while p + 8 <= bytes.len() {
        let size = u32::from_le_bytes(bytes[p + 4..p + 8].try_into().unwrap()) as usize;
        // Some of Generals' files say more than they hold.
        let body = &bytes[p + 8..(p + 8).saturating_add(size).min(bytes.len())];
        match &bytes[p..p + 4] {
            b"fmt " if body.len() >= 16 => {
                match (u16::from_le_bytes([body[0], body[1]]), u16::from_le_bytes([body[14], body[15]])) {
                    (1, 16) => {}
                    (0x11, 4) => block = usize::from(u16::from_le_bytes([body[12], body[13]])),
                    _ => return Err(bad()),
                }
                channels = usize::from(u16::from_le_bytes([body[2], body[3]]));
                src_rate = u32::from_le_bytes(body[4..8].try_into().unwrap());
            }
            b"data" => data = Some(body),
            // Loop count at 28, the first loop's start and end frames at 44 and 48.
            b"smpl" if body.len() >= 60 && body[28..32] != [0; 4] => {
                let word = |at: usize| u32::from_le_bytes(body[at..at + 4].try_into().unwrap()) as usize;
                looped = Some(word(44)..word(48) + 1);
            }
            _ => {}
        }
        p += 8 + size + size % 2;
    }
    let data = data.ok_or_else(bad)?;
    if channels == 0 || src_rate == 0 {
        return Err(bad());
    }
    if block > 0 {
        let samples = adpcm(data, channels, block).ok_or_else(bad)?;
        return Ok(Wav { samples, channels: channels as u16, rate: src_rate, looped: None });
    }
    let sample = |s: &[u8; 2]| f32::from(i16::from_le_bytes(*s)) / 32768.0;
    let frames = data.as_chunks::<2>().0.chunks_exact(channels);
    let (samples, out_channels): (Vec<f32>, u16) = match channels {
        1 | 2 => (frames.flatten().map(sample).collect(), channels as u16),
        // Even channels to the left, odd to the right (L, R, rear L, rear R), averaged.
        _ => (
            frames
                .flat_map(|f| {
                    let side = |odd: usize| {
                        let (sum, n) = f.iter().skip(odd).step_by(2).fold((0.0, 0), |(s, n), x| (s + sample(x), n + 1));
                        sum / n as f32
                    };
                    [side(0), side(1)]
                })
                .collect(),
            2,
        ),
    };
    let frames = samples.len() / usize::from(out_channels);
    let looped = looped.filter(|l: &std::ops::Range<usize>| l.start < l.end && l.end <= frames);
    Ok(Wav { samples, channels: out_channels, rate: src_rate, looped })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every ground unit drawn with an alpha model answers with an alpha voice, and most defs of the
    /// three sides it knows have one; the rest are drawn with our own.
    #[test]
    fn units_with_an_alpha_model_have_its_voice() {
        let sided = || g2_rules::rules().defs.iter().filter(|d| d.faction.is_some());
        let modelled = sided().filter(|d| model_for(d.name).is_some());
        let known = sided().filter(|d| d.faction != Some(g2_sim::Faction::Aoc));
        assert!(modelled.count() * 2 > known.count());
        for def in sided().filter(|d| d.is_unit() && !d.flies() && model_for(d.name).is_some()) {
            assert!(voice_for(def.name).is_some(), "{} has no alpha voice", def.name);
        }
    }

    /// Against a real import with animations (`G2_ALPHA_CACHE`; skipped when unset or when
    /// the import predates animations): every clip `clip_for` names is in the clips of the
    /// def's own skeleton, so a misspelt or misplaced name fails; every soldier squad runs,
    /// and its run carries it forward (its stride is what paces the feet in `rig.rs`).
    #[test]
    fn every_named_clip_is_in_its_models_import() {
        let Some(dir) = std::env::var_os("G2_ALPHA_CACHE") else { return };
        let cache = Cache(PathBuf::from(dir));
        if !cache.has("animations/index.txt") {
            return;
        }
        for def in g2_rules::rules().defs.iter().filter(|d| model_for(d.name).is_some()) {
            let names: Vec<&str> = Action::ALL.iter().filter_map(|&a| clip_for(def.name, a)).collect();
            if names.is_empty() {
                continue;
            }
            let (_, clips) = cache.clips(def).unwrap_or_else(|| panic!("{}: no clips in the import", def.name));
            for n in names {
                assert!(clips.iter().any(|c| c.name == n), "{}: no clip {n}", def.name);
            }
            assert!(clips.iter().any(|c| c.name == "BindPose"), "{}: no bind pose", def.name);
            if def.armour == g2_sim::Armour::Infantry {
                let run = clip_for(def.name, Action::Moving).unwrap_or_else(|| panic!("{}: no run", def.name));
                let run = clips.iter().find(|c| c.name == run).unwrap();
                assert!(run.travel > 1.0 && run.seconds > 0.3, "{}: {run:?} goes nowhere", def.name);
            }
        }
    }

    /// Against a real import (`G2_ALPHA_CACHE`; skipped when unset): every def's model, every
    /// cue's effect, every unit's responses (attack only for armed units: constructors and
    /// collectors have none in the alpha either) and the menu music resolve to decodable files.
    #[test]
    fn every_mapped_asset_exists_in_an_import() {
        let Some(dir) = std::env::var_os("G2_ALPHA_CACHE") else { return };
        let cache = Cache(PathBuf::from(dir));
        let bounds = cache.bounds();
        let civilian = |d: &&Def| d.role() == Some(g2_sim::BuildingRole::Civilian);
        for def in g2_rules::rules().defs.iter().filter(|d| d.faction.is_some() || civilian(d)) {
            assert!(cache.model(def, &bounds).is_some(), "{}: model missing from the import", def.name);
        }
        let s = Sounds::load(&cache);
        for cue in Cue::ALL.into_iter().filter(|&c| effect_for(c).is_some()) {
            assert!(s.effects.contains_key(&cue), "{cue:?}: effect missing");
        }
        // Lines the alpha itself never recorded: those units stay silent for that response.
        let alpha_lacks = [("GLA Shrapnel Tank", Response::Create)];
        for def in g2_rules::rules().defs.iter().filter(|d| voice_for(d.name).is_some()) {
            for r in Response::ALL {
                if (r == Response::Attack && def.weapon().is_none()) || alpha_lacks.contains(&(def.name, r)) {
                    continue;
                }
                assert!(s.voices.contains_key(&(def.name, r)), "{} {r:?}: voice missing", def.name);
            }
        }
        // The menu music, stereo at 48 kHz as the alpha has it: its intro segment (175.213 s)
        // once, then its loop segment (150.752 s) repeats.
        let music = s.music.expect("menu music");
        assert_eq!(music.channels(), 2);
        assert!([48_000, 24_000].contains(&music.rate()), "an import of only the wanted halves it");
        let from = music.loop_from().expect("music loops");
        let secs = |n: usize| n as f32 / music.rate() as f32;
        assert!((secs(from) - 175.213).abs() < 0.01, "loop starts after the intro, at {} s", secs(from));
        assert!((secs(music.frames() - from) - 150.75).abs() < 0.01, "loop lasts {} s", secs(music.frames() - from));
    }

    /// `g2_frostbite`'s list of what an import with `--wanted` holds is what the tables here name. When
    /// they change, `G2_WRITE_WANTED=1 cargo test -p g2-client wanted` writes it again.
    #[test]
    fn the_wanted_list_is_what_the_game_uses() {
        let rules = g2_rules::rules();
        let mut lines = std::collections::BTreeSet::new();
        let mut want = |kind: &str, name: &str| {
            lines.insert(format!("{kind} {name}\n"));
        };
        for def in rules.defs {
            if let Some(m) = model_for(def.name) {
                want("model", &format!("_rts/art/{m}"));
            }
            if let Some((folder, unit)) = voice_for(def.name) {
                Response::ALL.iter().for_each(|&r| want("sound", &line(folder, unit, r)));
            }
            Action::ALL.iter().filter_map(|&a| clip_for(def.name, a)).for_each(|c| want("clip", c));
        }
        Cue::ALL.iter().filter_map(|&c| effect_for(c)).for_each(|e| want("sound", e));
        want("sound", MENU_MUSIC);
        crate::alpha_hud::images().iter().for_each(|i| want("image", i));
        let written: String = lines.into_iter().collect();
        if std::env::var_os("G2_WRITE_WANTED").is_some() {
            std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/../g2-frostbite/src/wanted.txt"), &written).unwrap();
            return;
        }
        let list = include_str!("../../g2-frostbite/src/wanted.txt");
        assert!(list == written, "out of date: run this test with G2_WRITE_WANTED=1");
        let read = g2_frostbite::import::Wanted::game();
        assert_eq!(read.models.len() + read.clips.len() + read.sounds.len() + read.images.len(), list.lines().count());
    }

    fn wav(channels: u16, rate: u32, samples: &[i16], looped: Option<(u32, u32)>) -> Vec<u8> {
        let mut w = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        w.extend(16u32.to_le_bytes());
        w.extend(1u16.to_le_bytes());
        w.extend(channels.to_le_bytes());
        w.extend(rate.to_le_bytes());
        w.extend((rate * u32::from(channels) * 2).to_le_bytes());
        w.extend((channels * 2).to_le_bytes());
        w.extend(16u16.to_le_bytes());
        w.extend(b"LIST");
        w.extend(3u32.to_le_bytes());
        w.extend([1, 2, 3, 0]); // odd-sized chunk plus its pad byte
        w.extend(b"data");
        w.extend(((samples.len() * 2) as u32).to_le_bytes());
        for s in samples {
            w.extend(s.to_le_bytes());
        }
        if let Some((start, last)) = looped {
            w.extend(b"smpl");
            w.extend(60u32.to_le_bytes());
            for v in [0, 0, 0, 60, 0, 0, 0, 1, 0, 0, 0, start, last, 0, 0] {
                w.extend(u32::to_le_bytes(v));
            }
        }
        w
    }

    /// Mono and stereo WAVs read as they are, at their own rate; four channels fold to
    /// stereo by side; a `smpl` loop is kept in frames.
    #[test]
    fn wavs_keep_their_channels_rate_and_loop() {
        let read = |bytes: Vec<u8>| read_wav(&bytes);
        // Stereo at 48 kHz: frames (L, R) = (16384, 0), (0, -16384), (16384, 16384).
        let w = read(wav(2, 48_000, &[16384, 0, 0, -16384, 16384, 16384], None)).unwrap();
        assert_eq!((w.channels, w.rate, w.frames(), w.looped.clone()), (2, 48_000, 3, None));
        assert_eq!(w.samples, [0.5, 0.0, 0.0, -0.5, 0.5, 0.5]);
        let w = read(wav(1, 44_100, &[16384, -8192], None)).unwrap();
        assert_eq!((w.channels, w.rate, w.samples.as_slice()), (1, 44_100, [0.5, -0.25].as_slice()));
        // Quad (L, R, rear L, rear R): each side averages its front and rear.
        let w = read(wav(4, 48_000, &[16384, 0, 0, -16384], None)).unwrap();
        assert_eq!((w.channels, w.samples.as_slice()), (2, [0.25, -0.25].as_slice()));
        // A loop over frames 1..=2 (the last two).
        let w = read(wav(2, 48_000, &[16384, 0, 0, -16384, 16384, 16384], Some((1, 2)))).unwrap();
        assert_eq!(w.looped, Some(1..3));
        assert!(read(b"RIFF....WAVEjunk".to_vec()).is_err());
    }

    /// IMA ADPCM: a block's first sample as it stands, then steps up and down by the format's
    /// table; stereo in groups of eight; a cut-off file as far as it goes.
    #[test]
    fn ima_adpcm_is_read() {
        let wav = |channels: u8, block: u8, data: &[u8]| {
            let mut w = b"RIFF____WAVEfmt \x14\0\0\0\x11\0".to_vec();
            w.extend([channels, 0, 0x22, 0x56, 0, 0, 0, 0, 0, 0, block, 0, 4, 0, 2, 0, 0, 0]);
            w.extend(b"data");
            w.extend((data.len() as u32 + 100).to_le_bytes());
            w.extend(data);
            read_wav(&w)
        };
        // From 1000 at step 0 (7): 7 climbs by 7+3+1+0 = 11 to index 8 (16), 0 by 2, then 8 falls by 1.
        let mono = wav(1, 8, &[0xe8, 0x03, 0, 0, 0x07, 0x08, 0, 0]).unwrap();
        let whole: Vec<i32> = mono.samples.iter().map(|x| (x * 32768.0) as i32).collect();
        assert_eq!((mono.rate, mono.channels, whole.len()), (22050, 1, 9));
        assert_eq!(whole[..4], [1000, 1011, 1013, 1012]);
        let stereo = wav(2, 16, &[0, 0, 0, 0, 0xff, 0xff, 0, 0, 7, 0, 0, 0, 15, 0, 0, 0]).unwrap();
        assert_eq!((stereo.channels, stereo.samples.len()), (2, 18));
        assert_eq!([stereo.samples[2], stereo.samples[3]].map(|x| (x * 32768.0) as i32), [11, -12]);
        assert!(wav(1, 4, &[0; 8]).is_err(), "a block without samples");
        assert!(wav(3, 32, &[0; 32]).is_err());
    }
}
