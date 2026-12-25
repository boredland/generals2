//! The way back into an online match for a player whose page went away in the middle of it: a
//! reload, a crash, a phone that threw the tab out. The browser keeps what proves the seat is
//! theirs (`keep`); the main menu offers it while the server still holds the seat; and the other
//! player's game sends the whole match, which is played through here at full speed, a slice a
//! frame, before it goes on (`Return`).

use std::path::Path;
use std::time::Duration;

use bevy::platform::time::Instant;
use g2_sim::PlayerId;
use g2_sim::net::{Handover, Lockstep, Message, PROTOCOL, build_id};

use crate::lobby::Polled;
use crate::net::{Heard, Link, Online, SEAT_HELD, describe, match_sim};
use crate::platform;
use crate::sim::Sim;

/// Where the browser keeps the seat: `<CODE>/<TOKEN> <player>`.
const FILE: &str = "seat";
/// A match under way notes its seat again this often, so an old note is known by its age.
pub const KEEP_EVERY: Duration = Duration::from_secs(20);
/// How long a frame plays the match through before it is drawn.
const SLICE: Duration = Duration::from_millis(60);
/// More parts than any match has: about 60 MB.
const PARTS_MOST: u16 = 1_000;

/// A seat in a match that was under way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub seat: String,
    pub me: PlayerId,
}

impl Kept {
    fn read(text: &str) -> Option<Kept> {
        let (seat, me) = text.split_once(' ')?;
        let me = me.parse().ok().filter(|&m| m < 2)?;
        Some(Kept { seat: seat.to_owned(), me: PlayerId(me) })
    }

    fn write(&self) -> String {
        format!("{} {}", self.seat, self.me.0)
    }
}

/// Notes the seat of the match under way. Without storage there is just no way back.
pub fn keep(seat: &str, me: PlayerId) {
    if platform::WEB {
        let text = Kept { seat: seat.to_owned(), me }.write();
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
    stage: Stage,
}

enum Stage {
    /// Connecting, waiting for the other player if they are away too, and getting the match.
    Asking { link: Box<Link>, away: bool, epoch: u32, got: Vec<u8>, part: u16 },
    /// Playing it through, against the hashes the other player's game took.
    Playing(Box<Sim>, Vec<(u32, u64)>),
    /// Done, or failed.
    Over,
}

impl Return {
    pub fn new(kept: Kept) -> Return {
        let link = Box::new(Link::to_seat(kept.seat));
        Return { me: kept.me, stage: Stage::Asking { link, away: false, epoch: 0, got: Vec::new(), part: 0 } }
    }

    /// What the page says is happening.
    pub fn stage(&self) -> &'static str {
        match &self.stage {
            Stage::Asking { away: true, .. } => "Waiting for the other player",
            Stage::Asking { .. } => "Going back to the match",
            _ => "Catching up",
        }
    }

    /// How much of the match has been played through.
    pub fn percent(&self) -> u32 {
        let Stage::Playing(sim, _) = &self.stage else { return 0 };
        let end = sim.online.as_ref().map_or(0, Online::caught_up_at).max(1);
        (u64::from(sim.world.tick()) * 100 / u64::from(end)) as u32
    }

    pub fn poll(&mut self) -> Polled {
        let before = (self.stage(), self.percent());
        match self.advance() {
            Err(why) => {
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
            Stage::Asking { link, away, epoch, got, part } => {
                while let Some(heard) = link.poll()? {
                    match heard {
                        Heard::Away => *away = true,
                        Heard::Back(n) => {
                            (*away, *epoch, *part) = (false, n, 0);
                            got.clear();
                            let build = build_id(g2_rules::rules());
                            link.send(&Message::Lost { protocol: PROTOCOL, build, epoch: n });
                        }
                        Heard::Message(Message::Match { epoch: e, part: p, parts, bytes }) if e == *epoch => {
                            if p != *part || parts > PARTS_MOST {
                                return Err("the match didn't arrive whole".into());
                            }
                            *part += 1;
                            got.extend(bytes);
                            if *part == parts {
                                let h =
                                    Handover::decode(got, PROTOCOL, build_id(g2_rules::rules())).map_err(describe)?;
                                let link = std::mem::replace(&mut **link, Link::closed());
                                let sim = restore(&h, self.me, link, *epoch)?;
                                self.stage = Stage::Playing(Box::new(sim), h.replay.hashes);
                                return Ok(None);
                            }
                        }
                        // The other player lost it as well: a page closed on both sides.
                        Heard::Message(Message::Lost { epoch: e, .. }) if e == *epoch => {
                            return Err("the match is lost: both players' pages were closed".into());
                        }
                        Heard::Gone(why) => return Err(why),
                        // Turns and words from before the break.
                        _ => {}
                    }
                }
                Ok(None)
            }
            Stage::Playing(sim, hashes) => {
                let started = Instant::now();
                let Sim { world, setup, online, .. } = &mut **sim;
                let net = online.as_mut().expect("an online match");
                // The other player plays on meanwhile, as far as they can without us.
                if let Some(why) = net.serve(world, setup) {
                    return Err(why.to_owned());
                }
                while world.tick() < net.caught_up_at() {
                    if started.elapsed() > SLICE {
                        return Ok(None);
                    }
                    world.step();
                    if crate::saves::strayed(world, hashes) {
                        return Err("the match plays differently here: it can't go on".into());
                    }
                }
                net.caught_up(world)?;
                let Stage::Playing(sim, _) = std::mem::replace(&mut self.stage, Stage::Over) else { unreachable!() };
                Ok(Some(sim))
            }
        }
    }
}

/// The match handed over, at its first tick, with every order it holds and this side's lockstep
/// where it goes on.
fn restore(h: &Handover, me: PlayerId, link: Link, epoch: u32) -> Result<Sim, String> {
    let mut sim = match_sim(&h.replay, me)?;
    for c in &h.replay.commands {
        sim.world.schedule(c.clone());
    }
    let lockstep = Lockstep::restore(me, PlayerId(1 - me.0), h).map_err(describe)?;
    sim.online = Some(Online::restored(link, lockstep, epoch));
    Ok(sim)
}

#[cfg(test)]
mod tests {
    use super::*;
    use g2_sim::{CommandKind, Faction, PlayerSetup, Vec2};

    /// A match under way in a room, and the seats both come back by.
    fn playing(delay_ms: u64) -> ([Sim; 2], [Kept; 2]) {
        let players: Vec<PlayerSetup> = [Faction::Apa, Faction::Eu]
            .map(|faction| PlayerSetup { faction, starting_credits: 5_000, ai: None, general: None, team: 0 })
            .to_vec();
        let host = Sim::new(g2_rules::crater_ridge(), None, 5, players);
        let delay = Duration::from_millis(delay_ms);
        let sims = crate::net::tests::pair(host, delay, delay / 2);
        sims[0].online.as_ref().unwrap().link.tell("started");
        let seat = |s: &Sim| Kept { seat: s.online.as_ref().unwrap().link.seat.clone().unwrap(), me: s.local };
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
            let u = s.world.entities().find(|e| e.owner == Some(me) && s.world.rules.def(e.def).is_unit()).unwrap().id;
            let target = Vec2::from_int(100 + i64::from(tick % 7) * 10, 120);
            s.order(CommandKind::Move { units: vec![u], target });
        }
        if s.may_step(true) {
            s.world.step();
        }
    }

    fn status(s: &Sim) -> Option<String> {
        s.online.as_ref().unwrap().status()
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
            while !status(&stays).is_some_and(|s| s.starts_with("The other player lost the connection")) {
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

    /// Leaving is no broken connection: it ends the match for both, and there is no way back. Nor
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
        while host.online.as_ref().unwrap().status().as_deref() != Some("the other player left") {
            frame(&mut host, u32::MAX);
            assert!(started.elapsed() < Duration::from_secs(5));
        }
        let back = |s: &Kept| Return::new(s.clone());
        assert_eq!(why(&mut [back(&seats[1])]), "that match is over");

        let (mut sims, seats) = playing(0);
        play(&mut sims, 60);
        sims.into_iter().for_each(close_page);
        let mut both = [back(&seats[0]), back(&seats[1])];
        assert_eq!(why(&mut both), "the match is lost: both players' pages were closed");
    }

    #[test]
    fn a_kept_seat_reads_back() {
        let kept = Kept { seat: "ABCDE/00ff".into(), me: PlayerId(1) };
        assert_eq!(Kept::read(&kept.write()), Some(kept));
        for bad in ["", "ABCDE/00ff", "ABCDE/00ff x", "ABCDE/00ff 2"] {
            assert_eq!(Kept::read(bad), None, "{bad}");
        }
    }
}
