//! The connection two players' games talk over: a room on the multiplayer server
//! (`server/index.js`), which gives the host a code, lets one other player in by it and passes
//! their messages on. In a browser a WebSocket, whose events land in an inbox the frame loop
//! empties. Natively, for tests and headless renders only, the same room inside this process,
//! with the delays of a long link on request.

/// What a room said since the last look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The host's room is open: its code.
    Code(String),
    /// The other player came.
    Peer,
    /// The other player left; a host's room stays open for the next one.
    Gone,
    /// The other player's page is still there, whatever its game does (a tab in the background
    /// draws no frames).
    #[cfg_attr(not(target_arch = "wasm32"), expect(dead_code))]
    Alive,
    /// A message from the other player's game.
    Bytes(Vec<u8>),
    /// The connection is over, and why. Nothing follows.
    Closed(String),
}

pub use imp::{Games, Socket};

/// An open game, as the server lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub code: String,
    pub name: String,
    pub map: String,
    pub coop: bool,
    /// Its other seat is free.
    pub open: bool,
    pub build: String,
}

impl Listed {
    /// A line of the server's list (`writeGames` in `server/protocol.js`).
    pub fn read(line: &str) -> Option<Listed> {
        let f: Vec<&str> = line.split('\t').collect();
        let &[code, name, map, coop, open, build] = f.as_slice() else { return None };
        Some(Listed {
            code: code.into(),
            name: name.into(),
            map: map.into(),
            coop: coop == "1",
            open: open == "1",
            build: build.into(),
        })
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

        pub fn bytes(&self, b: &[u8]) {
            SOCKETS.with_borrow(|s| s.get(&self.id).map(|o| o.ws.send_with_u8_array(b).is_ok()));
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
                Ok(b) => Some(Event::Bytes(js_sys::Uint8Array::new(&b).to_vec())),
                Err(text) => match text.as_string().as_deref().map(|t| t.split_once('\t').unwrap_or((t, ""))) {
                    Some(("code", code)) => Some(Event::Code(code.to_owned())),
                    Some(("peer", _)) => Some(Event::Peer),
                    Some(("gone", _)) => Some(Event::Gone),
                    Some(("k", _)) => Some(Event::Alive),
                    Some(("closed", why)) => Some(Event::Closed(why.to_owned())),
                    _ => None,
                },
            };
            to.borrow_mut().extend(event);
        });
        let to = inbox.clone();
        let close = Closure::<dyn FnMut(CloseEvent)>::new(move |e: CloseEvent| {
            let why = if e.reason().is_empty() { "the connection to the server was lost".into() } else { e.reason() };
            to.borrow_mut().push_back(Event::Closed(why));
        });
        ws.set_onmessage(Some(message.as_ref().unchecked_ref()));
        ws.set_onclose(Some(close.as_ref().unchecked_ref()));
        let out = ws.clone();
        let beat = Closure::<dyn FnMut()>::new(move || {
            if out.ready_state() == WebSocket::OPEN {
                let _ = out.send_with_str("k");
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

    /// The rooms of this process, by code.
    static ROOMS: Mutex<BTreeMap<String, Shared>> = Mutex::new(BTreeMap::new());

    type Shared = Arc<Mutex<Room>>;

    fn rooms() -> MutexGuard<'static, BTreeMap<String, Shared>> {
        ROOMS.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[derive(Default)]
    struct Room {
        /// What waits for the host and the guest, each from its instant on.
        inbox: [VecDeque<(Instant, Event)>; 2],
        guest: bool,
        started: bool,
        game: Option<Listed>,
        /// How long a message takes, and up to how much longer.
        delay: (Duration, Duration),
        rng: u64,
    }

    impl Room {
        fn put(&mut self, to: usize, e: Event) {
            for shift in [13i32, -7, 17] {
                self.rng ^= if shift > 0 { self.rng << shift } else { self.rng >> -shift };
            }
            let extra = self.delay.1.mul_f64((self.rng % 1000) as f64 / 1000.0);
            let at = Instant::now() + self.delay.0 + extra;
            // Never before the ones ahead of it.
            let at = self.inbox[to].back().map_or(at, |b| at.max(b.0));
            self.inbox[to].push_back((at, e));
        }
    }

    pub struct Socket {
        code: String,
        /// 0 the host, 1 the guest.
        me: usize,
        room: Option<Shared>,
        refused: Option<String>,
    }

    impl Socket {
        pub fn host() -> Socket {
            static NEXT: Mutex<u32> = Mutex::new(0);
            let mut n = NEXT.lock().unwrap();
            *n += 1;
            let code = format!("T{n:04}");
            let room = Arc::new(Mutex::new(Room { rng: *n as u64, ..Room::default() }));
            room.lock().unwrap().put(0, Event::Code(code.clone()));
            rooms().insert(code.clone(), room.clone());
            Socket { code, me: 0, room: Some(room), refused: None }
        }

        pub fn join(code: &str) -> Socket {
            let refused = |why: &str| Socket { code: code.into(), me: 1, room: None, refused: Some(why.into()) };
            let Some(room) = rooms().get(code).cloned() else { return refused("no such game") };
            let mut r = room.lock().unwrap();
            if r.guest || r.started {
                return refused("that game is full");
            }
            r.guest = true;
            r.inbox[1].clear();
            r.put(0, Event::Peer);
            r.put(1, Event::Peer);
            drop(r);
            Socket { code: code.into(), me: 1, room: Some(room), refused: None }
        }

        /// Connected to nothing.
        pub fn closed() -> Socket {
            Socket { code: String::new(), me: 0, room: None, refused: None }
        }

        /// Makes every message of this room take `one_way`, and up to `jitter` more.
        #[cfg(test)]
        pub fn slow(code: &str, one_way: Duration, jitter: Duration) {
            rooms()[code].lock().unwrap().delay = (one_way, jitter);
        }

        pub fn poll(&mut self) -> Option<Event> {
            if let Some(why) = self.refused.take() {
                return Some(Event::Closed(why));
            }
            let mut r = self.room.as_ref()?.lock().unwrap();
            let due = r.inbox[self.me].front().is_some_and(|(at, _)| *at <= Instant::now());
            due.then(|| r.inbox[self.me].pop_front().unwrap().1)
        }

        pub fn text(&self, line: &str) {
            let Some(room) = &self.room else { return };
            let mut r = room.lock().unwrap();
            match line.split('\t').collect::<Vec<_>>().as_slice() {
                ["game", name, map, coop, build] => {
                    r.game = Listed::read(&[self.code.as_str(), name, map, coop, "1", build].join("\t"));
                }
                ["started"] => r.started = true,
                ["kick"] if r.guest => {
                    r.guest = false;
                    r.put(1, Event::Closed("the host closed your seat".into()));
                    r.put(0, Event::Gone);
                }
                _ => {}
            }
        }

        pub fn bytes(&self, b: &[u8]) {
            if let Some(room) = &self.room {
                room.lock().unwrap().put(1 - self.me, Event::Bytes(b.to_vec()));
            }
        }
    }

    impl Drop for Socket {
        fn drop(&mut self) {
            let Some(room) = &self.room else { return };
            if self.me == 0 {
                rooms().remove(&self.code);
                room.lock().unwrap().put(1, Event::Closed("the host left".into()));
            } else {
                let mut r = room.lock().unwrap();
                if std::mem::take(&mut r.guest) {
                    r.put(0, Event::Gone);
                }
            }
        }
    }

    pub struct Games;

    impl Games {
        pub fn ask(&mut self) {}

        pub fn poll(&mut self) -> Option<Result<Vec<Listed>, String>> {
            let open = |r: &Shared| {
                let r = r.lock().unwrap();
                r.game.clone().filter(|_| !r.started).map(|g| Listed { open: !r.guest, ..g })
            };
            Some(Ok(rooms().values().filter_map(open).collect()))
        }
    }
}
