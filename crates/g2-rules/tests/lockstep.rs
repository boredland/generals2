//! Machines playing one match in lockstep over simulated links, driven only through the public
//! `net` API: messages go through their byte encoding and a stand-in for the server, and arrive
//! late and in bursts; links break, players come back with or without the match, and leave.

use std::collections::VecDeque;

use g2_rules::{crater_ridge, rules};
use g2_sim::net::{
    Chair, DELAY_TURNS, Handover, Lockstep, MAX_DELAY_TURNS, Message, NetError, PROTOCOL, Regain, TURN_TICKS, To, Turn,
    Word, build_id,
};
use g2_sim::{CommandKind, Faction, MatchSetup, PlayerId, PlayerSetup, Vec2, World, verify_replay};

const HOST: PlayerId = PlayerId(0);
const JOINER: PlayerId = PlayerId(1);

/// `n` humans against each other, on the built-in map with starts for all.
fn setup(n: usize) -> MatchSetup {
    let players = (0..n)
        .map(|i| PlayerSetup {
            faction: Faction::ALL[i % Faction::ALL.len()],
            starting_credits: 10_000,
            ai: None,
            general: None,
            team: 0,
        })
        .collect();
    let mut map = crater_ridge();
    // The built-in map has two starts; the others get theirs beside them.
    let (a, b) = (map.spawns[0], map.spawns[1]);
    map.spawns.extend([
        Vec2::new(a.x, b.y),
        Vec2::new(b.x, a.y),
        Vec2::new(a.x, (a.y + b.y) / g2_sim::Fx::from_int(2)),
    ]);
    map.spawns.truncate(n.max(2));
    MatchSetup { map, seed: 7, players, outages: true }
}

fn new_world(n: usize) -> World {
    World::new(&setup(n), rules())
}

/// One machine: its world and lockstep side, or, while it has lost the match, the asking for it.
struct Machine {
    me: PlayerId,
    n: usize,
    world: World,
    net: Lockstep,
    lost: Option<Regain>,
    stalls: u32,
}

impl Machine {
    fn new(me: usize, n: usize) -> Machine {
        let me = PlayerId(me as u8);
        let others = (0..n as u8).map(PlayerId).filter(|&p| p != me);
        Machine { me, n, world: new_world(n), net: Lockstep::new(me, others), lost: None, stalls: 0 }
    }

    /// Takes in what came over the links; returns what goes out.
    fn hear(&mut self, word: Word) -> Result<Vec<(To, Message)>, NetError> {
        let mut out = Vec::new();
        if let Some(r) = &mut self.lost {
            if let Some((h, heard)) = r.hear(word, &mut out)? {
                self.lost = None;
                self.world = new_world(self.n);
                h.replay.commands.iter().for_each(|c| self.world.schedule(c.clone()));
                self.net = Lockstep::restore(self.me, &h)?;
                for w in heard {
                    self.net.hear(&mut self.world, &setup(self.n), w)?;
                }
            }
        } else {
            self.net.hear(&mut self.world, &setup(self.n), word)?;
        }
        out.extend(self.net.take_out());
        Ok(out)
    }

    /// One frame: steps once if allowed, or often to catch up after losing the match.
    fn frame(&mut self) -> Result<Vec<(To, Message)>, NetError> {
        for k in 0..200 {
            if self.lost.is_some() || (k > 0 && !self.net.behind(&self.world)) {
                break;
            }
            if self.net.before_step(&mut self.world)? {
                self.world.step();
            } else {
                self.stalls += (k == 0) as u32;
                break;
            }
        }
        Ok(self.net.take_out())
    }
}

/// The server and the lines to it: each player's inbox, in the order things reached the server.
struct Room {
    up: Vec<bool>,
    left: Vec<bool>,
    epoch: u32,
    inbox: Vec<VecDeque<(u32, Word)>>,
    lag: u32,
    jitter: u32,
    sent: u32,
}

impl Room {
    fn new(n: usize, lag: u32, jitter: u32) -> Room {
        let inbox = vec![VecDeque::new(); n];
        Room { up: vec![true; n], left: vec![false; n], epoch: 0, inbox, lag, jitter, sent: 0 }
    }

    /// Late in bursts, never reordered: TCP keeps order.
    fn put(&mut self, now: u32, to: usize, w: Word) {
        self.sent += 1;
        let late = self.lag + if self.sent.is_multiple_of(2) { self.jitter } else { 0 };
        let at = self.inbox[to].back().map_or(0, |l| l.0).max(now + late);
        self.inbox[to].push_back((at, w));
    }

    fn send(&mut self, now: u32, from: usize, out: Vec<(To, Message)>) {
        for (to, m) in out {
            for i in 0..self.up.len() {
                if self.up[from] && self.up[i] && i != from && to.has(PlayerId(i as u8)) {
                    let m = Message::decode(&m.encode()).unwrap();
                    self.put(now, i, Word::Message(PlayerId(from as u8), m));
                }
            }
        }
    }

    fn others(&self, me: usize) -> Vec<usize> {
        (0..self.up.len()).filter(|&i| i != me && self.up[i]).collect()
    }

    /// `i`'s connection breaks: all that was under way to it is gone.
    fn cut(&mut self, now: u32, i: usize) {
        self.up[i] = false;
        self.inbox[i].clear();
        for o in self.others(i) {
            self.put(now, o, Word::Away(PlayerId(i as u8)));
        }
    }

    fn rejoin(&mut self, now: u32, i: usize) {
        self.up[i] = true;
        // Who left comes last.
        let (left, others): (Vec<_>, Vec<_>) = (0..self.up.len()).filter(|&o| o != i).partition(|&o| self.left[o]);
        for o in others.into_iter().chain(left) {
            let p = PlayerId(o as u8);
            if self.left[o] {
                self.put(now, i, Word::Left(p));
            } else if self.up[o] {
                self.epoch += 1;
                let e = self.epoch;
                self.put(now, i, Word::Back(p, e));
                self.put(now, o, Word::Back(PlayerId(i as u8), e));
            } else {
                self.put(now, i, Word::Away(p));
            }
        }
    }

    fn leave(&mut self, now: u32, i: usize) {
        (self.up[i], self.left[i]) = (false, true);
        self.inbox[i].clear();
        for o in self.others(i) {
            self.put(now, o, Word::Left(PlayerId(i as u8)));
        }
    }

    /// A frame of machine `i`: what has arrived, its orders, a step.
    fn run(&mut self, now: u32, i: usize, m: &mut Machine, orders: Vec<CommandKind>) -> Result<(), NetError> {
        while self.inbox[i].front().is_some_and(|w| w.0 <= now) {
            let (_, w) = self.inbox[i].pop_front().unwrap();
            let out = m.hear(w)?;
            self.send(now, i, out);
        }
        orders.into_iter().for_each(|k| m.net.order(k));
        let out = m.frame()?;
        self.send(now, i, out);
        Ok(())
    }
}

/// Runs `n` machines for `frames` frames over links `delay` frames each way (plus `jitter` on
/// every other message), each player giving `orders(world, player)`.
fn play(
    n: usize,
    frames: u32,
    delay: u32,
    jitter: u32,
    orders: impl FnMut(&World, PlayerId) -> Vec<CommandKind>,
) -> Result<Vec<Machine>, NetError> {
    play_wishing(n, frames, delay, jitter, orders, |_, _| DELAY_TURNS)
}

/// `play`, each machine wishing for `wish(frame, player)` turns of delay before every frame.
fn play_wishing(
    n: usize,
    frames: u32,
    delay: u32,
    jitter: u32,
    mut orders: impl FnMut(&World, PlayerId) -> Vec<CommandKind>,
    mut wish: impl FnMut(u32, PlayerId) -> u32,
) -> Result<Vec<Machine>, NetError> {
    let mut m: Vec<Machine> = (0..n).map(|i| Machine::new(i, n)).collect();
    let mut room = Room::new(n, delay, jitter);
    for now in 0..frames {
        for (i, m) in m.iter_mut().enumerate() {
            let kinds = orders(&m.world, m.me);
            m.net.set_wish(wish(now, m.me));
            room.run(now, i, m, kinds)?;
        }
    }
    Ok(m)
}

/// Each player sends its first two units toward the map centre every 20 seconds or so, at
/// different times on the two sides, plus a supply-gather order once.
fn some_orders(world: &World, me: PlayerId) -> Vec<CommandKind> {
    let t = world.tick();
    let mine = || world.entities().filter(move |e| e.owner == Some(me) && world.rules.def(e.def).is_unit());
    let units: Vec<_> = mine().map(|e| e.id).take(2).collect();
    let mut out = Vec::new();
    if t % 600 == 30 + me.0 as u32 * 17 && !units.is_empty() {
        let c = world.map.width / g2_sim::Fx::from_int(2);
        out.push(CommandKind::Move { units, target: Vec2::new(c, c) });
    }
    if t == 90 + me.0 as u32 {
        out.push(CommandKind::Stop { units: mine().map(|e| e.id).collect() });
    }
    out
}

/// All machines played the same match up to where the one furthest behind stands: the same
/// commands on the same ticks, and the same state when replayed to there; each replay
/// re-simulates. Every one of `givers` gave orders.
fn same_match(m: &[&Machine], givers: &[PlayerId], what: &str) {
    let players = m[0].n;
    let n = m.iter().map(|m| m.world.tick()).min().unwrap();
    let cut = |m: &Machine| {
        let mut r = m.world.replay(&setup(players));
        r.length_ticks = n;
        r.hashes.retain(|&(t, _)| t < n);
        r.commands.retain(|c| c.tick < n);
        r
    };
    let first = cut(m[0]);
    let end = verify_replay(&first, setup(players).map, rules());
    assert!(end.is_ok(), "{what}: {end:?}");
    for m in m {
        let r = cut(m);
        assert_eq!(r.commands, first.commands, "{what}: player {}", m.me.0);
        assert_eq!(r.hashes, first.hashes, "{what}: player {}", m.me.0);
        assert!(verify_replay(&m.world.replay(&setup(players)), setup(players).map, rules()).is_ok(), "{what}");
    }
    for p in givers {
        assert!(first.commands.iter().any(|c| c.player == *p), "{what}: no orders of player {}", p.0);
    }
}

/// The machines step the same match: same state at every turn, same final state, and the match
/// replays from anyone's log. They wait for each other when the link is slow.
#[test]
fn machines_stay_in_step_over_a_slow_link() {
    for (n, delay, jitter) in [(2, 0, 0), (2, 1, 0), (2, 4, 3), (2, 9, 0), (3, 0, 0), (4, 4, 3), (5, 9, 0)] {
        let m = play(n, 30 * 60, delay, jitter, some_orders).unwrap();
        let what = format!("{n} players, {delay}/{jitter}");
        let ticks: Vec<u32> = m.iter().map(|m| m.world.tick()).collect();
        let (low, high) = (ticks.iter().min().unwrap(), ticks.iter().max().unwrap());
        assert!(high - low <= TURN_TICKS * (DELAY_TURNS + 1), "{what}: ticks {ticks:?}");
        let all: Vec<&Machine> = m.iter().collect();
        same_match(&all, &all.iter().map(|m| m.me).collect::<Vec<_>>(), &what);
        // A slow link makes the machines wait; a fast one never does.
        if delay == 0 {
            assert!(m.iter().all(|m| m.stalls == 0), "{what}");
        }
        if delay >= 9 {
            assert!(m.iter().all(|m| m.stalls > 0), "{what}: a slow link is waited for");
        }
    }
}

/// The delay follows the wishes: up at once to the largest, down a turn at a time, each change
/// taking effect on the same turn on every machine, which stay in step throughout (any difference
/// would fail a hash check). Over a link of 9 frames each way (a 600 ms round trip at 30 frames a
/// second) with jitter, a delay raised to fit it ends nearly every stall.
#[test]
fn the_delay_changes_on_the_same_turn_on_every_machine() {
    // The last joiner asks for 7 turns from frame 300, all ask for 4 from 900, and from 1500
    // nobody asks for more than the least.
    for (n, link, jitter) in [(2, 0, 0), (2, 4, 3), (2, 9, 4), (4, 4, 3)] {
        let wish = |now: u32, me: PlayerId| match now {
            300..900 if me.0 as usize == n - 1 => 7,
            900..1500 => 4,
            _ => DELAY_TURNS,
        };
        let m = play_wishing(n, 30 * 70, link, jitter, some_orders, wish).unwrap();
        let what = format!("{n} players, {link}/{jitter}");
        same_match(&m.iter().collect::<Vec<_>>(), &[HOST, JOINER], &what);
        let sa = m[0].net.schedule();
        for b in &m[1..] {
            let sb = b.net.schedule();
            let common = sa.len().min(sb.len());
            assert!(common >= 7, "{what}: changes {sa:?}");
            assert_eq!(sa[..common], sb[..common], "{what}: all switch on the same turns");
        }
        let delays: Vec<u32> = sa.iter().map(|&(_, d)| d).collect();
        assert_eq!(delays[..7], [2, 7, 6, 5, 4, 3, 2], "{what}: up at once, down a turn at a time");
        assert!(sa.windows(2).all(|w| w[0].0 < w[1].0), "{what}: turns in order");
        // Up at once: in force within a round trip and a few turns of the joiner's wish.
        assert!(sa[1].0 * TURN_TICKS <= 300 + 2 * link + 2 * jitter + 6 * TURN_TICKS, "{what}: {sa:?}");
    }
    // The stalls a long link causes, with the delay the protocol had before and with one wished
    // for it: 9 frames each way need 7 turns of delay.
    let stalls = |turns: u32| {
        let m = play_wishing(2, 30 * 60, 9, 4, some_orders, |_, _| turns).unwrap();
        same_match(&[&m[0], &m[1]], &[HOST, JOINER], &format!("{turns} turns"));
        (m[0].stalls + m[1].stalls) as f32 / (2.0 * 30.0 * 60.0)
    };
    let (before, after) = (stalls(DELAY_TURNS), stalls(7));
    println!("600 ms round trip: {:.0}% of frames stalled at 2 turns, {:.1}% at 7", 100.0 * before, 100.0 * after);
    assert!(before > 0.3 && after < 0.02, "stalled {before} before, {after} after");
}

/// What happens to the players of one random match, by a small generator of its own.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, n: u64) -> u64 {
        for shift in [13i32, -7, 17] {
            self.0 ^= if shift > 0 { self.0 << shift } else { self.0 >> -shift };
        }
        (self.0 >> 8) % n
    }
}

/// Connections break at random moments, also several at once and again while coming back; some
/// players lose the match with it; some leave for good. The match goes on for whoever stays, who
/// all played the same one, with orders of theirs from after the last trouble; and whoever left is
/// out on the same tick everywhere.
#[test]
fn breaks_losses_and_departures_keep_the_rest_in_step() {
    let run = |k: u64| (k..CASES).step_by(THREADS as usize).map(random_match).collect::<Vec<_>>();
    let seen: Vec<[u32; 4]> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..THREADS).map(|k| s.spawn(move || run(k))).collect();
        runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    let seen = [0, 1, 2, 3].map(|i| seen.iter().map(|s| s[i]).sum::<u32>());
    println!("departures, losses, breaks, matches that went on: {seen:?}");
    assert!(seen.iter().all(|&k| k as u64 > CASES / 2), "{seen:?}");
}

/// Counts the departures, losses and breaks, and whether anyone stayed to play on.
fn random_match(case: u64) -> [u32; 4] {
    let mut seen = [0u32; 4];
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15 ^ (case * 0x1_0000_01b3));
    let n = 2 + (case % 4) as usize;
    let mut room = Room::new(n, [1, 4, 9][dice.roll(3) as usize], dice.roll(4) as u32);
    let mut m: Vec<Machine> = (0..n).map(|i| Machine::new(i, n)).collect();
    let (mut back_at, mut late, trouble, frames) = (vec![0; n], vec![0; n], 1000, 1900);
    let what = |now: u32| format!("case {case}, {n} players, frame {now}");
    for now in 0..frames {
        if now + 300 == frames {
            late = m.iter().map(|m| m.world.tick()).collect();
        }
        for i in 0..n {
            if room.left[i] {
                continue;
            }
            if !room.up[i] && now >= back_at[i] {
                room.rejoin(now, i);
            }
            // The first troubles come at once, before anyone has heard anything.
            if now < trouble && dice.roll(120) == 0 {
                let staying = room.left.iter().filter(|l| !**l).count();
                let someone_has_it = m.iter().enumerate().any(|(k, m)| k != i && !room.left[k] && m.lost.is_none());
                match dice.roll(6) {
                    0 if staying > 1 => {
                        room.leave(now, i);
                        seen[0] += 1;
                        // The last one left with the match may have been waited for by others.
                        continue;
                    }
                    1 | 2 if someone_has_it => {
                        m[i].lost = Some(Regain::new(build_id(rules())));
                        m[i].net = Lockstep::new(m[i].me, []);
                        seen[1] += 1;
                    }
                    _ => {
                        m[i].net.cut_off();
                        if let Some(r) = &mut m[i].lost {
                            r.cut_off();
                        }
                        seen[2] += 1;
                    }
                }
                if room.up[i] {
                    room.cut(now, i);
                }
                back_at[i] = now + dice.roll(60) as u32;
            }
            let kinds = if m[i].lost.is_some() { Vec::new() } else { some_orders(&m[i].world, m[i].me) };
            m[i].net.set_wish(2 + (now / 170 + i as u32) * 5 % 9);
            match room.run(now, i, &mut m[i], kinds) {
                // Whoever still had the match left: nothing to go on with.
                Err(NetError::Nobody) => room.leave(now, i),
                r => r.unwrap_or_else(|e| panic!("{}: player {i}: {e:?}", what(now))),
            }
        }
    }
    let stay: Vec<&Machine> = m.iter().enumerate().filter(|(i, _)| !room.left[*i]).map(|(_, m)| m).collect();
    for s in &stay {
        assert!(s.lost.is_none(), "{}: player {} never got the match back", what(frames), s.me.0);
        assert!(
            s.world.tick() > late[s.me.0 as usize] + 100,
            "{}: player {} stuck at {}, waiting for {:?}",
            what(frames),
            s.me.0,
            s.world.tick(),
            s.net.waits_for(&s.world)
        );
    }
    if !stay.is_empty() {
        same_match(&stay, &[], &what(frames));
        seen[3] += 1;
        let log = stay[0].world.replay(&setup(n)).commands;
        for (i, left) in room.left.iter().enumerate() {
            let out = log.iter().filter(|c| c.player.0 as usize == i && c.kind == CommandKind::Surrender).count();
            assert_eq!(out, *left as usize, "{}: player {i}", what(frames));
        }
    }
    seen
}

const CASES: u64 = 400;
const THREADS: u64 = 8;

/// A machine whose state differs is caught at the next hash check, by name.
#[test]
fn a_desync_is_detected() {
    let mut m: Vec<Machine> = (0..3).map(|i| Machine::new(i, 3)).collect();
    let mut room = Room::new(3, 1, 0);
    let own = |m: &Machine| {
        m.world.entities().find(|e| e.owner == Some(m.me) && m.world.rules.def(e.def).is_unit()).unwrap().id
    };
    for now in 0..30 * 10 {
        if now == 40 {
            // Bypasses the lockstep: only this world gets the order.
            let units = vec![own(&m[2])];
            m[2].world.submit(PlayerId(2), CommandKind::Move { units, target: Vec2::from_int(10, 10) });
        }
        for (i, m) in m.iter_mut().enumerate().take(2) {
            if let Err(e) = room.run(now, i, m, Vec::new()) {
                let NetError::Desync { player, tick, mine, theirs } = e else { panic!("{e:?}") };
                assert_ne!(mine, theirs);
                assert_eq!(player, PlayerId(2));
                assert!(tick > 40 && tick <= 40 + 2 * g2_sim::replay::HASH_INTERVAL, "caught at {tick}");
                return;
            }
        }
        let _ = room.run(now, 2, &mut m[2], Vec::new());
    }
    panic!("no desync reported");
}

/// A machine never steps into a turn without everyone's orders for it, and a turn out of order,
/// or with a hash check that isn't the next one, is a protocol error.
#[test]
fn a_machine_waits_for_the_others_and_refuses_gaps() {
    let hear = |m: &mut Machine, from: u8, t: Turn| m.hear(Word::Message(PlayerId(from), Message::Turn(t)));
    let turn = |turn: u32, check: Option<(u32, u64)>| Turn { turn, commands: vec![], check, wish: 2, delay: None };
    let mut a = Machine::new(0, 3);
    let hash = a.world.state_hash();
    // Nothing from the others: the first `DELAY_TURNS` turns need no orders, then it waits. It
    // has sent its orders for each turn up to `DELAY_TURNS` ahead of where it stands.
    let mut sent = Vec::new();
    for _ in 0..100 {
        sent.extend(a.frame().unwrap());
    }
    assert_eq!(a.world.tick(), DELAY_TURNS * TURN_TICKS);
    let turns: Vec<u32> = sent
        .iter()
        .map(|(to, m)| if let (To(0b110), Message::Turn(t)) = (to, m) { t.turn } else { panic!() })
        .collect();
    assert_eq!(turns, (DELAY_TURNS..=2 * DELAY_TURNS).collect::<Vec<_>>());
    // One of the two is not enough.
    hear(&mut a, 1, turn(DELAY_TURNS, Some((0, hash)))).unwrap();
    a.frame().unwrap();
    assert_eq!((a.world.tick(), a.net.waits_for(&a.world)), (DELAY_TURNS * TURN_TICKS, vec![PlayerId(2)]));
    hear(&mut a, 2, turn(DELAY_TURNS, Some((0, hash)))).unwrap();
    a.frame().unwrap();
    assert_eq!(a.world.tick(), DELAY_TURNS * TURN_TICKS + 1);
    let refused = |r: Result<_, NetError>| matches!(r, Err(NetError::Protocol(_)));
    assert!(refused(hear(&mut a, 1, turn(DELAY_TURNS + 2, None))));
    // The checks come in order, and don't stay away.
    for check in [Some((3, 1)), Some((30, 1))] {
        assert!(refused(hear(&mut Machine::new(0, 2), 1, turn(DELAY_TURNS, check))), "{check:?}");
    }
    let mut b = Machine::new(0, 2);
    let silent = (DELAY_TURNS..60).find_map(|t| hear(&mut b, 1, turn(t, None)).err());
    assert!(matches!(silent, Some(NetError::Protocol(_))));
    // Only the leader sets the delay, and only within its bounds.
    let first = |delay: u32| Turn { delay: Some(delay as u8), ..turn(DELAY_TURNS, Some((0, hash))) };
    assert!(refused(hear(&mut Machine::new(0, 3), 1, first(4))));
    assert!(refused(hear(&mut Machine::new(1, 3), 2, first(4))));
    assert!(refused(hear(&mut Machine::new(1, 3), 0, first(MAX_DELAY_TURNS + 1))));
    assert!(hear(&mut Machine::new(1, 3), 0, first(4)).is_ok());
    // Nobody speaks who isn't in the match.
    assert!(refused(hear(&mut Machine::new(1, 3), 5, turn(DELAY_TURNS, None))));
}

/// A handover from another version, a damaged one, or one that makes no sense is refused.
#[test]
fn an_unsound_handover_is_refused() {
    let mut m = play(3, 200, 1, 0, some_orders).unwrap();
    m[0].hear(Word::Back(JOINER, 4)).unwrap();
    let lost = Message::Lost { protocol: PROTOCOL, build: 1, epoch: 4 };
    let bytes: Vec<u8> = m[0]
        .hear(Word::Message(JOINER, lost))
        .unwrap()
        .into_iter()
        .flat_map(|(_, m)| if let Message::Match { bytes, .. } = m { bytes } else { panic!() })
        .collect();
    let build = build_id(rules());
    assert_eq!(Handover::decode(&bytes, PROTOCOL + 1, build), Err(NetError::Version));
    assert_eq!(Handover::decode(&bytes, PROTOCOL, build + 1), Err(NetError::Version));
    for cut in 0..bytes.len() {
        assert!(matches!(Handover::decode(&bytes[..cut], PROTOCOL, build), Err(NetError::Protocol(_))), "{cut}");
    }
    let h = Handover::decode(&bytes, PROTOCOL, build).unwrap();
    assert!(Lockstep::restore(JOINER, &h).is_ok());
    assert!(Lockstep::restore(PlayerId(3), &h).is_err(), "nobody's seat");
    let players = |edit: &dyn Fn(&mut g2_sim::net::Progress)| {
        let mut h = h.clone();
        edit(&mut h.players[2]);
        h
    };
    for bad in [
        players(&|p| p.next = 0),
        players(&|p| p.check = 7),
        players(&|p| p.player = JOINER),
        players(&|p| p.player = PlayerId(6)),
        Handover { schedule: vec![], ..h.clone() },
        Handover { schedule: vec![(0, 2), (9, 200)], ..h.clone() },
        Handover { schedule: vec![(0, 2), (9, 3), (9, 2)], ..h.clone() },
    ] {
        assert!(Lockstep::restore(JOINER, &bad).is_err());
    }
}

/// Every message survives its byte encoding, and garbage is refused, never a panic.
#[test]
fn messages_round_trip_and_garbage_is_refused() {
    let setup = new_world(2).replay(&setup(2));
    let t = Turn { turn: 9, commands: vec![], check: None, wish: 2, delay: None };
    let seat = |name: &str, ready| Chair::Taken { name: name.into(), ready };
    let msgs = [
        Message::Hello { protocol: 1, build: 7, setup: setup.clone(), you: PlayerId(7) },
        Message::Join { protocol: 1, build: u64::MAX },
        Message::Turn(Turn { turn: 9, commands: vec![], check: None, wish: 2, delay: None }),
        Message::Turn(Turn {
            turn: 12,
            commands: vec![CommandKind::Surrender, CommandKind::Power { slot: 0, at: Vec2::from_int(3, 4) }],
            check: Some((30, 0xdead_beef)),
            wish: 7,
            delay: Some(5),
        }),
        Message::Ping { stamp: 1 },
        Message::Pong { stamp: u64::MAX },
        Message::Resume { epoch: 2, next: vec![(HOST, 77), (JOINER, 80)], out: vec![(JOINER, 80)], doubt: 9 },
        Message::Nothing { epoch: 2 },
        Message::Relay { player: JOINER, turns: vec![t.clone(), t.clone()] },
        Message::Held { player: JOINER, next: 10, turns: vec![t.clone()] },
        Message::Drop { player: HOST, from: 10, turns: vec![] },
        Message::Lost { protocol: 8, build: 7, epoch: 1 },
        Message::Match { epoch: 1, part: 0, parts: 2, bytes: vec![1, 2, 3] },
        Message::Lobby {
            protocol: 3,
            build: 7,
            setup,
            chairs: vec![seat("Hôte", true), Chair::Open, Chair::Ai, seat("", false)],
            you: 3,
            revision: 4,
        },
        Message::Seat(g2_sim::net::Seat {
            name: "Joiner".into(),
            faction: g2_sim::Faction::Gla,
            general: Some(g2_sim::GeneralId(2)),
            ready: Some(4),
        }),
        Message::Seat(g2_sim::net::Seat {
            name: String::new(),
            faction: g2_sim::Faction::Eu,
            general: None,
            ready: None,
        }),
    ];
    for m in &msgs {
        let bytes = m.encode();
        assert_eq!(&Message::decode(&bytes).unwrap(), m);
        for cut in 0..bytes.len() {
            assert!(Message::decode(&bytes[..cut]).is_err(), "{m:?} cut at {cut}");
        }
    }
    let mut huge = vec![2u8, 0, 0, 0, 0];
    huge.extend_from_slice(&u32::MAX.to_le_bytes());
    assert!(Message::decode(&huge).is_err());
}

/// The build id is stable for one build and changes with any rules table, so two releases
/// with different numbers refuse each other at the handshake.
#[test]
fn the_build_id_follows_the_rules() {
    use g2_sim::net::build_id;
    let base = rules();
    assert_eq!(build_id(base), build_id(base));
    let leak = |defs: Vec<g2_sim::Def>, upgrades: Vec<g2_sim::defs::Upgrade>| -> &'static g2_sim::Rules {
        Box::leak(Box::new(g2_sim::Rules {
            defs: Box::leak(defs.into_boxed_slice()),
            upgrades: Box::leak(upgrades.into_boxed_slice()),
            ..*base
        }))
    };
    let mut defs = base.defs.to_vec();
    defs[0].hp += 1;
    assert_ne!(build_id(base), build_id(leak(defs, base.upgrades.to_vec())));
    let mut upgrades = base.upgrades.to_vec();
    upgrades[0].cost.credits += 1;
    assert_ne!(build_id(base), build_id(leak(base.defs.to_vec(), upgrades)), "an upgrade's price is part of the id");
    let mut support = base.support.to_vec();
    support[0].1.cooldown_ticks += 1;
    let edited = Box::leak(Box::new(g2_sim::Rules { support: Box::leak(support.into_boxed_slice()), ..*base }));
    assert_ne!(build_id(base), build_id(edited), "a support power's recharge is part of the id");
}
