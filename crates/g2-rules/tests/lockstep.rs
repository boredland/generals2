//! Two machines playing one match in lockstep over a simulated link, driven only through the
//! public `net` API: messages go through their byte encoding, arrive late and in bursts.

use g2_rules::{crater_ridge, rules};
use g2_sim::net::{DELAY_TURNS, Handover, Lockstep, MAX_DELAY_TURNS, Message, NetError, PROTOCOL, TURN_TICKS, Turn};
use g2_sim::{CommandKind, Faction, MatchSetup, PlayerId, PlayerSetup, Vec2, World, verify_replay};

const HOST: PlayerId = PlayerId(0);
const JOINER: PlayerId = PlayerId(1);

fn setup() -> MatchSetup {
    let players = [Faction::Eu, Faction::Gla]
        .map(|faction| PlayerSetup { faction, starting_credits: 10_000, ai: None, general: None, team: 0 })
        .to_vec();
    MatchSetup { map: crater_ridge(), seed: 7, players }
}

/// One machine: its world, its lockstep side, and messages in flight to it with the frame
/// they arrive on.
struct Machine {
    world: World,
    net: Lockstep,
    inbox: Vec<(u32, Vec<u8>)>,
    stalls: u32,
}

impl Machine {
    fn new(me: PlayerId, peer: PlayerId) -> Machine {
        Machine { world: World::new(&setup(), rules()), net: Lockstep::new(me, peer), inbox: Vec::new(), stalls: 0 }
    }

    /// One frame: take in what has arrived, then step once if allowed. Returns the turns sent.
    fn frame(&mut self, now: u32) -> Result<Vec<Turn>, NetError> {
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.inbox).into_iter().partition(|m| m.0 <= now);
        self.inbox = later;
        for (_, bytes) in due {
            let Message::Turn(t) = Message::decode(&bytes).unwrap() else { panic!("not a turn") };
            self.net.receive(&mut self.world, t)?;
        }
        let mut out = Vec::new();
        if self.net.before_step(&mut self.world, &mut out)? {
            self.world.step();
        } else {
            self.stalls += 1;
        }
        Ok(out)
    }
}

/// Runs both machines for `frames` frames with a link `delay` frames each way (plus `jitter`
/// on every other message), each player giving `orders(machine, tick)`.
fn play(
    frames: u32,
    delay: u32,
    jitter: u32,
    orders: impl FnMut(&World, PlayerId) -> Vec<CommandKind>,
) -> Result<[Machine; 2], NetError> {
    play_wishing(frames, delay, jitter, orders, |_, _| DELAY_TURNS)
}

/// `play`, each machine wishing for `wish(frame, player)` turns of delay before every frame.
fn play_wishing(
    frames: u32,
    delay: u32,
    jitter: u32,
    mut orders: impl FnMut(&World, PlayerId) -> Vec<CommandKind>,
    mut wish: impl FnMut(u32, PlayerId) -> u32,
) -> Result<[Machine; 2], NetError> {
    let mut m = [Machine::new(HOST, JOINER), Machine::new(JOINER, HOST)];
    let mut sent = 0u32;
    for now in 0..frames {
        for i in 0..2 {
            let me = m[i].net.me();
            for kind in orders(&m[i].world, me) {
                m[i].net.order(kind);
            }
            m[i].net.set_wish(wish(now, me));
            for t in m[i].frame(now)? {
                sent += 1;
                // Late in bursts, never reordered: TCP keeps order, so each message arrives no
                // earlier than the one before it.
                let lag = delay + if sent.is_multiple_of(2) { jitter } else { 0 };
                let at = m[1 - i].inbox.last().map_or(0, |l| l.0).max(now + lag);
                m[1 - i].inbox.push((at, Message::Turn(t).encode()));
            }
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

/// Both machines played the same match up to where the one behind stands: the same commands
/// on the same ticks, and the same state when replayed to there; each replay re-simulates.
fn same_match(a: &Machine, b: &Machine, what: &str) {
    let n = a.world.tick().min(b.world.tick());
    let cut = |m: &Machine| {
        let mut r = m.world.replay(&setup());
        r.length_ticks = n;
        r.hashes.retain(|&(t, _)| t <= n);
        r.commands.retain(|c| c.tick < n);
        r
    };
    let (ra, rb) = (cut(a), cut(b));
    assert_eq!(verify_replay(&ra, crater_ridge(), rules()), verify_replay(&rb, crater_ridge(), rules()), "{what}");
    assert!(verify_replay(&ra, crater_ridge(), rules()).is_ok(), "{what}");
    assert_eq!(ra.commands, rb.commands, "{what}");
    assert!(ra.commands.iter().any(|c| c.player == HOST) && ra.commands.iter().any(|c| c.player == JOINER), "{what}");
    for m in [a, b] {
        assert!(verify_replay(&m.world.replay(&setup()), crater_ridge(), rules()).is_ok(), "{what}");
    }
}

/// The two machines step the same match: same state at every turn, same final state, and the
/// match replays from either one's log. They wait for each other when the link is slow.
#[test]
fn two_machines_stay_in_step_over_a_slow_link() {
    for (delay, jitter) in [(0, 0), (1, 0), (4, 3), (9, 0)] {
        let [a, b] = play(30 * 60, delay, jitter, some_orders).unwrap();
        let (ta, tb) = (a.world.tick(), b.world.tick());
        assert!(ta.abs_diff(tb) <= TURN_TICKS * (DELAY_TURNS + 1), "{delay}/{jitter}: ticks {ta} vs {tb}");
        same_match(&a, &b, &format!("{delay}/{jitter}"));
        // A slow link makes the machines wait; a fast one never does.
        if delay == 0 {
            assert_eq!(a.stalls + b.stalls, 0);
        }
        if delay >= 9 {
            assert!(a.stalls > 0 && b.stalls > 0, "a slow link is waited for");
        }
    }
}

/// The delay follows the wishes: up at once to the larger of both, down a turn at a time,
/// each change taking effect on the same turn on both machines, which stay in step throughout
/// (any difference would fail a hash check). Over a link of 9 frames each way (a 600 ms round
/// trip at 30 frames a second) with jitter, a delay raised to fit it ends nearly every stall.
#[test]
fn the_delay_changes_on_the_same_turn_on_both_machines() {
    // The joiner asks for 7 turns from frame 300, both ask for 4 from 900, and from 1500
    // nobody asks for more than the least.
    let wish = |now: u32, me: PlayerId| match now {
        300..900 if me == JOINER => 7,
        900..1500 => 4,
        _ => DELAY_TURNS,
    };
    for (link, jitter) in [(0, 0), (4, 3), (9, 4)] {
        let [a, b] = play_wishing(30 * 70, link, jitter, some_orders, wish).unwrap();
        let what = format!("{link}/{jitter}");
        same_match(&a, &b, &what);
        let (sa, sb) = (a.net.schedule(), b.net.schedule());
        let common = sa.len().min(sb.len());
        assert!(common >= 7, "{what}: changes {sa:?}");
        assert_eq!(sa[..common], sb[..common], "{what}: both switch on the same turns");
        let delays: Vec<u32> = sa.iter().map(|&(_, d)| d).collect();
        assert_eq!(delays[..7], [2, 7, 6, 5, 4, 3, 2], "{what}: up at once, down a turn at a time");
        assert!(sa.windows(2).all(|w| w[0].0 < w[1].0), "{what}: turns in order");
        // Up at once: in force within a round trip and a few turns of the joiner's wish.
        assert!(sa[1].0 * TURN_TICKS <= 300 + 2 * link + 2 * jitter + 6 * TURN_TICKS, "{what}: {sa:?}");
    }
    // The stalls a long link causes, with the delay the protocol had before and with one wished
    // for it: 9 frames each way need 7 turns of delay.
    let stalls = |turns: u32| {
        let [a, b] = play_wishing(30 * 60, 9, 4, some_orders, |_, _| turns).unwrap();
        same_match(&a, &b, &format!("{turns} turns"));
        (a.stalls + b.stalls) as f32 / (2.0 * 30.0 * 60.0)
    };
    let (before, after) = (stalls(DELAY_TURNS), stalls(7));
    println!("600 ms round trip: {:.0}% of frames stalled at 2 turns, {:.1}% at 7", 100.0 * before, 100.0 * after);
    assert!(before > 0.3 && after < 0.02, "stalled {before} before, {after} after");
}

/// Links that break again and again, everything on them lost, while the delay goes up and down:
/// each time either both machines still hold the match and send again what the other missed, or
/// one lost it and gets it from the other. Both end up having played the same match, every hash
/// check passed, with orders of both players from after the last break.
#[test]
fn a_broken_link_or_a_lost_machine_goes_on_where_it_was() {
    let wish = |now: u32, me: PlayerId| 2 + (now / 170 + u32::from(me.0)) * 5 % 9;
    for case in 0..12u32 {
        let (lag, jitter) = ([1, 4, 9][case as usize % 3], [0, 3][case as usize % 2]);
        let mut m = [Machine::new(HOST, JOINER), Machine::new(JOINER, HOST)];
        let (mut sent, mut up, mut breaks) = (0u32, true, 0);
        for now in 0..30 * 60 {
            // The first break comes at once, before either has heard anything.
            let phase = (now + 7 * case) % 211;
            if now == 0 && case % 4 == 3 || phase == 150 {
                up = false;
                m.iter_mut().for_each(|m| m.inbox.clear());
            }
            if phase == 185 && !up {
                up = true;
                breaks += 1;
                let lost = (breaks + case) as usize % 3;
                if lost < 2 {
                    let h = m[1 - lost].net.handover(&m[1 - lost].world, &setup(), 5);
                    m[lost] = restored(m[lost].net.me(), m[1 - lost].net.me(), &h);
                } else {
                    for i in 0..2 {
                        let again = m[i].net.again(m[1 - i].net.next_recv()).unwrap();
                        m[1 - i].inbox.extend(again.into_iter().map(|t| (now + lag, Message::Turn(t).encode())));
                    }
                }
            }
            for i in 0..2 {
                let me = m[i].net.me();
                for kind in some_orders(&m[i].world, me) {
                    m[i].net.order(kind);
                }
                m[i].net.set_wish(wish(now, me));
                for t in m[i].frame(now).unwrap_or_else(|e| panic!("{case}: {e:?} at frame {now}")) {
                    sent += 1;
                    let late = lag + if sent.is_multiple_of(2) { jitter } else { 0 };
                    let at = m[1 - i].inbox.last().map_or(0, |l| l.0).max(now + late);
                    if up {
                        m[1 - i].inbox.push((at, Message::Turn(t).encode()));
                    }
                }
            }
        }
        let [a, b] = &m;
        assert!(breaks >= 8, "{case}: {breaks} breaks");
        assert!(a.world.tick().min(b.world.tick()) > 900, "{case}: ticks {} / {}", a.world.tick(), b.world.tick());
        same_match(a, b, &format!("{case}"));
    }
}

/// A machine that knows of a match only what the handover tells, played up to where it goes on.
fn restored(me: PlayerId, peer: PlayerId, h: &Handover) -> Machine {
    let mut bytes = Vec::new();
    for m in h.messages(3) {
        let Message::Match { bytes: b, epoch: 3, .. } = Message::decode(&m.encode()).unwrap() else { panic!() };
        bytes.extend(b);
    }
    let h2 = Handover::decode(&bytes, PROTOCOL, 5).unwrap();
    assert_eq!(&h2, h);
    let mut m = Machine::new(me, peer);
    for c in &h2.replay.commands {
        m.world.schedule(c.clone());
    }
    m.net = Lockstep::restore(me, peer, &h2).unwrap();
    while m.world.tick() < m.net.caught_up_at() {
        m.world.step();
    }
    m.net.caught_up(&m.world).unwrap();
    m
}

/// A handover from another version, a damaged one, or one that makes no sense is refused.
#[test]
fn an_unsound_handover_is_refused() {
    let [a, _] = play(200, 1, 0, some_orders).unwrap();
    let h = a.net.handover(&a.world, &setup(), 5);
    let bytes: Vec<u8> = h
        .messages(1)
        .into_iter()
        .flat_map(|m| if let Message::Match { bytes, .. } = m { bytes } else { panic!() })
        .collect();
    assert_eq!(Handover::decode(&bytes, PROTOCOL + 1, 5), Err(NetError::Version));
    assert_eq!(Handover::decode(&bytes, PROTOCOL, 6), Err(NetError::Version));
    for cut in 0..bytes.len() {
        assert!(matches!(Handover::decode(&bytes[..cut], PROTOCOL, 5), Err(NetError::Protocol(_))), "{cut}");
    }
    for bad in [
        Handover { next_send: 0, ..h.clone() },
        Handover { next_recv: h.next_recv + 500, ..h.clone() },
        Handover { schedule: vec![], ..h.clone() },
        Handover { schedule: vec![(0, 2), (9, 200)], ..h.clone() },
        Handover { schedule: vec![(0, 2), (9, 3), (9, 2)], ..h.clone() },
    ] {
        assert!(Lockstep::restore(JOINER, HOST, &bad).is_err());
    }
    assert!(a.net.again(0).is_err(), "too old to have kept");
    assert!(a.net.again(9_999).is_err(), "never sent");
}

/// A machine whose state differs is caught at the next hash check.
#[test]
fn a_desync_is_detected() {
    let mut m = [Machine::new(HOST, JOINER), Machine::new(JOINER, HOST)];
    let dozer =
        m[1].world.entities().find(|e| e.owner == Some(JOINER) && e.def == g2_rules::ids::GLA_WORKER).unwrap().id;
    let mut found = None;
    for now in 0..30 * 10 {
        if now == 40 {
            // Bypasses the lockstep: only the joiner's world gets this order.
            m[1].world.submit(JOINER, CommandKind::Move { units: vec![dozer], target: Vec2::from_int(10, 10) });
        }
        for i in 0..2 {
            match m[i].frame(now) {
                Ok(out) => {
                    for t in out {
                        m[1 - i].inbox.push((now + 1, Message::Turn(t).encode()));
                    }
                }
                Err(e) => {
                    found.get_or_insert(e);
                }
            }
        }
    }
    let Some(NetError::Desync { tick, mine, theirs }) = found else { panic!("no desync reported: {found:?}") };
    assert_ne!(mine, theirs);
    assert!(tick > 40 && tick <= 40 + 2 * g2_sim::replay::HASH_INTERVAL, "caught at {tick}");
}

/// A machine never steps into a turn without the peer's orders for it, and a turn out of
/// order, or with a hash check that isn't the one it must carry, is a protocol error.
#[test]
fn a_machine_waits_for_the_peer_and_refuses_gaps() {
    let mut a = Machine::new(HOST, JOINER);
    let mut sent = Vec::new();
    // Nothing from the peer: the first `DELAY_TURNS` turns need no peer orders, then it waits.
    // It has sent its orders for each turn up to `DELAY_TURNS` ahead of where it stands.
    for now in 0..100 {
        sent.extend(a.frame(now).unwrap());
    }
    assert_eq!(a.world.tick(), DELAY_TURNS * TURN_TICKS);
    let turns: Vec<u32> = sent.iter().map(|t| t.turn).collect();
    assert_eq!(turns, (DELAY_TURNS..=2 * DELAY_TURNS).collect::<Vec<_>>());
    let turn = |turn: u32, check: Option<(u32, u64)>| Turn { turn, commands: vec![], check, wish: 2, delay: None };
    let skip = turn(DELAY_TURNS + 1, None);
    assert!(matches!(a.net.receive(&mut a.world, skip), Err(NetError::Protocol(_))));
    // The first turn is sent on tick 0, a hash tick: it must carry the check for tick 0.
    for check in [None, Some((3, 1)), Some((30, 1))] {
        let mut b = Machine::new(HOST, JOINER);
        let t = turn(DELAY_TURNS, check);
        assert!(matches!(b.net.receive(&mut b.world, t), Err(NetError::Protocol(_))), "{check:?}");
    }
    // A non-hash tick must carry none.
    let mut c = Machine::new(HOST, JOINER);
    let ok = turn(DELAY_TURNS, Some((0, c.world.state_hash())));
    c.net.receive(&mut c.world, ok).unwrap();
    let extra = turn(DELAY_TURNS + 1, Some((TURN_TICKS, 1)));
    assert!(matches!(c.net.receive(&mut c.world, extra), Err(NetError::Protocol(_))));
    // Only the host sets the delay, and only within its bounds.
    let mut host = Machine::new(HOST, JOINER);
    let from_joiner = Turn { delay: Some(4), ..turn(DELAY_TURNS, Some((0, host.world.state_hash()))) };
    assert!(matches!(host.net.receive(&mut host.world, from_joiner), Err(NetError::Protocol(_))));
    let mut joiner = Machine::new(JOINER, HOST);
    let too_long = Turn { delay: Some(MAX_DELAY_TURNS as u8 + 1), ..turn(DELAY_TURNS, Some((0, 0))) };
    assert!(matches!(joiner.net.receive(&mut joiner.world, too_long), Err(NetError::Protocol(_))));
}

/// Every message survives its byte encoding, and garbage is refused, never a panic.
#[test]
fn messages_round_trip_and_garbage_is_refused() {
    let setup = World::new(&setup(), rules()).replay(&setup());
    let msgs = [
        Message::Hello { protocol: 1, build: 7, setup: setup.clone() },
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
        Message::Resume { epoch: 2, next: 77 },
        Message::Lost { protocol: 8, build: 7, epoch: 1 },
        Message::Match { epoch: 1, part: 0, parts: 2, bytes: vec![1, 2, 3] },
        Message::Lobby { protocol: 3, build: 7, setup, revision: 4, name: "Hôte".into() },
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
