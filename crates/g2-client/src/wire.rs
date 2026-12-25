//! The connection the players' games talk over: a room on the multiplayer server
//! (`server/index.js`), which gives the host a code, lets others in by it and passes their
//! messages on. Each has a seat number: in the lobby the host 0 and the others as they come; in a
//! match everyone their player's. In a browser a WebSocket, whose events land in an inbox the frame loop
//! empties. Natively, for tests and headless renders only, the same room inside this process,
//! with the delays of a long link on request.

/// What a room said since the last look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The host's room is open: its code.
    Code(String),
    /// Someone took that seat; to a guest, the host's.
    Peer(u8),
    /// Someone left that seat, in the lobby.
    Gone(u8),
    /// What this player comes back to their seat by, once the match began (`Socket::rejoin`).
    Seat(String),
    /// The match began: seats are players from here on.
    Start,
    /// In a match: that player's connection broke. Their seat is kept for a while.
    Away(u8),
    /// In a match: that player can be reached again, over a link both know by this number.
    Back(u8, u32),
    /// In a match: that player is out for good.
    Left(u8),
    /// That player's page is still there, whatever its game does (a tab in the background draws no
    /// frames).
    #[cfg_attr(not(target_arch = "wasm32"), expect(dead_code))]
    Alive(u8),
    /// A message from that player's game.
    Bytes(u8, Vec<u8>),
    /// The server answered: this connection works.
    #[cfg_attr(not(target_arch = "wasm32"), expect(dead_code))]
    Here,
    /// The connection broke, without a word from the server.
    #[cfg_attr(not(any(target_arch = "wasm32", test)), expect(dead_code))]
    Lost,
    /// The server ended the connection, and why. Nothing follows.
    Closed(String),
}

pub use imp::{ECHOES, Games, Socket};

/// An open game, as the server lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub code: String,
    pub name: String,
    pub map: String,
    /// Against the Onslaught's waves.
    pub waves: bool,
    /// Players there, of how many.
    pub taken: u8,
    pub total: u8,
    pub build: String,
}

impl Listed {
    /// A line of the server's list (`writeGames` in `server/protocol.js`).
    pub fn read(line: &str) -> Option<Listed> {
        let f: Vec<&str> = line.split('\t').collect();
        let &[code, name, map, waves, taken, total, build] = f.as_slice() else { return None };
        Some(Listed {
            code: code.into(),
            name: name.into(),
            map: map.into(),
            waves: waves == "1",
            taken: taken.parse().ok()?,
            total: total.parse().ok()?,
            build: build.into(),
        })
    }

    /// A seat is free.
    pub fn open(&self) -> bool {
        self.taken < self.total
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::{Event, Listed};
    use std::cell::{Cell, RefCell};
    use std::collections::{BTreeMap, VecDeque};
    use std::rc::Rc;

    use wasm_bindgen::JsCast;
    use wasm_bindgen::prelude::*;
    use web_sys::{BinaryType, CloseEvent, MessageEvent, WebSocket, XmlHttpRequest};

    /// How often an open connection tells the other player's page this one is still there.
    const ALIVE_MS: i32 = 5_000;
    /// The server answers this page every `ALIVE_MS`, so its silence means a broken connection.
    pub const ECHOES: bool = true;

    /// The browser's side of a connection. These hold JavaScript values, which stay on this
    /// thread, so `Socket` (part of Bevy resources) only holds a number for them.
    struct Open {
        ws: WebSocket,
        inbox: Rc<RefCell<VecDeque<Event>>>,
        beat: i32,
        _message: Closure<dyn FnMut(MessageEvent)>,
        _close: Closure<dyn FnMut(CloseEvent)>,
        _beat: Closure<dyn FnMut()>,
    }

    thread_local! {
        static SOCKETS: RefCell<BTreeMap<u32, Open>> = const { RefCell::new(BTreeMap::new()) };
        static NEXT: Cell<u32> = const { Cell::new(0) };
        static LIST: RefCell<Option<Result<String, String>>> = const { RefCell::new(None) };
    }

    pub struct Socket {
        id: u32,
        /// Why it never opened, told once.
        failed: Option<String>,
    }

    impl Socket {
        pub fn host() -> Socket {
            Socket::open("host")
        }

        pub fn join(code: &str) -> Socket {
            Socket::open(&format!("join/{}", js_sys::encode_uri_component(code)))
        }

        /// Back to the seat of a running match (`Event::Seat`).
        pub fn rejoin(seat: &str) -> Socket {
            Socket::open(&format!("rejoin/{seat}"))
        }

        /// Connected to nothing.
        pub fn closed() -> Socket {
            Socket { id: NEXT.replace(NEXT.get() + 1), failed: None }
        }

        fn open(path: &str) -> Socket {
            let id = NEXT.replace(NEXT.get() + 1);
            let failed = connect(id, path).err().map(|_| "the server can't be reached".to_owned());
            Socket { id, failed }
        }

        pub fn poll(&mut self) -> Option<Event> {
            if let Some(why) = self.failed.take() {
                return Some(Event::Closed(why));
            }
            SOCKETS.with_borrow(|s| s.get(&self.id)?.inbox.borrow_mut().pop_front())
        }

        pub fn text(&self, line: &str) {
            // A closed connection shows up on the receiving side.
            SOCKETS.with_borrow(|s| s.get(&self.id).map(|o| o.ws.send_with_str(line).is_ok()));
        }

        /// `to`: the seats it is for, a bit each.
        pub fn bytes(&self, to: u8, b: &[u8]) {
            let b = [&[to], b].concat();
            SOCKETS.with_borrow(|s| s.get(&self.id).map(|o| o.ws.send_with_u8_array(&b).is_ok()));
        }
    }

    impl Drop for Socket {
        /// What was sent before still goes out: a WebSocket closes after its last message.
        fn drop(&mut self) {
            if let Some(o) = SOCKETS.with_borrow_mut(|s| s.remove(&self.id)) {
                o.ws.set_onmessage(None);
                o.ws.set_onclose(None);
                if let Some(w) = web_sys::window() {
                    w.clear_interval_with_handle(o.beat);
                }
                let _ = o.ws.close();
            }
        }
    }

    /// A line of the server's (`server/protocol.js`).
    fn read(line: &str) -> Option<Event> {
        let (kind, rest) = line.split_once('\t').unwrap_or((line, ""));
        let seat = || rest.parse().ok();
        match kind {
            "code" => Some(Event::Code(rest.to_owned())),
            "seat" => Some(Event::Seat(rest.to_owned())),
            "peer" => seat().map(Event::Peer),
            "gone" => seat().map(Event::Gone),
            "start" => Some(Event::Start),
            "away" => seat().map(Event::Away),
            "back" => {
                let (p, n) = rest.split_once('\t')?;
                Some(Event::Back(p.parse().ok()?, n.parse().ok()?))
            }
            "left" => seat().map(Event::Left),
            "k" => seat().map(Event::Alive),
            "s" => Some(Event::Here),
            "closed" => Some(Event::Closed(rest.to_owned())),
            _ => None,
        }
    }

    fn connect(id: u32, path: &str) -> Result<(), JsValue> {
        let window = web_sys::window().ok_or(JsValue::NULL)?;
        // http becomes ws, https wss.
        let origin = window.location().origin()?.replacen("http", "ws", 1);
        let ws = WebSocket::new(&format!("{origin}/api/{path}"))?;
        ws.set_binary_type(BinaryType::Arraybuffer);
        let inbox = Rc::new(RefCell::new(VecDeque::new()));
        let to = inbox.clone();
        let message = Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
            let event = match e.data().dyn_into::<js_sys::ArrayBuffer>() {
                Ok(b) => {
                    let b = js_sys::Uint8Array::new(&b).to_vec();
                    b.split_first().map(|(&from, b)| Event::Bytes(from, b.to_vec()))
                }
                Err(text) => text.as_string().and_then(|t| read(&t)),
            };
            to.borrow_mut().extend(event);
        });
        let to = inbox.clone();
        let close = Closure::<dyn FnMut(CloseEvent)>::new(move |e: CloseEvent| {
            // The server's own closes: `end` in `server/index.js`, and a message too long.
            let event = match e.code() {
                4000 | 1009 => Event::Closed(e.reason()),
                _ => Event::Lost,
            };
            to.borrow_mut().push_back(event);
        });
        ws.set_onmessage(Some(message.as_ref().unchecked_ref()));
        ws.set_onclose(Some(close.as_ref().unchecked_ref()));
        let out = ws.clone();
        let beat = Closure::<dyn FnMut()>::new(move || {
            if out.ready_state() == WebSocket::OPEN {
                let _ = out.send_with_str("k");
                let _ = out.send_with_str("s");
            }
        });
        let handle =
            window.set_interval_with_callback_and_timeout_and_arguments_0(beat.as_ref().unchecked_ref(), ALIVE_MS)?;
        SOCKETS.with_borrow_mut(|s| {
            s.insert(id, Open { ws, inbox, beat: handle, _message: message, _close: close, _beat: beat });
        });
        Ok(())
    }

    /// Asks the server which games are open.
    pub struct Games;

    impl Games {
        /// Asks; the answer comes with a later `poll`.
        pub fn ask(&mut self) {
            if ask().is_err() {
                LIST.set(Some(Err("the server can't be reached".into())));
            }
        }

        pub fn poll(&mut self) -> Option<Result<Vec<Listed>, String>> {
            let answer = LIST.take()?;
            Some(answer.map(|text| text.lines().filter_map(Listed::read).collect()))
        }
    }

    fn ask() -> Result<(), JsValue> {
        let request = XmlHttpRequest::new()?;
        request.open_with_async("GET", "/api/games", true)?;
        let r = request.clone();
        // Fires once, for an answer and a failure alike, and frees itself.
        let done = Closure::once_into_js(move || {
            let answer = match (r.status(), r.response_text()) {
                (Ok(200), Ok(Some(text))) => Ok(text),
                _ => Err("the server can't be reached".to_owned()),
            };
            LIST.set(Some(answer));
        });
        request.set_onloadend(Some(done.unchecked_ref()));
        request.send()
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::{Event, Listed};
    use std::collections::{BTreeMap, VecDeque};
    use std::sync::{Arc, Mutex, MutexGuard};
    use std::time::{Duration, Instant};

    /// Nothing here breaks without a word.
    pub const ECHOES: bool = false;

    /// The rooms of this process, by code.
    static ROOMS: Mutex<BTreeMap<String, Shared>> = Mutex::new(BTreeMap::new());

    type Shared = Arc<Mutex<Room>>;

    fn rooms() -> MutexGuard<'static, BTreeMap<String, Shared>> {
        ROOMS.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// One connection's end of the room.
    #[derive(Default)]
    struct End {
        /// What waits for it, each from its instant on.
        inbox: VecDeque<(Instant, Event)>,
        seat: u8,
        /// Closed, by either side or by the network.
        shut: bool,
    }

    #[derive(Default)]
    struct Room {
        /// Every connection there ever was.
        ends: Vec<End>,
        /// In a match: its players, and who of them left.
        players: Vec<u8>,
        left: Vec<u8>,
        /// Those who only watch.
        beaten: Vec<u8>,
        started: bool,
        epoch: u32,
        game: Option<Listed>,
        /// How long a message takes, and up to how much longer.
        delay: (Duration, Duration),
        rng: u64,
    }

    impl Room {
        fn put(&mut self, end: usize, e: Event) {
            for shift in [13i32, -7, 17] {
                self.rng ^= if shift > 0 { self.rng << shift } else { self.rng >> -shift };
            }
            let extra = self.delay.1.mul_f64((self.rng % 1000) as f64 / 1000.0);
            let at = Instant::now() + self.delay.0 + extra;
            // Never before the ones ahead of it.
            let inbox = &mut self.ends[end].inbox;
            let at = inbox.back().map_or(at, |b| at.max(b.0));
            inbox.push_back((at, e));
        }

        /// The connection in a seat.
        fn at(&self, seat: u8) -> Option<usize> {
            self.ends.iter().position(|e| !e.shut && e.seat == seat)
        }

        fn tell(&mut self, seat: u8, e: Event) {
            if let Some(end) = self.at(seat) {
                self.put(end, e);
            }
        }

        fn tell_others(&mut self, seat: u8, e: Event) {
            for other in (0..8).filter(|&s| s != seat) {
                self.tell(other, e.clone());
            }
        }

        fn sit(&mut self, seat: u8) -> usize {
            self.ends.push(End { seat, ..End::default() });
            self.ends.len() - 1
        }

        fn taken(&self) -> u8 {
            self.ends.iter().filter(|e| !e.shut).count() as u8
        }

        /// The server closes a connection.
        fn close(&mut self, end: usize, why: &str) {
            self.put(end, Event::Closed(why.into()));
            self.ends[end].shut = true;
        }

        /// A connection is gone; whether the room is closed with it.
        fn lose(&mut self, end: usize) -> bool {
            if std::mem::replace(&mut self.ends[end].shut, true) {
                return false;
            }
            let seat = self.ends[end].seat;
            if self.started && self.beaten.contains(&seat) {
                self.left.push(seat);
                self.tell_others(seat, Event::Left(seat));
            } else if self.started {
                self.tell_others(seat, Event::Away(seat));
            } else if seat > 0 {
                self.tell(0, Event::Gone(seat));
            } else {
                for other in (1..8).filter_map(|s| self.at(s)).collect::<Vec<_>>() {
                    self.close(other, "the host left");
                }
                return true;
            }
            false
        }
    }

    pub struct Socket {
        code: String,
        /// Its place in `Room::ends`.
        end: usize,
        room: Option<Shared>,
        /// What it says instead of anything from a room.
        last: Option<Event>,
    }

    impl Socket {
        pub fn host() -> Socket {
            static NEXT: Mutex<u32> = Mutex::new(0);
            let mut n = NEXT.lock().unwrap();
            *n += 1;
            let code = format!("T{n:04}");
            let mut room = Room { rng: *n as u64, ..Room::default() };
            let end = room.sit(0);
            room.put(end, Event::Seat(format!("{code}/{end}")));
            room.put(end, Event::Code(code.clone()));
            let room = Arc::new(Mutex::new(room));
            rooms().insert(code.clone(), room.clone());
            Socket { code, end, room: Some(room), last: None }
        }

        pub fn join(code: &str) -> Socket {
            let Some(room) = rooms().get(code).cloned() else { return Socket::refused(code, "no such game") };
            let mut r = room.lock().unwrap();
            if r.started || r.taken() >= r.game.as_ref().map_or(8, |g| g.total) {
                return Socket::refused(code, "that game is full");
            }
            let seat = (1..8).find(|&s| r.at(s).is_none()).expect("fewer than eight");
            let end = r.sit(seat);
            r.put(end, Event::Seat(format!("{code}/{end}")));
            r.put(end, Event::Peer(0));
            r.tell(0, Event::Peer(seat));
            drop(r);
            Socket { code: code.into(), end, room: Some(room), last: None }
        }

        fn refused(code: &str, why: &str) -> Socket {
            Socket { code: code.into(), end: 0, room: None, last: Some(Event::Closed(why.into())) }
        }

        /// Back to the seat of a running match (`Event::Seat`): the code and its first connection.
        pub fn rejoin(token: &str) -> Socket {
            let over = |code: &str| Socket::refused(code, "that match is over");
            let (code, first) = token.split_once('/').unwrap_or((token, ""));
            let room = rooms().get(code).cloned();
            let (Some(room), Ok(first)) = (room, first.parse::<usize>()) else { return over(code) };
            let mut r = room.lock().unwrap();
            let seat = r.ends[first].seat;
            if !r.started || r.left.contains(&seat) {
                return over(code);
            }
            if let Some(old) = r.at(seat) {
                r.close(old, "you came back to this match in another window");
            }
            let end = r.sit(seat);
            let others: Vec<u8> = r.players.iter().copied().filter(|&p| p != seat).collect();
            for &p in others.iter().filter(|p| !r.left.contains(p)).collect::<Vec<_>>() {
                if r.at(p).is_some() {
                    r.epoch += 1;
                    let n = r.epoch;
                    r.put(end, Event::Back(p, n));
                    r.tell(p, Event::Back(seat, n));
                } else {
                    r.put(end, Event::Away(p));
                }
            }
            for p in r.left.clone() {
                r.put(end, Event::Left(p));
            }
            drop(r);
            Socket { code: code.into(), end, room: Some(room), last: None }
        }

        /// Breaks this connection, as a network going away does.
        #[cfg(test)]
        pub fn cut(&mut self) {
            if let Some(room) = self.room.take() {
                room.lock().unwrap().lose(self.end);
                self.last = Some(Event::Lost);
            }
        }

        /// Connected to nothing.
        pub fn closed() -> Socket {
            Socket { code: String::new(), end: 0, room: None, last: None }
        }

        /// Makes every message of this room take `one_way`, and up to `jitter` more.
        #[cfg(test)]
        pub fn slow(code: &str, one_way: Duration, jitter: Duration) {
            rooms()[code].lock().unwrap().delay = (one_way, jitter);
        }

        pub fn poll(&mut self) -> Option<Event> {
            if let Some(last) = self.last.take() {
                return Some(last);
            }
            let mut r = self.room.as_ref()?.lock().unwrap();
            let inbox = &mut r.ends[self.end].inbox;
            let due = inbox.front().is_some_and(|(at, _)| *at <= Instant::now());
            due.then(|| inbox.pop_front().unwrap().1)
        }

        pub fn text(&self, line: &str) {
            let Some(room) = &self.room else { return };
            let mut r = room.lock().unwrap();
            if r.ends[self.end].shut {
                return;
            }
            let seat = r.ends[self.end].seat;
            match line.split('\t').collect::<Vec<_>>().as_slice() {
                ["game", name, map, waves, total, build] => {
                    r.game = Listed::read(&[self.code.as_str(), name, map, waves, "0", total, build].join("\t"));
                }
                ["started", players] => {
                    let pairs = players.split(',').filter_map(|p| p.split_once(':'));
                    let pairs: Vec<(u8, u8)> = pairs.map(|(s, p)| (s.parse().unwrap(), p.parse().unwrap())).collect();
                    for end in r.ends.iter_mut() {
                        match pairs.iter().find(|p| p.0 == end.seat).filter(|_| !end.shut) {
                            Some(p) => end.seat = p.1,
                            None => (end.seat, end.shut) = (99, true),
                        }
                    }
                    r.players = pairs.iter().map(|p| p.1).collect();
                    r.started = true;
                    r.tell_others(99, Event::Start);
                    // Gone in the last moment.
                    let gone: Vec<u8> = r.players.iter().copied().filter(|&p| r.at(p).is_none()).collect();
                    for p in gone {
                        r.left.push(p);
                        r.tell_others(p, Event::Left(p));
                    }
                }
                ["leave"] if r.started => {
                    r.ends[self.end].shut = true;
                    r.left.push(seat);
                    r.tell_others(seat, Event::Left(seat));
                }
                ["beaten"] => r.beaten.push(seat),
                ["kick", who] => {
                    if let Some(end) = who.parse().ok().and_then(|who| r.at(who)) {
                        r.close(end, "the host closed your seat");
                        let who = r.ends[end].seat;
                        r.tell(0, Event::Gone(who));
                    }
                }
                _ => {}
            }
        }

        /// `to`: the seats it is for, a bit each.
        pub fn bytes(&self, to: u8, b: &[u8]) {
            let Some(room) = &self.room else { return };
            let mut r = room.lock().unwrap();
            if r.ends[self.end].shut {
                return;
            }
            let from = r.ends[self.end].seat;
            for seat in (0..8).filter(|&s| to & (1 << s) != 0 && s != from) {
                r.tell(seat, Event::Bytes(from, b.to_vec()));
            }
        }
    }

    impl Drop for Socket {
        fn drop(&mut self) {
            let Some(room) = &self.room else { return };
            if room.lock().unwrap().lose(self.end) {
                rooms().remove(&self.code);
            }
        }
    }

    pub struct Games;

    impl Games {
        pub fn ask(&mut self) {}

        pub fn poll(&mut self) -> Option<Result<Vec<Listed>, String>> {
            let open = |r: &Shared| {
                let r = r.lock().unwrap();
                r.game.clone().filter(|_| !r.started).map(|g| Listed { taken: r.taken(), ..g })
            };
            Some(Ok(rooms().values().filter_map(open).collect()))
        }
    }
}
