//! The way back into an online match for a player whose page went away in the middle of it: a
//! reload, a crash, a phone that threw the tab out. The browser keeps what proves the seat is
//! theirs (`keep`); the main menu offers it while the server still holds the seat; and another
//! player's game sends the whole match, which is played through here at full speed, a slice a
//! frame, before it goes on (`Return`).

use std::path::Path;
use std::time::Duration;

use g2_sim::PlayerId;
use g2_sim::net::{Handover, Lockstep, Regain, Word, build_id};

use crate::lobby::Polled;
use crate::net::{Heard, Link, Online, SEAT_HELD, describe, match_sim};
use crate::platform;
use crate::sim::Sim;

/// Where the browser keeps the seat: `<CODE>/<TOKEN> <player>`, and a line of the players' names.
const FILE: &str = "seat";
/// A match under way notes its seat again this often, so an old note is known by its age.
pub const KEEP_EVERY: Duration = Duration::from_secs(20);
/// How long a frame plays the match through before it is drawn.
const SLICE: Duration = Duration::from_millis(60);

/// A seat in a match that was under way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub seat: String,
    pub me: PlayerId,
    pub names: Vec<String>,
}

impl Kept {
    fn read(text: &str) -> Option<Kept> {
        let (seat, names) = text.split_once('\n')?;
        let (seat, me) = seat.split_once(' ')?;
        let me = me.parse().ok().filter(|&m| usize::from(m) < g2_sim::net::MAX_PLAYERS)?;
        let names = names.split('\t').map(str::to_owned).collect();
        Some(Kept { seat: seat.to_owned(), me: PlayerId(me), names })
    }

    fn write(&self) -> String {
        format!("{} {}\n{}", self.seat, self.me.0, self.names.join("\t"))
    }
}

/// Notes the seat of the match under way. Without storage there is just no way back.
pub fn keep(seat: &str, me: PlayerId, names: &[String]) {
    if platform::WEB {
        let text = Kept { seat: seat.to_owned(), me, names: names.to_vec() }.write();
        let _ = platform::write(Path::new(FILE), text.as_bytes());
    }
}

/// The match is over, or left.
pub fn forget() {
    if platform::WEB {
        let _ = platform::remove(Path::new(FILE));
    }
}

/// The seat of a match under way when the page went, if the server may still keep it.
pub fn kept() -> Option<Kept> {
    if !platform::WEB {
        return None;
    }
    let path = Path::new(FILE);
    let age = platform::now().duration_since(platform::modified(path).ok()?).unwrap_or_default();
    let fresh = age < SEAT_HELD + KEEP_EVERY;
    Kept::read(&platform::read_to_string(path).ok()?).filter(|_| fresh)
}

/// A player on the way back into their match.
pub struct Return {
    me: PlayerId,
    names: Vec<String>,
    stage: Stage,
}

enum Stage {
    /// Connecting, waiting for someone to come back who has the match, and getting it.
    Asking { link: Box<Link>, regain: Regain, connected: bool },
    /// Playing it through, up to the tick the other game stood at, against the hashes it took.
    Playing { sim: Box<Sim>, until: u32, hashes: Vec<(u32, u64)> },
    /// Done, or failed.
    Over,
}

impl Return {
    pub fn new(kept: Kept) -> Return {
        let link = Box::new(Link::to_seat(kept.seat));
        let regain = Regain::new(build_id(g2_rules::rules()));
        Return { me: kept.me, names: kept.names, stage: Stage::Asking { link, regain, connected: false } }
    }

    /// What the page says is happening.
    pub fn stage(&self) -> &'static str {
        match &self.stage {
            Stage::Asking { regain, connected: true, .. } if regain.alone() => "Waiting for the others",
            Stage::Asking { .. } => "Going back to the match",
            _ => "Catching up",
        }
    }

    /// How much of the match has been played through.
    pub fn percent(&self) -> u32 {
        let Stage::Playing { sim, until, .. } = &self.stage else { return 0 };
        (u64::from(sim.world.tick()) * 100 / u64::from((*until).max(1))) as u32
    }

    pub fn poll(&mut self) -> Polled {
        let before = (self.stage(), self.percent());
        match self.advance() {
            Err(why) => {
                // There is no other try: the others needn't wait.
                match &self.stage {
                    Stage::Asking { link, .. } => link.tell("leave"),
                    Stage::Playing { sim, .. } => sim.online.iter().for_each(|net| net.link.tell("leave")),
                    Stage::Over => {}
                }
                self.stage = Stage::Over;
                Polled::Failed(why)
            }
            Ok(Some(sim)) => Polled::Started(sim),
            Ok(None) if before != (self.stage(), self.percent()) => Polled::Changed,
            Ok(None) => Polled::Quiet,
        }
    }

    fn advance(&mut self) -> Result<Option<Box<Sim>>, String> {
        match &mut self.stage {
            Stage::Over => Ok(None),
            Stage::Asking { link, regain, connected } => {
                while let Some(heard) = link.poll()? {
                    let word = match heard {
                        Heard::Word(word) => word,
                        Heard::Lost => {
                            regain.cut_off();
                            continue;
                        }
                        _ => continue,
                    };
                    *connected = true;
                    let mut out = Vec::new();
                    let got = regain.hear(word, &mut out).map_err(describe)?;
                    out.iter().for_each(|(to, m)| link.send(to.0, m));
                    if let Some((h, heard)) = got {
                        let link = std::mem::replace(&mut **link, Link::closed());
                        let sim = Box::new(restore(&h, self.me, link, self.names.clone(), heard)?);
                        self.stage = Stage::Playing { sim, until: h.replay.length_ticks, hashes: h.replay.hashes };
                        break;
                    }
                }
                Ok(None)
            }
            Stage::Playing { sim, until, hashes } => {
                let Sim { world, setup, online, .. } = &mut **sim;
                let net = online.as_mut().expect("an online match");
                if !net.catch_up(world, setup, *until, hashes, SLICE)? {
                    return Ok(None);
                }
                let Stage::Playing { sim, .. } = std::mem::replace(&mut self.stage, Stage::Over) else {
                    unreachable!()
                };
                Ok(Some(sim))
            }
        }
    }
}

/// The match handed over, at its first tick, with every order it holds and this side's lockstep,
/// which hears what came while it was asked for.
fn restore(h: &Handover, me: PlayerId, link: Link, names: Vec<String>, heard: Vec<Word>) -> Result<Sim, String> {
    let mut sim = match_sim(&h.replay, me)?;
    for c in &h.replay.commands {
        sim.world.schedule(c.clone());
    }
    let mut net = Online::restored(link, Lockstep::restore(me, h).map_err(describe)?, names);
    for word in heard {
        net.hear(&mut sim.world, &sim.setup, word)?;
    }
    sim.online = Some(net);
    Ok(sim)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::platform::time::Instant;
    use g2_sim::{CommandKind, Faction, PlayerSetup, Vec2};

    /// A match under way in a room, and the seats both come back by.
    fn playing(delay_ms: u64) -> ([Sim; 2], [Kept; 2]) {
        let players: Vec<PlayerSetup> = [Faction::Apa, Faction::Eu]
            .map(|faction| PlayerSetup { faction, starting_credits: 5_000, ai: None, general: None, team: 0 })
            .to_vec();
        let host = Sim::new(g2_rules::crater_ridge(), None, 5, players);
        let delay = Duration::from_millis(delay_ms);
        let sims = crate::net::tests::pair(host, delay, delay / 2);
        let seat = |s: &Sim| Kept {
            seat: s.online.as_ref().unwrap().link.seat.clone().unwrap(),
            me: s.local,
            names: vec!["Ada".into(), "Bo".into()],
        };
        let seats = [seat(&sims[0]), seat(&sims[1])];
        (sims, seats)
    }

    /// A frame of `s`: a step if it may, an order now and then.
    fn frame(s: &mut Sim, until: u32) {
        let (tick, me) = (s.world.tick(), s.local);
        if tick >= until {
            s.may_step(false);
            return;
        }
        if tick % 90 == 20 + 10 * u32::from(me.0) {
            // None are left of a beaten side.
            let u =
                s.world.entities().find(|e| e.owner == Some(me) && s.world.rules.def(e.def).is_unit()).map(|e| e.id);
            if let Some(u) = u {
                let target = Vec2::from_int(100 + i64::from(tick % 7) * 10, 120);
                s.order(CommandKind::Move { units: vec![u], target });
            }
        }
        if s.may_step(true) {
            s.world.step();
        }
    }

    fn status(s: &Sim) -> Option<String> {
        s.online.as_ref().unwrap().status(&s.world)
    }

    /// Both play on to `until`, with nothing wrong.
    fn play(sims: &mut [Sim; 2], until: u32) {
        let started = Instant::now();
        while sims.iter().any(|s| s.world.tick() < until) {
            for s in sims.iter_mut() {
                frame(s, until);
            }
            let ticks = [sims[0].world.tick(), sims[1].world.tick()];
            assert!(
                started.elapsed() < Duration::from_secs(30),
                "stuck at {ticks:?}: {:?}",
                sims.each_ref().map(status)
            );
            std::thread::sleep(Duration::from_micros(200));
        }
        assert_eq!(sims[0].world.state_hash(), sims[1].world.state_hash(), "at {until}");
        let log = |s: &Sim| s.world.replay(&s.setup).commands;
        assert_eq!(log(&sims[0]), log(&sims[1]));
    }

    /// `s` as its page goes away: nothing is said to the other player.
    fn close_page(mut s: Sim) {
        s.online.as_mut().unwrap().playing = false;
    }

    fn last_orders(sims: &[Sim; 2], after: u32) {
        let log = sims[0].world.replay(&sims[0].setup).commands;
        for p in [PlayerId(0), PlayerId(1)] {
            assert!(log.iter().any(|c| c.player == p && c.tick > after), "orders of {p:?} after {after}");
        }
    }

    /// Connections that break, one side's or both at once, come back by themselves, and the match
    /// goes on in step with nothing lost.
    #[test]
    fn a_broken_connection_comes_back_by_itself() {
        let (mut sims, _) = playing(4);
        for (i, cuts) in [vec![0], vec![1], vec![0, 1], vec![1], vec![1, 0]].into_iter().enumerate() {
            play(&mut sims, 100 + 200 * i as u32);
            for c in cuts {
                sims[c].online.as_mut().unwrap().link.socket.cut();
                frame(&mut sims[c], u32::MAX);
                assert_eq!(status(&sims[c]).as_deref(), Some("Connection lost. Reconnecting…"));
            }
        }
        play(&mut sims, 1_300);
        last_orders(&sims, 1_000);
    }

    /// Either player's page goes away in the middle of the match; the other one waits and says so.
    /// The seat kept brings the player back into the same match, which goes on; also when the
    /// other's connection breaks on the way.
    #[test]
    fn a_closed_page_comes_back_into_the_match() {
        let (mut sims, seats) = playing(2);
        for (round, who) in [1, 0, 1].into_iter().enumerate() {
            let at = 400 * (round as u32 + 1);
            play(&mut sims, at);
            let [a, b] = sims;
            let (gone, mut stays) = if who == 0 { (a, b) } else { (b, a) };
            close_page(gone);
            let started = Instant::now();
            while !status(&stays).is_some_and(|s| s.contains(" lost the connection. Their seat is kept for ")) {
                frame(&mut stays, u32::MAX);
                assert!(started.elapsed() < Duration::from_secs(5), "{:?}", status(&stays));
            }
            let mut back = Return::new(seats[who].clone());
            let sim = loop {
                if round == 2 && back.stage() == "Catching up" && !stays.online.as_ref().unwrap().link.is_off() {
                    stays.online.as_mut().unwrap().link.socket.cut();
                }
                match back.poll() {
                    Polled::Started(sim) => break *sim,
                    Polled::Failed(why) => panic!("{why}"),
                    _ => {}
                }
                frame(&mut stays, u32::MAX);
                assert!(started.elapsed() < Duration::from_secs(10), "stuck {}", back.stage());
            };
            assert_eq!(sim.local, PlayerId(who as u8));
            assert!(sim.world.tick() + 60 > stays.world.tick());
            sims = if who == 0 { [sim, stays] } else { [stays, sim] };
        }
        play(&mut sims, 1_600);
        last_orders(&sims, 1_300);
    }

    fn run(sims: &mut [Sim], what: &str, done: impl Fn(&[Sim]) -> bool) {
        let started = Instant::now();
        while !done(sims) {
            sims.iter_mut().for_each(|s| frame(s, u32::MAX));
            let all: Vec<_> = sims.iter().map(|s| (s.world.tick(), status(s))).collect();
            assert!(started.elapsed() < Duration::from_secs(20), "never {what}: {all:?}");
        }
    }

    /// Someone beaten may watch on, but when their page closes nobody waits for it.
    #[test]
    fn nobody_waits_for_a_beaten_player() {
        let mut sims = crate::lobby::tests::three();
        sims[1].order(CommandKind::Surrender);
        run(&mut sims, "beaten", |s| s.iter().all(|s| s.world.player(PlayerId(1)).defeated));
        let at = sims[1].world.tick() + 100;
        run(&mut sims, "watched", |s| s.iter().all(|s| s.world.tick() >= at));
        close_page(sims.remove(1));
        let at = sims[0].world.tick() + 200;
        run(&mut sims, "played on", |s| s.iter().all(|s| s.world.tick() >= at));
        assert!(sims.iter().all(|s| s.world.winner().is_none()));
    }

    /// Three play. One's page closes and they come back, told by name; then the host leaves, and
    /// the other two play on in step, the one who came back among them.
    #[test]
    fn three_play_on_when_one_comes_back_and_another_leaves() {
        let mut sims = crate::lobby::tests::three();
        let past = |t: u32| move |s: &[Sim]| s.iter().all(|s| s.world.tick() >= t);
        run(&mut sims, "played", past(200));
        let bo = sims.pop().unwrap();
        let net = bo.online.as_ref().unwrap();
        let seat = Kept { seat: net.link.seat.clone().unwrap(), me: bo.local, names: net.names().to_vec() };
        assert_eq!(seat.names, ["Hoster", "Ada", "Bo"]);
        close_page(bo);
        run(&mut sims, "missed", |s| {
            s.iter()
                .all(|s| status(s).is_some_and(|s| s.starts_with("Bo lost the connection. Their seat is kept for ")))
        });
        let mut back = Return::new(seat);
        let started = Instant::now();
        loop {
            match back.poll() {
                Polled::Started(sim) => break sims.push(*sim),
                Polled::Failed(why) => panic!("{why}"),
                _ => {}
            }
            sims.iter_mut().for_each(|s| frame(s, u32::MAX));
            assert!(started.elapsed() < Duration::from_secs(10), "stuck {}", back.stage());
        }
        let at = sims[0].world.tick() + 200;
        run(&mut sims, "played on", past(at));
        drop(sims.remove(0));
        run(&mut sims, "told", |s| s.iter().all(|s| status(s).as_deref() == Some("Hoster left the match")));
        let at = sims[0].world.tick() + 300;
        run(&mut sims, "played on as two", past(at));
        assert_eq!(sims[0].world.winner(), None);
        let end = sims.iter().map(|s| s.world.tick()).max().unwrap() + 30;
        let started = Instant::now();
        while sims.iter().any(|s| s.world.tick() < end) {
            sims.iter_mut().for_each(|s| frame(s, end));
            assert!(started.elapsed() < Duration::from_secs(10));
        }
        assert_eq!(sims[0].world.state_hash(), sims[1].world.state_hash());
        // The host's side fell when they left, on the same tick for both.
        let log = |s: &Sim| s.world.replay(&s.setup).commands;
        assert_eq!(log(&sims[0]), log(&sims[1]));
        assert!(log(&sims[0]).iter().any(|c| c.player == PlayerId(0) && c.kind == CommandKind::Surrender));
    }

    /// Leaving is no broken connection: the one who stays has won, and there is no way back. Nor
    /// is there one when both pages closed, as nobody has the match any more.
    #[test]
    fn leaving_and_two_closed_pages_end_the_match() {
        fn why(r: &mut [Return]) -> String {
            let started = Instant::now();
            loop {
                for r in r.iter_mut() {
                    if let Polled::Failed(why) = r.poll() {
                        return why;
                    }
                }
                assert!(started.elapsed() < Duration::from_secs(5));
            }
        }
        let (mut sims, seats) = playing(0);
        play(&mut sims, 60);
        let [mut host, joiner] = sims;
        drop(joiner);
        let started = Instant::now();
        while host.world.winner() != Some(PlayerId(0)) {
            frame(&mut host, u32::MAX);
            assert!(started.elapsed() < Duration::from_secs(5));
        }
        let back = |s: &Kept| Return::new(s.clone());
        assert_eq!(why(&mut [back(&seats[1])]), "that match is over");

        let (mut sims, seats) = playing(0);
        play(&mut sims, 60);
        sims.into_iter().for_each(close_page);
        let mut both = [back(&seats[0]), back(&seats[1])];
        assert_eq!(why(&mut both), "The match is lost: everyone's page was closed");
    }

    #[test]
    fn a_kept_seat_reads_back() {
        let kept = Kept { seat: "ABCDE/00ff".into(), me: PlayerId(3), names: vec!["Ada".into(), String::new()] };
        assert_eq!(Kept::read(&kept.write()), Some(kept));
        for bad in ["", "ABCDE/00ff", "ABCDE/00ff 1", "ABCDE/00ff x\nAda", "ABCDE/00ff 8\nAda"] {
            assert_eq!(Kept::read(bad), None, "{bad}");
        }
    }
}
