//! The challenge: a general of the player's choice against the eleven others, one after the other,
//! each on a map of theirs and with more money than the one before. Our own ladder and words,
//! after the idea of Zero Hour's.

use g2_sim::defs::{GeneralId, Rules};
use g2_sim::mission::Difficulty;
use g2_sim::{AiLevel, PlayerSetup};

use crate::sim::Sim;

/// What each side starts with, and what every rung of the ladder adds to the opponent's.
const CREDITS: i64 = 10_000;
const MORE: i64 = 2_500;

/// A general as an opponent: who, where they fight, and what they have to say for themselves.
struct Foe {
    name: &'static str,
    map: &'static str,
    word: &'static str,
}

const fn foe(name: &'static str, map: &'static str, word: &'static str) -> Foe {
    Foe { name, map, word }
}

/// The twelve in the order they are met; a player's ladder starts after their own general.
static FOES: [Foe; 12] = [
    foe("Zenith", "zh:Bombardment Beach", "I keep the sun on a leash. Do look up."),
    foe("Iron Tide", "zh:Tournament Desert", "I don't flank. I arrive."),
    foe("Green Wind", "zh:ForgottenForestZH", "Mind the breeze. It minds you."),
    foe("Open Secret", "gen:Heartland Shield", "We've met. You held the door for me."),
    foe("Prism", "zh:Flash Fire", "You will see the light. Briefly."),
    foe("Ten Thousand", "zh:BarrenBadlands", "You counted your bullets. I counted my men."),
    foe("Hive Mind", "zh:Bitter Winter", "We put it to a vote. All eight propellers were for it."),
    foe("Mirage", "zh:TheFrontline", "I'm right behind you. Turning round would spoil it."),
    foe("Skyhammer", "gen:Alpine Assault", "The ground is where I park."),
    foe("Critical Mass", "zh:Wasteland Warlords", "Let's talk it over. I glow when I listen."),
    foe("Short Fuse", "gen:Scorched Earth", "Time flies. So will you."),
    foe("Long Shot", "gen:Final Crusade", "Stay where you are. No, really, it helps."),
];

/// Battles on a ladder.
pub const RUNGS: usize = FOES.len() - 1;

/// One battle: `me` against the one on `rung` (0 to `RUNGS - 1`) of their ladder.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Battle {
    pub me: GeneralId,
    pub rung: usize,
    pub difficulty: Difficulty,
}

fn place(rules: &Rules, general: GeneralId) -> usize {
    let name = rules.general(general).name;
    FOES.iter().position(|f| f.name == name).expect("every general is on the ladder")
}

impl Battle {
    fn foe(&self, rules: &Rules) -> &'static Foe {
        &FOES[(place(rules, self.me) + 1 + self.rung) % FOES.len()]
    }

    /// The general to beat.
    pub fn opponent(&self, rules: &Rules) -> GeneralId {
        let name = self.foe(rules).name;
        GeneralId(rules.generals.iter().position(|g| g.name == name).expect("a general") as u16)
    }

    pub fn map(&self, rules: &Rules) -> &'static str {
        self.foe(rules).map
    }

    pub fn word(&self, rules: &Rules) -> &'static str {
        self.foe(rules).word
    }

    /// What the player and the opponent start with.
    pub fn credits(&self) -> [i64; 2] {
        [CREDITS, CREDITS + MORE * self.rung as i64]
    }

    fn players(&self, rules: &Rules) -> Vec<PlayerSetup> {
        let ai = match self.difficulty {
            Difficulty::Easy => AiLevel::Easy,
            Difficulty::Normal => AiLevel::Normal,
            Difficulty::Hard => AiLevel::Hard,
        };
        let sides = [(self.me, None), (self.opponent(rules), Some(ai))];
        let side = |((general, ai), starting_credits)| PlayerSetup {
            faction: rules.general(general).faction,
            starting_credits,
            ai,
            general: Some(general),
            team: 0,
        };
        sides.into_iter().zip(self.credits()).map(side).collect()
    }

    /// The battle as a match, under fog.
    pub fn build(&self, seed: u64) -> Result<Sim, String> {
        let rules = g2_rules::rules();
        let name = self.map(rules);
        let file = g2_maps::load_file_named(&g2_maps::vendored_root(), name)?;
        Ok(Sim::new(file.to_map_def(name), Some(file), seed, self.players(rules)))
    }

    /// The battle `sim` is, if it is one: a saved one brought back counts as it did.
    pub fn of(sim: &Sim) -> Option<Battle> {
        let rules = g2_rules::rules();
        let me = sim.setup.players.first()?.general?;
        if sim.online.is_some() || sim.world.mission().is_some() {
            return None;
        }
        (0..RUNGS)
            .flat_map(|rung| Difficulty::ALL.map(|difficulty| Battle { me, rung, difficulty }))
            .find(|b| sim.setup.map.name == b.map(rules) && sim.setup.players == b.players(rules))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every general meets the eleven others once each, on maps that are there and have room.
    #[test]
    fn a_ladder_has_everyone_else_on_it() {
        let rules = g2_rules::rules();
        assert_eq!(rules.generals.len(), FOES.len());
        for me in (0..FOES.len() as u16).map(GeneralId) {
            let mut met: Vec<u16> =
                (0..RUNGS).map(|rung| Battle { me, rung, difficulty: Difficulty::Normal }.opponent(rules).0).collect();
            met.sort_unstable();
            let others: Vec<u16> = (0..FOES.len() as u16).filter(|&g| g != me.0).collect();
            assert_eq!(met, others);
        }
        for f in &FOES {
            assert_eq!(g2_maps::resolve(f.map).unwrap().spawns.len(), 2, "{}", f.map);
        }
    }

    /// A battle's match is known for what it is, whoever set it up; another one isn't.
    #[test]
    fn a_battle_is_recognised() {
        let b = Battle { me: GeneralId(4), rung: 3, difficulty: Difficulty::Hard };
        let mut sim = b.build(7).unwrap();
        assert_eq!(Battle::of(&sim), Some(b));
        assert_eq!(sim.setup.players[1].starting_credits, 17_500);
        sim.setup.players[1].starting_credits = 10_000;
        assert_eq!(Battle::of(&sim), None);
    }
}
