//! What a general does otherwise than their side, worked out from the rules: the Generals page
//! (`menu/pages.rs`) shows it, so a figure changed in `generals.toml` is right there as well.

use g2_sim::defs::{DefId, General, GeneralId, UpgradeId};
use g2_sim::{Class, Def, Rules};

/// `name` without its side's tag: the page is about one side.
fn short(name: &'static str) -> &'static str {
    ["EU ", "APA ", "GLA "].iter().find_map(|tag| name.strip_prefix(tag)).unwrap_or(name)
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
    let mut names: Vec<&str> =
        r.upgrade(upgrade).effects.iter().map(|&(d, _)| short(r.def(r.own(general, d)).name)).collect();
    names.dedup();
    format!("improves {}", names.join(", "))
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
                assert!(!what.is_empty() && !what.contains("APA ") && !what.contains("GLA "), "{name}: {kind} {what}");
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
