//! What a general does otherwise than their side, worked out from the rules: the Generals page
//! (`menu/pages.rs`) shows it, so a figure changed in `generals.toml` is right there as well.

use g2_sim::defs::{DefId, General, GeneralId, UpgradeId};
use g2_sim::{Class, Def, Rules};

/// `name` without its side's tag: the page is about one side.
fn short(name: &'static str) -> &'static str {
    ["EU ", "APA ", "GLA ", "AOC "].iter().find_map(|tag| name.strip_prefix(tag)).unwrap_or(name)
}

/// A level's name without its number.
fn unnumbered(name: &'static str) -> &'static str {
    name.trim_end_matches([' ', '1', '2', '3'])
}

/// The power a building gives its grid.
fn supply(d: &Def) -> i32 {
    match d.class {
        Class::Building { power, .. } => power,
        _ => 0,
    }
}

/// The differences of `general`, a kind a line: what it is and which units, buildings, powers or
/// research it holds for. Only kinds that hold for something.
pub fn lines(r: &Rules, general: GeneralId) -> Vec<(&'static str, String)> {
    let g: &General = r.general(general);
    let pairs: Vec<(&Def, &Def)> = g.changes.iter().map(|&(base, own)| (r.def(base), r.def(own))).collect();
    let which = |holds: &dyn Fn(&Def, &Def) -> bool| {
        let names: Vec<&str> = pairs.iter().filter(|(b, o)| holds(b, o)).map(|(_, o)| short(o.name)).collect();
        names.join(", ")
    };
    let priced = |holds: &dyn Fn(i64, i64) -> bool| {
        let hit = pairs.iter().filter(|(b, o)| holds(b.cost.credits, o.cost.credits));
        hit.map(|(_, o)| format!("{} ${}", short(o.name), o.cost.credits)).collect::<Vec<_>>().join(", ")
    };
    let mut own = Vec::new();
    for (b, o) in pairs.iter().filter(|(b, o)| b.name != o.name) {
        own.push(format!("{} for the {}", short(o.name), short(b.name)));
    }
    let mut powers: Vec<&str> = r.sciences.iter().filter(|s| s.generals.contains(&general)).map(|s| s.name).collect();
    powers.extend(r.support_powers(g.faction, Some(general)).iter().filter(|p| !p.generals.is_empty()).map(|p| p.name));
    powers.iter_mut().for_each(|n| *n = unnumbered(n));
    let mut seen = Vec::new();
    powers.retain(|n| !seen.contains(n) && (seen.push(*n), true).1);
    let research = pairs.iter().flat_map(|(b, o)| o.researches.iter().filter(|u| !b.researches.contains(u)));
    let research: Vec<String> =
        research.map(|&u| format!("{}: {}", r.upgrade(u).name, improves(r, Some(general), u))).collect();
    let ranks: Vec<String> =
        g.ranks.iter().map(|&(s, rank)| format!("{} at rank {rank}", unnumbered(r.science(s).name))).collect();
    let without = |ids: &[DefId]| ids.iter().map(|&d| short(r.def(d).name)).collect::<Vec<_>>().join(", ");
    let all = [
        ("Own versions", own.join(", ")),
        ("Own powers", powers.join(", ")),
        ("Research", research.join("; ")),
        ("Veterans at once", which(&|b, o| o.veteran && !b.veteran)),
        ("Hidden", which(&|b, o| o.stealth && !b.stealth)),
        ("Tougher", which(&|b, o| o.hp > b.hp || (o.resists != b.resists && o.hp >= b.hp))),
        ("Faster", which(&|b, o| o.speed() > b.speed())),
        ("More power", which(&|b, o| supply(o) > supply(b).max(0))),
        ("Fed by the grid", which(&|_, o| o.drain > 0)),
        ("Stop missiles", which(&|b, o| o.guard.is_some() && b.guard.is_none())),
        ("Cheaper", priced(&|b, o| o < b)),
        ("Dearer", priced(&|b, o| o > b)),
        ("Points", ranks.join(", ")),
        ("Without", without(g.without)),
    ];
    all.into_iter().filter(|(_, s)| !s.is_empty()).collect()
}

/// The units and buildings only `general` has, those with a name and a look of their own.
pub fn own(r: &Rules, general: GeneralId) -> Vec<DefId> {
    let renamed = r.general(general).changes.iter().filter(|&&(b, o)| r.def(b).name != r.def(o).name);
    renamed.map(|&(_, o)| o).collect()
}

/// What `upgrade` does for a player under `general`, in a few words.
pub fn improves(r: &Rules, general: Option<GeneralId>, upgrade: UpgradeId) -> String {
    let changes = general.map_or(&[][..], |g| r.general(g).changes);
    let own = |holds: &dyn Fn(&Def) -> bool| {
        let hit = changes.iter().map(|&(_, o)| r.def(o)).filter(|d| holds(d));
        hit.map(|d| short(d.name)).collect::<Vec<_>>()
    };
    let hides = own(&|d| d.stealth_by == Some(upgrade));
    if !hides.is_empty() {
        return format!("hides {}", hides.join(", "));
    }
    let bursts = own(&|d| d.blast_by == Some(upgrade));
    if !bursts.is_empty() {
        return format!("{} blow up when destroyed, or on command", bursts.join(", "));
    }
    let effects = r.upgrade(upgrade).effects;
    if effects.is_empty() {
        return gives(r, upgrade);
    }
    // Who gets the same out of it are named together.
    let mut said: Vec<(String, Vec<&str>)> = Vec::new();
    for &(d, effect) in effects {
        let (what, name) = (does(effect), short(r.def(r.own(general, d)).name));
        match said.iter_mut().find(|s| s.0 == what) {
            Some(s) if s.1.contains(&name) => {}
            Some(s) => s.1.push(name),
            None => said.push((what, vec![name])),
        }
    }
    let some = |names: &[&str]| match names {
        [a, b, c, rest @ ..] if rest.len() > 1 => format!("{a}, {b}, {c} and {} more", rest.len()),
        all => all.join(", "),
    };
    said.iter().map(|(what, names)| format!("{}: {what}", some(names))).collect::<Vec<_>>().join("; ")
}

/// What an upgrade lets units and buildings do that changes nothing about them by itself.
fn gives(r: &Rules, upgrade: UpgradeId) -> String {
    use g2_sim::defs::{AbilityKind, Fitting};
    let with = |holds: &dyn Fn(&g2_sim::defs::Ability) -> bool| {
        let mut names: Vec<&str> =
            r.defs.iter().filter(|d| d.abilities.iter().any(holds)).map(|d| short(d.name)).collect();
        names.dedup();
        names
    };
    let mines = |a: &g2_sim::defs::Ability| matches!(a.kind, AbilityKind::Fit { what: Fitting::Mines { better }, .. } if better == upgrade);
    if !with(&mines).is_empty() {
        return "mines around buildings kill crews and leave the vehicles".into();
    }
    if let Some(d) = r.defs.iter().find(|d| d.blast_by == Some(upgrade)) {
        return format!("{} blow up when destroyed", short(d.name));
    }
    if let Some(d) = r.defs.iter().find(|d| d.stealth_by == Some(upgrade)) {
        return format!("hides {}", short(d.name));
    }
    match with(&|a| a.needs == Some(upgrade)).as_slice() {
        [] => "improves what you have".into(),
        [one] => format!("a new ability for {one}"),
        names => format!("a new ability for {} and {} more", names[0], names.len() - 1),
    }
}

/// One effect in a few words.
fn does(effect: g2_sim::defs::Effect) -> String {
    use g2_sim::defs::{Effect, HP_SCALE};
    let more = |percent: i32| format!("{}{}%", if percent < 100 { "-" } else { "+" }, (percent - 100).abs());
    match effect {
        Effect::Damage { percent, top } => {
            format!("{} damage{}", more(percent), if top { " of the gun on top" } else { "" })
        }
        Effect::Rate { percent } => format!("{} rate of fire", more(percent)),
        Effect::Horde { percent } => format!("{} rate of fire side by side", more(percent)),
        Effect::Range { percent } => format!("{} range", more(percent)),
        Effect::Health { add } => format!("+{} hp", add / HP_SCALE),
        Effect::Experience { percent } => format!("{} experience", more(percent)),
        Effect::Speed { .. } => "faster".into(),
        Effect::Resists(_) => "better armour".into(),
        Effect::Evade { percent } => format!("flares draw off {percent}% of missiles"),
        Effect::Mend { hp } => format!("mends itself, {} a second", hp / HP_SCALE),
        Effect::Load { credits } => format!("+${credits} a load"),
        Effect::Wired => "flown by wire: jamming and lost links don't touch it".into(),
        Effect::Weapon(w) if w.sends.is_some() => format!("what they send flies {}", w.range.to_f32().round()),
        Effect::Weapon(_) => "a better weapon".into(),
        Effect::Second { .. } => "one more weapon".into(),
        Effect::Leaves(_) => "leaves poison where it hits".into(),
        Effect::Aura { .. } => "its propaganda does more".into(),
        Effect::Safe => "no longer blows up when destroyed".into(),
        Effect::Busts { .. } => "drives soldiers out of buildings".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every general has something of their own to show, and nothing on the page is empty or
    /// carries a side's tag.
    #[test]
    fn every_general_differs() {
        let r = g2_rules::rules();
        for i in 0..r.generals.len() as u16 {
            let all = lines(r, GeneralId(i));
            let name = r.general(GeneralId(i)).name;
            assert!(all.len() >= 4, "{name}: {all:?}");
            for (kind, what) in &all {
                assert!(
                    !what.is_empty() && !what.contains("APA ") && !what.contains("GLA ") && !what.contains("AOC "),
                    "{name}: {kind} {what}"
                );
            }
            println!("{name}: {all:#?}");
        }
    }

    #[test]
    fn a_general_shows_what_is_theirs() {
        let r = g2_rules::rules();
        let iron = lines(r, g2_rules::generals::IRON_TIDE);
        let line = |kind: &str| iron.iter().find(|l| l.0 == kind).unwrap().1.clone();
        assert!(line("Own versions").contains("Colossus Tank for the Heavy Tank"));
        assert!(line("Own powers").contains("Tank Drop"));
        assert!(line("Veterans at once").contains("Warlord Tank"));
        assert!(line("Without").contains("Thunderfist"));
    }
}
