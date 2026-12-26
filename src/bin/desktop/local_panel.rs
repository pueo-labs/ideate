//! Everything that waits for a model. One worker does one job at a time, so the graphics card
//! is never asked for two things at once.
use super::*;
use ideate::{
    connect::{self, Link, PICKS, Trouble},
    local::{self, Refinement},
    pantry::{self, Pantry},
    studio,
};
use serde_json::{Value, json};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, Sender, TryRecvError},
};
use std::time::{Duration, Instant};

/// With this much graphics memory the writers and the artist fit side by side.
const ROOMY: u32 = 30;
/// Loading a model takes longer than drawing, so pictures are made a few at a time.
const EASEL: usize = 8;
const ENOUGH_BARE: usize = 3;
/// Give up on working ahead after this many failures in a row.
const PATIENCE: u32 = 4;
/// How long to leave a busy computer alone before looking again.
const LOOK_AGAIN: Duration = Duration::from_secs(60);
/// Marks out of 40 before an idea is written up without anybody asking for it.
const DECENT: u64 = 26;
const GOOD: u64 = 28;

/// What there is on this computer besides the text model.
#[derive(Clone, Copy, Default)]
pub(super) struct Surroundings {
    memory: Option<u32>,
    artist: bool,
}
fn look_around(port: u16) -> Surroundings {
    Surroundings {
        memory: connect::memory(),
        artist: studio::installed() || local::draws(port),
    }
}

#[derive(Clone)]
enum Order {
    /// The card on screen.
    Card(Box<Card>),
    /// Picked by hand from the raw ones. Nobody is watching it.
    Wanted(Box<Card>),
    /// The next one nobody has seen, found by looking ahead in the deck.
    Ahead(Box<Session>, Box<Filter>, BTreeSet<String>),
    Own(String, Box<Filter>, Option<std::sync::Arc<[u8]>>),
    Say(Box<Card>, String),
    Instead(Box<Card>, usize),
    Remix(Box<Card>, bool),
}
impl Order {
    /// Somebody is waiting for this one.
    fn waited_for(&self) -> bool {
        !matches!(self, Self::Ahead(..) | Self::Wanted(_))
    }
}

enum Reply {
    Connected(Result<Link, Trouble>, Surroundings),
    Models(Vec<String>),
    Written(Order, Option<Box<Card>>, Result<String, String>),
    Drawn(Result<(), String>),
}
enum News {
    Stage(&'static str),
    Found(&'static str, Value),
    Dealt(Box<Card>),
    Hung(String),
}

/// What the workshop has so far.
#[derive(Default)]
pub(super) struct Table {
    pub card: Option<Card>,
    pub asked: String,
    pub stage: &'static str,
    pub study: Value,
    pub pitches: Value,
    /// Follow this writer through reseating, only for the current workshop.
    pub pinned: Option<String>,
    pub verdict: Value,
    /// Who is at it, as the workshop writes it down.
    pub team: Value,
    drawing: bool,
}
impl Table {
    pub fn title(&self) -> String {
        if self.drawing {
            return "At the easel".into();
        }
        if !self.asked.is_empty() {
            return "Your idea".into();
        }
        self.card
            .as_ref()
            .map_or_else(String::new, |c| c.title.clone())
    }
    /// The pitch that won, once somebody has decided.
    pub fn winner(&self) -> Option<usize> {
        self.verdict["pick"]
            .as_u64()
            .map(|n| n.saturating_sub(1) as usize)
    }
}

struct Fetch {
    lines: Receiver<String>,
    done: Receiver<Result<(), String>>,
    stop: Arc<AtomicBool>,
    line: String,
    artist: bool,
}

pub(super) struct Panel {
    /// The person asked for AI. It stays set while a connection is being repaired.
    pub(super) wanted: bool,
    /// Keep making ideas while nobody needs anything.
    pub(super) ahead: bool,
    pub(super) art: bool,
    pub(super) writer: String,
    /// Who pitches the next idea.
    pub(super) team: Vec<ideate::team::Character>,
    pub(super) table: Option<Table>,
    pub(super) pantry: Option<Pantry>,
    /// Somebody's own ideas that just got finished, to be opened.
    pub(super) finished: VecDeque<Card>,
    /// What went wrong with one card, for as long as it is on screen.
    pub(super) failure: Option<(String, String)>,
    connector: fn(&str, bool) -> Result<Link, Trouble>,
    look: fn(u16) -> Surroundings,
    around: Surroundings,
    trouble: Option<Trouble>,
    /// When to look again whether the computer is still busy.
    again: Option<Instant>,
    looked: Option<Instant>,
    /// Somebody asked to start while it was still looking.
    hurry: bool,
    /// A dropped connection gets one more try before anyone hears about it.
    retried: bool,
    automatic: bool,
    copied: bool,
    orders: VecDeque<Order>,
    failed: BTreeSet<String>,
    /// What this person liked and passed on, for the writers.
    taste: String,
    /// Likes that did not survive a second look.
    pub(super) faded: BTreeSet<String>,
    /// What somebody says they are into. Empty means a bit of everything.
    pub(super) likes: String,
    misses: u32,
    dry: Option<Filter>,
    port: u16,
    image_port: u16,
    read_docs: bool,
    pub(super) model: String,
    /// The language finished ideas are written in.
    pub(super) locale: String,
    /// Typing a language that is not in the list.
    other_language: bool,
    models: Vec<String>,
    status: String,
    art_trouble: String,
    pending: Option<Receiver<Reply>>,
    news: Option<Receiver<News>>,
    current: Option<Order>,
    stop: Arc<AtomicBool>,
    fetch: Option<Fetch>,
    /// Another model was picked. It may be on another server or not loaded yet.
    swap: bool,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            wanted: false,
            ahead: true,
            art: true,
            writer: String::new(),
            team: ideate::team::originals().to_vec(),
            table: None,
            pantry: None,
            finished: VecDeque::new(),
            failure: None,
            connector: connect::connect,
            look: look_around,
            around: Surroundings::default(),
            trouble: None,
            again: None,
            looked: None,
            hurry: false,
            retried: false,
            automatic: false,
            copied: false,
            orders: VecDeque::new(),
            failed: BTreeSet::new(),
            taste: String::new(),
            faded: BTreeSet::new(),
            likes: String::new(),
            misses: 0,
            dry: None,
            port: local::text_port(),
            image_port: studio::USUAL_PORT,
            read_docs: false,
            model: String::new(),
            locale: "en".into(),
            other_language: false,
            models: vec![],
            status: String::new(),
            art_trouble: String::new(),
            pending: None,
            news: None,
            current: None,
            stop: Arc::default(),
            fetch: None,
            swap: false,
        }
    }
}

impl Panel {
    pub(super) fn set_directory(&mut self, directory: Option<PathBuf>) {
        self.pantry = directory.as_deref().map(Pantry::open);
    }
    pub(super) fn on(&self) -> bool {
        self.automatic
    }
    pub(super) fn agent_server(&self) -> Option<(&str, u16)> {
        if !self.on() {
            return None;
        }
        Some((self.model.strip_prefix("llamacpp:")?, self.port))
    }
    #[cfg(test)]
    pub(super) fn simulate_workshop(&mut self, pitches: Value) -> impl Clone + use<> {
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.table = Some(Table {
            stage: "Scoring the pitches without names",
            team: ideate::team::minutes(ideate::team::originals()),
            pitches,
            ..Default::default()
        });
        tx
    }

    pub(super) fn working(&self) -> bool {
        self.pending.is_some()
    }
    pub(super) fn connecting(&self) -> bool {
        self.wanted && !self.automatic && self.pending.is_some() && !self.waits()
    }
    /// The computer is busy with something else.
    pub(super) fn waits(&self) -> bool {
        self.trouble == Some(Trouble::Busy)
    }
    /// Is there something the person has to do first?
    pub(super) fn stuck(&self) -> bool {
        self.trouble.is_some() && !self.waits()
    }
    pub(super) fn status(&self) -> &str {
        &self.status
    }
    /// Is the workshop busy with this card, and at what?
    pub(super) fn stage(&self, id: &str) -> Option<&'static str> {
        let table = self.table.as_ref().filter(|t| !t.drawing)?;
        (self.working() && table.card.as_ref().is_some_and(|c| c.id == id)).then_some(table.stage)
    }
    pub(super) fn drawing(&self) -> bool {
        self.working() && self.table.as_ref().is_some_and(|t| t.drawing)
    }
    /// Will this card get a picture without anybody asking?
    pub(super) fn expects_art(&self, card: &Card) -> bool {
        self.draws_card(card) && self.pantry.as_ref().is_some_and(|p| !p.drawn(&card.id))
    }
    fn draws_card(&self, card: &Card) -> bool {
        self.can_draw()
            || (card.kind == "service" && self.automatic && self.art && self.art_trouble.is_empty())
    }
    pub(super) fn label(&self) -> &'static str {
        if self.connecting() {
            "AI connecting..."
        } else if self.automatic && self.working() {
            "AI on · working"
        } else if self.automatic {
            "AI on"
        } else if self.fetch.is_some() {
            "AI downloading"
        } else if self.waits() {
            "AI waiting"
        } else {
            "AI off"
        }
    }

    fn start(&mut self, ctx: &egui::Context, job: impl FnOnce() -> Reply + Send + 'static) {
        if self.pending.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        match std::thread::Builder::new()
            .name("ideate-local".into())
            .spawn(move || {
                let _ = tx.send(job());
                ctx.request_repaint();
            }) {
            Ok(_) => self.pending = Some(rx),
            Err(error) => {
                self.turn_off();
                self.status = error.to_string();
            }
        }
    }
    /// Find a server, start one if it is only installed, pick a model and get to work.
    pub(super) fn connect(&mut self, ctx: &egui::Context) {
        if self.waits() && self.pending.is_some() {
            // It is just looking whether there is room, which takes a moment.
            self.hurry = true;
            return;
        }
        self.trouble = None;
        self.join(ctx, true);
    }
    /// The same without anybody asking, so it waits while the computer is busy.
    pub(super) fn begin(&mut self, ctx: &egui::Context) {
        self.join(ctx, false);
    }
    fn join(&mut self, ctx: &egui::Context, asked: bool) {
        self.wanted = true;
        self.again = None;
        self.misses = 0;
        self.failed.clear();
        self.status = if self.waits() {
            String::new()
        } else {
            "Finding and loading a local model...".into()
        };
        let (connector, look) = (self.connector, self.look);
        let (model, port) = (self.model.trim().to_owned(), self.image_port);
        self.start(ctx, move || {
            let link = connector(&model, asked);
            Reply::Connected(link, look(port))
        });
    }
    fn turn_off(&mut self) {
        self.automatic = false;
        self.orders.clear();
        self.stop.store(true, Ordering::Relaxed);
    }
    /// The switch. Nothing keeps running once somebody says stop.
    fn switch_off(&mut self) {
        self.wanted = false;
        (self.trouble, self.again) = (None, None);
        self.turn_off();
        self.rest();
        self.status.clear();
        std::thread::spawn(|| {
            studio::stop();
            connect::stop();
        });
    }
    /// See whether an agent left something on the shelf.
    pub(super) fn look_in(&mut self) {
        let fresh = |at: Instant| at.elapsed() < Duration::from_secs(3);
        if self.looked.is_some_and(fresh) {
            return;
        }
        self.looked = Some(Instant::now());
        if let Some(pantry) = &mut self.pantry {
            pantry.look();
        }
    }
    /// Hand the graphics card back without making the window wait for it.
    fn rest(&self) {
        let (model, port) = (self.model.clone(), self.port);
        if !model.is_empty() {
            std::thread::spawn(move || local::rest(&model, port));
        }
    }
    pub(super) fn pause(&mut self) {
        self.ahead = !self.ahead;
        self.misses = 0;
        if !self.ahead && self.current.as_ref().is_some_and(|o| !o.waited_for()) {
            self.stop.store(true, Ordering::Relaxed);
            self.rest();
        }
    }

    fn fetch(
        &mut self,
        ctx: &egui::Context,
        artist: bool,
        job: impl FnOnce(&dyn Fn(String), &AtomicBool) -> Result<(), String> + Send + 'static,
    ) {
        if self.fetch.is_some() {
            return;
        }
        let ((tell, lines), (finish, done)) = (mpsc::channel(), mpsc::channel());
        let stop = Arc::new(AtomicBool::new(false));
        let (flag, wake) = (stop.clone(), ctx.clone());
        std::thread::spawn(move || {
            let result = job(
                &|line| {
                    let _ = tell.send(line);
                    wake.request_repaint();
                },
                &flag,
            );
            let _ = finish.send(result);
            wake.request_repaint();
        });
        self.fetch = Some(Fetch {
            lines,
            done,
            stop,
            line: "Downloading · Getting ready".into(),
            artist,
        });
    }
    fn fetch_model(&mut self, ctx: &egui::Context, port: u16, model: &'static str) {
        self.wanted = true;
        self.model = model.into();
        self.fetch(ctx, false, move |tell, _| {
            connect::download(connect::downloader(port)?, model, tell)
        });
    }
    fn poll_fetch(&mut self, ctx: &egui::Context) {
        let Some(fetch) = &mut self.fetch else { return };
        if let Some(line) = fetch.lines.try_iter().last() {
            fetch.line = line;
        }
        let result = match fetch.done.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Disconnected) => Err("The download stopped".into()),
            Err(TryRecvError::Empty) => return,
        };
        let artist = fetch.artist;
        self.fetch = None;
        match (artist, result) {
            (true, Ok(())) => {
                self.around.artist = true;
                self.art = true;
                self.art_trouble.clear();
            }
            (true, Err(error)) => self.art_trouble = error,
            (false, Ok(())) if self.wanted => self.connect(ctx),
            (false, Ok(())) => {}
            (false, Err(error)) => self.status = error,
        }
    }

    pub(super) fn poll(&mut self, ctx: &egui::Context) {
        self.poll_fetch(ctx);
        while let Some(Ok(item)) = self.news.as_ref().map(Receiver::try_recv) {
            let table = self.table.get_or_insert_default();
            match item {
                News::Stage(stage) => table.stage = stage,
                News::Found("brief", Value::String(text)) => table.asked = text,
                News::Found("study", value) => table.study = value,
                News::Found("team", value) => {
                    if table.team != value {
                        // The full cast has narrowed to finalists. Their pitches follow separately.
                        table.pitches = Value::Null;
                    }
                    table.team = value;
                }
                News::Found("pitches", value) => table.pitches = value,
                News::Found(_, value) => table.verdict = value,
                News::Dealt(card) => table.card = Some(*card),
                News::Hung(id) => {
                    if let Some(pantry) = &mut self.pantry {
                        pantry.hung(&id);
                    }
                }
            }
        }
        if let Some(when) = self.again.filter(|_| self.pending.is_none() && self.wanted) {
            if Instant::now() >= when {
                self.begin(ctx);
            } else {
                ctx.request_repaint_after(when - Instant::now());
            }
        }
        let Some(rx) = &self.pending else { return };
        let reply = match rx.try_recv() {
            Ok(reply) => reply,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(250));
                return;
            }
            Err(TryRecvError::Disconnected) => {
                self.turn_off();
                self.status = "AI turned off. The local worker stopped.".into();
                self.done();
                return;
            }
        };
        self.done();
        match reply {
            Reply::Models(models) => {
                self.status = if models.is_empty() {
                    "No local models found. Check the port.".into()
                } else {
                    format!("{} local models", models.len())
                };
                self.models = models;
            }
            Reply::Connected(Ok(link), around) => {
                self.around = around;
                self.port = link.port;
                self.models = link.models;
                self.model = link.model;
                self.status.clear();
                self.trouble = None;
                self.automatic = self.wanted;
            }
            Reply::Connected(Err(trouble), around) => {
                self.around = around;
                // What somebody typed is worth more than the connection.
                let orders = std::mem::take(&mut self.orders);
                self.turn_off();
                self.orders = orders;
                self.status.clear();
                self.trouble = Some(trouble);
                self.again = self.waits().then(|| Instant::now() + LOOK_AGAIN);
                if std::mem::take(&mut self.hurry) && self.waits() {
                    self.connect(ctx);
                }
            }
            Reply::Drawn(result) => {
                if let Err(error) = result
                    && error != local::STOPPED
                {
                    self.art_trouble = error;
                }
            }
            Reply::Written(order, card, result) => self.written(ctx, order, card, result),
        }
    }
    fn done(&mut self) {
        self.pending = None;
        self.news = None;
        self.table = None;
        self.current = None;
    }
    fn written(
        &mut self,
        ctx: &egui::Context,
        order: Order,
        card: Option<Box<Card>>,
        result: Result<String, String>,
    ) {
        let id = card.as_ref().map_or(String::new(), |c| c.id.clone());
        let saved = result.and_then(|text| {
            let card = card.as_ref().ok_or("The workshop lost the card")?;
            let mut value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            let pantry = self.pantry.as_mut().ok_or("There is no folder for ideas")?;
            let old = pantry.read(&card.id).unwrap_or_default();
            if matches!(order, Order::Remix(..)) {
                if old["notes"]["moment"] == value["notes"]["moment"] || !old["notes"].is_object() {
                    return Err("No new pitch came back. Your original is unchanged.".into());
                }
                let mut previous = old.clone();
                if let Some(obj) = previous.as_object_mut() {
                    obj.remove("before");
                }
                value["before"] = previous;
            }
            pantry.put(card, &value)?;
            // A picture of something the idea no longer is has to go.
            if !old["scene"].is_null() && old["scene"] != value["scene"] {
                pantry.redraw(&card.id);
            }
            Ok(())
        });
        let error = match saved {
            Ok(()) => {
                (self.retried, self.misses) = (false, 0);
                self.failure = None;
                if let (Order::Own(..), Some(card)) = (order, card) {
                    self.finished.push_back(*card);
                }
                return;
            }
            Err(error) if error == local::STOPPED => return,
            Err(error) if error == DRY => {
                if let Order::Ahead(_, filter, _) = order {
                    self.dry = Some(pantry::goal(&filter));
                }
                self.status = error;
                return;
            }
            Err(error) => error,
        };
        // One poor answer is no reason to switch off. A lost server is.
        if error.starts_with("Local adapter") || error.contains("unavailable") {
            if self.retried {
                self.turn_off();
                self.status = format!("AI turned off. {error}");
            } else if self.automatic {
                self.retried = true;
                if order.waited_for() {
                    self.orders.push_front(order);
                }
                self.connect(ctx);
            }
            return;
        }
        // Most ingredients lead nowhere special. That is what the bar is for.
        if error == local::WEAK && !matches!(order, Order::Own(..)) {
            self.failed.insert(id);
            return;
        }
        self.misses += 1;
        if order.waited_for() {
            self.failure = Some((id.clone(), error));
        } else if self.misses >= PATIENCE {
            self.ahead = false;
            self.status = format!("Took a break from working ahead. {error}");
        }
        self.failed.insert(id);
    }

    fn can_draw(&self) -> bool {
        self.automatic && self.art && self.around.artist && self.art_trouble.is_empty()
    }
    /// Work on this one, even if nothing would do so by itself.
    pub(super) fn work_on(&mut self, card: &Card) {
        self.failed.remove(&card.id);
        self.failure = None;
        self.orders.push_back(Order::Card(card.clone().into()));
    }
    pub(super) fn ask(&mut self, idea: &str, filter: Filter, image: Option<std::sync::Arc<[u8]>>) {
        self.orders
            .push_back(Order::Own(idea.trim().into(), filter.into(), image));
    }
    pub(super) fn say(&mut self, card: &Card, message: &str) {
        self.orders
            .push_back(Order::Say(card.clone().into(), message.trim().into()));
    }
    pub(super) fn remix(&mut self, card: &Card, wide: bool) {
        if !self.waits_for(&card.id) {
            self.orders
                .push_back(Order::Remix(card.clone().into(), wide));
        }
    }
    pub(super) fn instead(&mut self, card: &Card, pick: usize) {
        self.orders
            .push_back(Order::Instead(card.clone().into(), pick));
    }
    /// Something somebody asked for that has not started yet.
    pub(super) fn waiting(&self) -> usize {
        self.orders.len()
    }
    pub(super) fn waits_for(&self, id: &str) -> bool {
        self.orders.iter().chain(&self.current).any(
            |o| matches!(o, Order::Card(c) | Order::Say(c, _) | Order::Instead(c, _) | Order::Remix(c,_) if c.id == id),
        )
    }
    /// Undo the last change somebody talked the workshop into.
    pub(super) fn step_back(&mut self, card: &Card) -> Result<(), String> {
        let pantry = self.pantry.as_mut().ok_or("There is no folder for ideas")?;
        let mut saved = pantry
            .read(&card.id)
            .ok_or("There is nothing to go back to")?;
        let before = saved["before"].take();
        if before["parent"].is_string() {
            pantry.put(card, &before)?;
            pantry.redraw(&card.id);
            return Ok(());
        }
        for (key, value) in before.as_object().ok_or("There is nothing to go back to")? {
            saved[key] = value.clone();
        }
        if let Some(chat) = saved["chat"].as_array_mut() {
            chat.push(json!({"you":"Went one step back","undo":true}));
        }
        pantry.put(card, &saved)?;
        pantry.redraw(&card.id);
        Ok(())
    }
    pub(super) fn draw_again(&mut self, id: &str) {
        self.art_trouble.clear();
        if let Some(pantry) = &mut self.pantry {
            pantry.redraw(id);
        }
    }

    /// Decide what to do next. Whoever is waiting goes first, then the card on screen and its
    /// picture, and only then the shelf.
    pub(super) fn advance(
        &mut self,
        ctx: &egui::Context,
        session: &Session,
        filter: &Filter,
        shown: Option<&Card>,
        ahead: bool,
    ) {
        if !self.automatic {
            return;
        }
        if self.swap {
            if self.working() {
                self.stop.store(true, Ordering::Relaxed);
            } else {
                self.swap = false;
                self.connect(ctx);
            }
            return;
        }
        let raw = shown.filter(|c| {
            ahead
                && !self.failed.contains(&c.id)
                && self.pantry.as_ref().is_some_and(|p| !p.has(&c.id))
        });
        if self.working() {
            let busy = |c: &Card| {
                let card = self.table.as_ref().and_then(|t| t.card.as_ref());
                card.is_some_and(|t| t.id == c.id)
            };
            let give_up = match &self.current {
                Some(Order::Ahead(_, old, _)) if pantry::goal(old) != pantry::goal(filter) => true,
                Some(Order::Ahead(..) | Order::Wanted(_)) => {
                    !self.orders.is_empty() || raw.is_some_and(|c| !busy(c))
                }
                // Skipped before it was finished.
                Some(Order::Card(card)) => {
                    !self.orders.is_empty() || shown.is_some_and(|c| c.id != card.id)
                }
                _ => self.drawing() && (!self.orders.is_empty() || raw.is_some()),
            };
            if give_up {
                self.stop.store(true, Ordering::Relaxed);
            }
            return;
        }
        if let Some(order) = self.orders.pop_front() {
            self.learn(session);
            self.write(ctx, order);
        } else if let Some(card) = raw.cloned() {
            self.learn(session);
            self.write(ctx, Order::Card(card.into()));
        } else {
            let Some(pantry) = &self.pantry else { return };
            let bare: Vec<_> = if self.ahead && ahead {
                pantry
                    .bare_for(filter)
                    .filter(|c| self.draws_card(c))
                    .take(EASEL)
                    .cloned()
                    .collect()
            } else {
                Vec::new()
            };
            let shown =
                shown.filter(|c| self.draws_card(c) && pantry.has(&c.id) && !pantry.drawn(&c.id));
            let shown = shown.filter(|c| !self.failed.contains(&c.id)).cloned();
            let more = ahead
                && self.ahead
                && pantry.room_for_more(filter)
                && (pantry.wanted().iter().any(|c| !self.failed.contains(&c.id))
                    || self.dry.as_ref() != Some(&pantry::goal(filter)));
            if shown.is_some() || bare.len() >= ENOUGH_BARE || (!more && !bare.is_empty()) {
                let first = shown.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
                let rest = bare.into_iter().filter(|c| !first.contains(&c.id));
                let cards = shown.iter().cloned().chain(rest).take(EASEL).collect();
                self.paint(ctx, cards);
            } else if more {
                if let Some(card) = pantry
                    .wanted()
                    .iter()
                    .find(|c| !self.failed.contains(&c.id))
                    .cloned()
                {
                    self.learn(session);
                    self.write(ctx, Order::Wanted(card.into()));
                    return;
                }
                let mut taken = pantry.taken();
                taken.extend(self.failed.iter().cloned());
                let order = Order::Ahead(session.clone().into(), filter.clone().into(), taken);
                self.learn(session);
                self.write(ctx, order);
            }
        }
    }
    fn desk(&mut self) -> Sender<News> {
        let (tx, rx) = mpsc::channel();
        self.news = Some(rx);
        self.stop = Arc::default();
        tx
    }
    /// What somebody liked, without what they went off a few days later.
    fn learn(&mut self, session: &Session) {
        let Some(pantry) = &self.pantry else { return };
        self.taste = pantry.taste_excluding(&session.saved, &self.faded);
    }
    fn write(&mut self, ctx: &egui::Context, order: Order) {
        let tx = self.desk();
        let stop = self.stop.clone();
        let mut locale = self.locale.trim().to_owned();
        // Half a tag, because somebody is still typing it.
        if !local::is_language(&locale) {
            locale = "en".into();
        }
        let model = self.model.trim().to_owned();
        let (port, read_docs, writer) = (self.port, self.read_docs, self.writer.clone());
        let team = self.team.clone();
        let saved = match &order {
            Order::Say(card, _) | Order::Instead(card, _) | Order::Remix(card, _) => {
                self.pantry.as_ref().and_then(|p| p.read(&card.id))
            }
            _ => None,
        }
        .unwrap_or_default();
        let previous = if matches!(order, Order::Remix(..)) {
            &Value::Null
        } else {
            &saved["workshop"]
        };
        self.table = Some(Table {
            card: match &order {
                Order::Card(c)
                | Order::Wanted(c)
                | Order::Say(c, _)
                | Order::Instead(c, _)
                | Order::Remix(c, _) => Some((**c).clone()),
                _ => None,
            },
            asked: match &order {
                Order::Own(idea, ..) => idea.clone(),
                Order::Remix(..) => saved["asked"].as_str().unwrap_or_default().into(),
                _ => String::new(),
            },
            stage: "Getting ready",
            study: previous["study"].clone(),
            pitches: previous["pitches"].clone(),
            team: match previous {
                Value::Null => ideate::team::minutes(&self.team),
                before => before["team"].clone(),
            },
            ..Default::default()
        });
        if order.waited_for() {
            self.failure = None;
        }
        self.current = Some(order.clone());
        self.dry = None;
        let (taste, likes) = (self.taste.clone(), self.likes.clone());
        // A bare shelf takes what is decent. A stocked one can hold out for better.
        let bar = match (&order, &self.pantry) {
            (Order::Ahead(_, filter, _), Some(p))
                if p.ready(filter).take(pantry::FIRST_FEW).count() == pantry::FIRST_FEW =>
            {
                GOOD
            }
            _ => DECENT,
        };
        self.start(ctx, move || {
            let watch = |key: &'static str, value: &Value| {
                let _ = tx.send(News::Found(key, value.clone()));
            };
            let stage = |stage: &'static str| {
                let _ = tx.send(News::Stage(stage));
            };
            let with = Refinement {
                read_docs,
                discuss: true,
                writer: &writer,
                team: &team,
                watch: &watch,
                stop: &stop,
                warm: true,
                taste: &taste,
                likes: &likes,
                ..Refinement::new(&model, port, &locale)
            };
            let mut dealt = None;
            let mut deal = |card: Card| {
                let _ = tx.send(News::Dealt(card.clone().into()));
                dealt = Some(Box::new(card.clone()));
                card
            };
            // It may have made room for the artist.
            if let Err(error) = connect::ready(port) {
                return Reply::Written(order, None, Err(error));
            }
            let result = match &order {
                Order::Card(card) | Order::Wanted(card) => {
                    local::refine(&deal((**card).clone()), with, stage)
                }
                Order::Ahead(session, filter, taken) => session
                    .upcoming(filter, |c| c.is_seed() && !taken.contains(&c.id))
                    .ok_or_else(|| DRY.to_owned())
                    .and_then(|card| {
                        local::refine(
                            &deal(card),
                            Refinement {
                                bar,
                                rounds: 0,
                                ..with
                            },
                            stage,
                        )
                    }),
                Order::Own(draft, filter, image) => (|| {
                    let combined;
                    let idea = if let Some(image) = image {
                        stage("Studying your picture");
                        let description = local::describe_image(&model, port, image)?;
                        combined = format!("{draft}\nPicture: {description}");
                        watch("brief", &Value::String(combined.clone()));
                        &combined
                    } else {
                        draft
                    };
                    let with = Refinement {
                        asked: idea,
                        ..with
                    };
                    stage("Listening");
                    local::place(idea, filter, with)
                        .and_then(|card| local::refine(&deal(card), with, stage))
                })(),
                Order::Say(card, message) => {
                    local::talk(&deal((**card).clone()), with, &saved, message, stage)
                }
                Order::Remix(card, wide) => {
                    let card = deal((**card).clone());
                    let with = Refinement {
                        asked: saved["asked"].as_str().unwrap_or_default(),
                        remix: Some((&saved, *wide)),
                        ..with
                    };
                    if saved["notes"].is_object() {
                        local::refine(&card, with, stage)
                    } else {
                        Err("The previous pitch is unavailable.".into())
                    }
                }
                Order::Instead(card, pick) => {
                    local::switch(&deal((**card).clone()), with, &saved, *pick, stage)
                }
            };
            Reply::Written(order, dealt, result)
        });
    }
    fn paint(&mut self, ctx: &egui::Context, cards: Vec<Card>) {
        let tx = self.desk();
        let stop = self.stop.clone();
        let (port, model, text_port) = (self.image_port, self.model.clone(), self.port);
        let roomy = self.around.memory.is_some_and(|m| m >= ROOMY);
        let Some(pantry) = &self.pantry else { return };
        let work: Vec<_> = cards
            .into_iter()
            .filter_map(|card| {
                let mut result = pantry.read(&card.id)?;
                let card = card.built(Some(&result));
                let notes = result["notes"].take();
                let path = pantry.picture(&card.id);
                Some((card, serde_json::from_value(notes).ok()?, path))
            })
            .collect();
        self.table = Some(Table {
            card: work.first().map(|(c, ..)| c.clone()),
            stage: "Drawing what it could look like",
            drawing: true,
            ..Default::default()
        });
        let wake = ctx.clone();
        self.start(ctx, move || {
            let draw = || {
                let (port, quick) = if work.iter().all(|(c, n, _)| local::native_preview(c, n)) {
                    (0, false)
                } else {
                    if !roomy {
                        local::rest(&model, text_port);
                    }
                    studio::open(port)?
                };
                for (card, notes, path) in &work {
                    if stop.load(Ordering::Relaxed) {
                        return Err(local::STOPPED.into());
                    }
                    let _ = tx.send(News::Dealt(card.clone().into()));
                    let file = path.to_str().ok_or("Expected a UTF-8 folder name")?;
                    if !path.exists() {
                        local::paint(card, notes, file, port, quick)?;
                    }
                    let _ = tx.send(News::Hung(card.id.clone()));
                    wake.request_repaint();
                }
                Ok(())
            };
            Reply::Drawn(draw())
        });
    }

    pub(super) fn controls(&mut self, ui: &mut Ui, card: Option<&Card>) {
        ui.set_width((ui.ctx().content_rect().width() - 52.).clamp(200., 338.));
        ui.strong("Local AI");
        if self.automatic {
            ui.label(connect::label(&self.model));
            if ui.button("Turn AI off").clicked() {
                self.switch_off();
            }
            if let Some(model) = connect::better(&self.models, &self.model).cloned() {
                ui.weak("A better writer is already on this computer.");
                let name = format!("Switch to {}", connect::label(&model));
                if ui.button(name).clicked() {
                    self.model = model;
                    self.swap = true;
                }
            }
            let mut ahead = self.ahead;
            if ui
                .checkbox(&mut ahead, "Work ahead while Ideate is open")
                .on_hover_text("Uses the graphics card. Finished ideas wait on the shelf.")
                .changed()
            {
                self.pause();
            }
            if !self.status.is_empty() {
                ui.weak(&self.status);
            }
        } else {
            ui.weak(if self.waits() {
                "This computer is busy with something else. The team starts by itself when there is room."
            } else {
                "Your team turns each roll into a finished idea. They read up on it, pitch, pick the best one and cook it into a product. It all runs on this computer."
            });
            self.switch(ui);
        }
        ui.separator();
        self.interests(ui);
        ui.separator();
        self.language(ui);
        ui.separator();
        self.artist(ui);
        ui.separator();
        ui.add_enabled_ui(self.pending.is_none() || self.automatic, |ui| {
            self.inputs(ui, card)
        });
    }
    /// Whose ideas these are. The writers, the judge and the choice of tools all go by it.
    fn interests(&mut self, ui: &mut Ui) {
        let label = ui.strong("What are you into?");
        ui.add(
            egui::TextEdit::multiline(&mut self.likes)
                .hint_text("Rust, puzzle games, tools for small shops. No social networks.")
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .char_limit(300),
        )
        .labelled_by(label.id);
        ui.weak(if self.likes.trim().is_empty() {
            "Leave it empty for a bit of everything."
        } else {
            "Ideas that go against this are dropped. It stays on this computer."
        });
        if let Some((often, seen)) = self.pantry.as_ref().and_then(Pantry::agreement) {
            ui.weak(format!(
                "Of two ideas, the reader prefers the one you kept {often} times out of 100. A coin would manage 50. Based on {seen} of your decisions."
            ));
        }
    }
    fn language(&mut self, ui: &mut Ui) {
        let listed = local::LANGUAGES
            .iter()
            .find(|(tag, ..)| *tag == self.locale)
            .filter(|_| !self.other_language);
        let label = ui.strong("Write ideas in");
        egui::ComboBox::from_id_salt("language")
            .selected_text(listed.map_or("Another language", |(_, own, _)| own))
            .show_ui(ui, |ui| {
                for (tag, own, _) in local::LANGUAGES {
                    let here = listed.is_some_and(|(t, ..)| *t == tag);
                    if ui.selectable_label(here, own).clicked() {
                        self.locale = tag.into();
                        self.other_language = false;
                    }
                }
                if ui
                    .selectable_label(listed.is_none(), "Another language")
                    .clicked()
                {
                    self.other_language = true;
                }
            })
            .response
            .labelled_by(label.id);
        if listed.is_none() {
            let label = ui.weak("Its language tag, such as ca for Catalan or tlh for Klingon");
            ui.add(
                egui::TextEdit::singleline(&mut self.locale)
                    .hint_text("ca")
                    .char_limit(32),
            )
            .labelled_by(label.id);
        }
        if self.locale != "en" {
            ui.weak("New ideas only. Buttons and raw cards stay in English, and nobody has checked how well your model writes it.");
        }
    }
    /// One button. Everything it needs, it finds, and when it can't it says what to do.
    pub(super) fn switch(&mut self, ui: &mut Ui) {
        let idle = self.pending.is_none() || self.waits();
        let label = if self.stuck() {
            "Try again"
        } else if self.waits() {
            "Let them cook now"
        } else {
            "Let them cook"
        };
        if self.fetch.as_ref().is_none_or(|f| f.artist)
            && ui.add_enabled_ui(idle, |ui| primary(ui, label)).inner
        {
            self.connect(ui.ctx());
        }
        if let Some(fetch) = self.fetch.as_ref().filter(|f| !f.artist) {
            ui.label(&fetch.line);
        }
        if !self.status.is_empty() {
            ui.weak(&self.status);
        }
        let Some(trouble) = self.trouble.clone() else {
            return;
        };
        if self.waits() {
            return;
        }
        ui.label(trouble.next_step());
        if let Trouble::NoModels { port } = trouble {
            self.shop(ui, port);
        }
        if ui
            .add(quiet(if self.copied {
                "Copied. Paste it into your assistant"
            } else {
                "Copy a request for an AI assistant"
            }))
            .on_hover_text(
                "Claude, Codex or another assistant that can run commands can set this up for you",
            )
            .clicked()
        {
            ui.ctx().copy_text(trouble.help_prompt());
            self.copied = true;
        }
    }
    /// Models worth having, with the one that suits this computer on top.
    fn shop(&mut self, ui: &mut Ui, port: u16) {
        let best = connect::pick(self.around.memory);
        match self.around.memory {
            Some(gb) => ui.weak(format!("This computer has {gb} GB for models.")),
            None => ui.weak("Pick a size that fits your graphics memory."),
        };
        for pick in PICKS {
            let have = self.models.iter().any(|m| m == pick.model);
            ui.horizontal_wrapped(|ui| {
                let text = format!("{} · {}", pick.model, pick.size);
                let button = Button::new(if pick == best {
                    RichText::new(text).strong()
                } else {
                    RichText::new(text)
                });
                if have {
                    ui.weak(format!("{} · installed", pick.model));
                } else if ui
                    .add_enabled(self.fetch.is_none(), button)
                    .on_hover_text("Download with Ollama")
                    .clicked()
                {
                    self.fetch_model(ui.ctx(), port, pick.model);
                }
                ui.weak(match pick.memory {
                    _ if pick == best => "suits this computer".into(),
                    0 => "for anything smaller".into(),
                    gb => format!("for {gb} GB and up"),
                });
            });
        }
    }
    fn artist(&mut self, ui: &mut Ui) {
        ui.strong("Concept art");
        if let Some(fetch) = self.fetch.as_ref().filter(|f| f.artist) {
            ui.label(&fetch.line);
            if ui.add(quiet("Stop the download")).clicked() {
                fetch.stop.store(true, Ordering::Relaxed);
            }
            return;
        }
        if !self.art_trouble.is_empty() {
            ui.label(&self.art_trouble);
        }
        if self.around.artist || studio::installed() {
            ui.checkbox(&mut self.art, "Draw a picture for each finished idea");
            if !self.art_trouble.is_empty() && ui.button("Try again").clicked() {
                self.art_trouble.clear();
                self.around.artist = true;
            }
            return;
        }
        ui.checkbox(&mut self.art, "Show service activity previews");
        if studio::offered() {
            ui.weak("A picture of each finished idea in use, drawn on this computer. It downloads stable-diffusion.cpp and FLUX.2 klein once, both free to use.");
            if ui
                .button(format!("Get the artist, {}", studio::SIZE))
                .clicked()
            {
                self.fetch(ui.ctx(), true, |tell, stop| studio::install(tell, stop));
            }
        } else {
            ui.weak("Start an image server with the Stable Diffusion WebUI API and give its port under AI settings.");
        }
    }
    fn inputs(&mut self, ui: &mut Ui, card: Option<&Card>) {
        if !show_more(ui, "ai-settings", "AI settings") {
            return;
        }
        ui.strong("Model");
        let mut picked = None;
        if !self.models.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(114.)
                .id_salt("models")
                .show(ui, |ui| {
                    for model in &self.models {
                        if ui
                            .selectable_label(self.model == *model, connect::label(model))
                            .on_hover_text(model)
                            .clicked()
                        {
                            picked = Some(model.clone());
                        }
                    }
                });
        }
        if let Some(model) = picked.filter(|m| *m != self.model) {
            self.model = model;
            self.swap = self.wanted;
        }
        let label = ui.label("Local model");
        ui.add(
            egui::TextEdit::singleline(&mut self.model)
                .hint_text("name:tag or llamacpp:alias")
                .char_limit(180),
        )
        .labelled_by(label.id);
        if show_more(ui, "shop", "Other models") {
            let port = self.port;
            self.shop(ui, port);
        }
        ui.horizontal(|ui| {
            ui.label("Text server port");
            if ui
                .add(egui::DragValue::new(&mut self.port).range(1..=65535))
                .changed()
            {
                self.models.clear();
            }
        });
        ui.horizontal(|ui| {
            ui.label("Image server port");
            ui.add(egui::DragValue::new(&mut self.image_port).range(1..=65535))
                .on_hover_text("Only if you run your own");
        });
        if ui
            .add_enabled(self.pending.is_none(), Button::new("Look for models again"))
            .clicked()
        {
            let port = self.port;
            self.status = "Checking local tools...".into();
            self.start(ui.ctx(), move || Reply::Models(local::detect(port)));
        }
        ui.checkbox(&mut self.read_docs, "Check docs and references online");
        if self.read_docs {
            ui.weak("Reads up to two stack pages, an article for each concept and a version table. No idea or prompt is ever sent.");
            for url in card
                .into_iter()
                .flat_map(|c| c.route.sources.iter().take(2))
            {
                ui.weak(url);
            }
        }
        ui.weak("AI stays on for next time, until you turn it off.");
    }
}
const DRY: &str = "Every card these filters allow has been dealt. Change them to go on.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idea_card::tests::finished;

    fn folder() -> PathBuf {
        crate::idea_card::tests::folder("panel")
    }
    fn panel(dir: &Path) -> Panel {
        let mut panel = Panel {
            look: |_| Surroundings::default(),
            connector: |kept, _| {
                Ok(Link {
                    port: 9,
                    models: vec!["gemma4:26b".into()],
                    model: if kept.is_empty() { "gemma4:26b" } else { kept }.into(),
                    started: false,
                })
            },
            ..Default::default()
        };
        panel.set_directory(Some(dir.into()));
        panel
    }
    fn session() -> Session {
        Session::new(1234, Filter::default()).unwrap()
    }
    fn deliver(panel: &mut Panel, reply: Reply) {
        let (tx, rx) = mpsc::channel();
        panel.pending = Some(rx);
        tx.send(reply).unwrap();
        panel.poll(&egui::Context::default());
    }
    fn written(panel: &mut Panel, order: Order, card: &Card, result: Result<String, String>) {
        deliver(
            panel,
            Reply::Written(order, Some(card.clone().into()), result),
        );
    }
    fn settle(panel: &mut Panel, ctx: &egui::Context) {
        let until = Instant::now() + Duration::from_secs(5);
        while panel.pending.is_some() && Instant::now() < until {
            panel.poll(ctx);
            std::thread::yield_now();
        }
        assert!(panel.pending.is_none());
    }

    #[test]
    fn the_panel_asks_what_you_are_into_and_points_out_a_better_model() {
        let (ctx, dir) = (egui::Context::default(), folder());
        let mut panel = panel(&dir);
        panel.connect(&ctx);
        settle(&mut panel, &ctx);
        let words = |panel: &mut Panel| {
            let mut drawn = ctx.run_ui(egui::RawInput::default(), |ui| panel.controls(ui, None));
            drawn.textures_delta.clear();
            let text = drawn.shapes.iter().filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            });
            text.collect::<Vec<_>>().join("\n")
        };
        let shown = words(&mut panel);
        assert!(shown.contains("What are you into?") && shown.contains("a bit of everything"));
        assert!(!shown.contains("Switch to"), "{shown}");
        panel.likes = "Rust and retro games".into();
        let file = "llamacpp:Qwen4-35B-A3B-UD-IQ4_XS";
        panel.models.push(file.into());
        let shown = words(&mut panel);
        assert!(shown.contains("Rust and retro games") && shown.contains("are dropped"));
        assert!(
            shown.contains("Switch to Qwen4-35B-A3B-UD-IQ4_XS"),
            "{shown}"
        );
        // Picking another model connects again, since it may live somewhere else.
        (panel.model, panel.swap) = (file.into(), true);
        panel.advance(&ctx, &session(), &Filter::default(), None, false);
        assert!(!panel.swap && panel.pending.is_some());
        settle(&mut panel, &ctx);
        assert!(panel.on() && panel.model == file);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn one_switch_connects_repairs_itself_and_explains_trouble() {
        let (ctx, dir) = (egui::Context::default(), folder());
        let mut panel = panel(&dir);
        let card = session().current;
        assert_eq!(panel.label(), "AI off");
        panel.connect(&ctx);
        assert_eq!(panel.label(), "AI connecting...");
        settle(&mut panel, &ctx);
        assert!(panel.on() && panel.port == 9 && panel.model == "gemma4:26b");
        // A bad answer is not a lost connection.
        let order = || Order::Card(card.clone().into());
        let wrong = "The model kept getting the idea wrong";
        written(&mut panel, order(), &card, Err(wrong.into()));
        assert!(panel.on() && panel.failure.as_ref().unwrap().1 == wrong);
        // A lost one is found again once, quietly, and the work is not forgotten.
        let lost = || Err("Local adapter: refused".to_owned());
        written(&mut panel, order(), &card, lost());
        assert!(panel.retried && panel.waiting() == 1);
        settle(&mut panel, &ctx);
        assert!(panel.on());
        written(&mut panel, order(), &card, lost());
        assert!(!panel.on() && panel.status().contains("AI turned off"));

        panel.connector = |_, _| Err(Trouble::NoModels { port: 9 });
        panel.ask("A lighthouse", Filter::default(), None);
        panel.connect(&ctx);
        settle(&mut panel, &ctx);
        assert_eq!(panel.trouble, Some(Trouble::NoModels { port: 9 }));
        assert_eq!(panel.waiting(), 1, "what somebody typed is kept");
        ctx.run_ui(egui::RawInput::default(), |ui| panel.controls(ui, None))
            .textures_delta
            .clear();
        assert!(panel.pending.is_none() && panel.fetch.is_none());
        assert!(!dir.exists(), "nothing downloads or saves by itself");
    }

    #[test]
    fn writers_start_by_themselves_and_wait_for_a_busy_card() {
        let (ctx, dir) = (egui::Context::default(), folder());
        let mut panel = panel(&dir);
        let free = panel.connector;
        panel.connector = |_, asked| {
            assert!(!asked);
            Err(Trouble::Busy)
        };
        panel.begin(&ctx);
        settle(&mut panel, &ctx);
        assert!(!panel.on() && panel.wanted && !panel.stuck());
        assert_eq!(panel.label(), "AI waiting");
        // Nothing happens until it is time to look again, and then it works.
        panel.poll(&ctx);
        assert!(panel.pending.is_none());
        panel.connector = free;
        panel.again = Some(Instant::now());
        panel.poll(&ctx);
        settle(&mut panel, &ctx);
        assert!(panel.on() && panel.trouble.is_none() && panel.again.is_none());
        // Somebody in a hurry does not have to wait.
        panel.turn_off();
        panel.trouble = Some(Trouble::Busy);
        panel.connector = |_, asked| {
            assert!(asked);
            Err(Trouble::NotInstalled)
        };
        panel.connect(&ctx);
        settle(&mut panel, &ctx);
        assert!(panel.stuck() && panel.again.is_none());
    }

    #[test]
    fn finished_work_lands_on_the_shelf_and_own_ideas_open() {
        let dir = folder();
        let mut panel = panel(&dir);
        let card = session().current;
        let result = finished(&card, "Late Start");
        let order = || Order::Card(card.clone().into());
        written(&mut panel, order(), &card, Ok(result.to_string()));
        assert_eq!(panel.pantry.as_ref().unwrap().stocked(), 1);
        assert!(panel.finished.is_empty());
        panel.remix(&card, true);
        panel.remix(&card, false);
        assert_eq!(panel.waiting(), 1);
        let remix = panel.orders.pop_front().unwrap();
        assert!(matches!(remix, Order::Remix(_, true)));
        let mut new = finished(&card, "Different");
        new["notes"]["moment"] = json!("An entirely different interaction.");
        written(&mut panel, remix, &card, Ok(new.to_string()));
        assert_eq!(
            panel.pantry.as_ref().unwrap().read(&card.id).unwrap()["notes"]["name"],
            "Different"
        );
        panel.step_back(&card).unwrap();
        assert_eq!(
            panel.pantry.as_ref().unwrap().read(&card.id).unwrap()["notes"]["name"],
            "Late Start"
        );
        // Talking about it changes the scene, so the old picture goes. One step back is possible.
        std::fs::write(dir.join(format!("{}.png", card.id)), "old").unwrap();
        panel.pantry.as_mut().unwrap().hung(&card.id);
        let mut next = finished(&card, "Early Start");
        next["scene"] = json!("A sunrise.");
        next["before"] =
            json!({"notes":result["notes"],"text":result["text"],"scene":result["scene"]});
        let say = Order::Say(card.clone().into(), "Mornings".into());
        written(&mut panel, say, &card, Ok(next.to_string()));
        let read = |panel: &Panel| panel.pantry.as_ref().unwrap().read(&card.id).unwrap();
        assert_eq!(read(&panel)["notes"]["name"], "Early Start");
        assert!(!panel.pantry.as_ref().unwrap().drawn(&card.id));
        panel.step_back(&card).unwrap();
        assert_eq!(read(&panel)["notes"]["name"], "Late Start");
        assert!(panel.step_back(&card).is_err());

        let own = ideate::Deck::new(Filter::default(), 5).unwrap().at(0);
        let mut result = finished(&own, "Ghost Light");
        result["asked"] = json!("A lighthouse for ghosts");
        let order = Order::Own(
            "A lighthouse for ghosts".into(),
            Filter::default().into(),
            None,
        );
        written(&mut panel, order, &own, Ok(result.to_string()));
        assert_eq!(panel.finished.pop_front().unwrap(), own);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn whoever_waits_goes_before_the_shelf() {
        let (ctx, dir, session) = (egui::Context::default(), folder(), session());
        let filter = Filter::default();
        let mut panel = panel(&dir);
        panel.advance(&ctx, &session, &filter, Some(&session.current), true);
        assert!(!panel.working(), "nothing happens before AI is on");
        panel.automatic = true;
        // Keep a job open so the next decision is only about stopping it.
        let (_open, rx) = mpsc::channel();
        panel.pending = Some(rx);
        let ahead = Order::Ahead(
            session.clone().into(),
            filter.clone().into(),
            BTreeSet::new(),
        );
        panel.current = Some(ahead);
        panel.table = Some(Table {
            card: Some(session.current.clone()),
            ..Default::default()
        });
        let halted = |p: &Panel| p.stop.load(Ordering::Relaxed);
        panel.advance(&ctx, &session, &filter, Some(&session.current), true);
        assert!(!halted(&panel), "it is already working on this one");
        let games = Filter {
            kind: "game".into(),
            ..Default::default()
        };
        panel.advance(&ctx, &session, &games, None, true);
        assert!(halted(&panel), "a different filter needs the next slot");
        panel.stop = Arc::default();
        assert_eq!(panel.stage(&session.current.id), Some(""));
        let other = ideate::Deck::new(filter.clone(), 77).unwrap().at(0);
        panel.advance(&ctx, &session, &filter, Some(&other), true);
        assert!(halted(&panel));
        panel.stop = Arc::default();
        panel.say(&other, "Hello");
        assert!(panel.waits_for(&other.id));
        panel.advance(&ctx, &session, &filter, None, true);
        assert!(halted(&panel));
        // A break stops the shelf and nothing else.
        panel.stop = Arc::default();
        panel.model.clear();
        panel.pause();
        assert!(halted(&panel) && !panel.ahead);
        panel.done();
        panel.orders.clear();
        panel.advance(&ctx, &session, &filter, None, true);
        assert!(!panel.working());
    }

    #[test]
    fn working_ahead_gives_up_politely() {
        let dir = folder();
        let mut panel = panel(&dir);
        panel.automatic = true;
        let session = session();
        let ahead = || {
            let filter = Filter::default().into();
            Order::Ahead(session.clone().into(), filter, BTreeSet::new())
        };
        written(
            &mut panel,
            ahead(),
            &session.current,
            Err(local::STOPPED.into()),
        );
        assert!(panel.misses == 0 && panel.failed.is_empty());
        // Dropping a weak one is the bar at work and not a miss.
        let weak = Some(Box::new(session.current.clone()));
        deliver(
            &mut panel,
            Reply::Written(ahead(), weak, Err(local::WEAK.into())),
        );
        assert!(panel.misses == 0 && panel.failed.remove(&session.current.id));
        deliver(&mut panel, Reply::Written(ahead(), None, Err(DRY.into())));
        assert_eq!(panel.dry, Some(Filter::default()));
        for _ in 0..PATIENCE {
            written(
                &mut panel,
                ahead(),
                &session.current,
                Err("Nonsense".into()),
            );
        }
        assert!(!panel.ahead && panel.on() && panel.status().contains("break"));
        assert!(panel.failure.is_none() && panel.failed.contains(&session.current.id));
        deliver(&mut panel, Reply::Drawn(Err("No image program".into())));
        assert!(!panel.can_draw() && panel.on());
        panel.draw_again(&session.current.id);
        assert!(panel.art_trouble.is_empty());
    }

    /// Runs only when somebody names a model: the whole trip from a raw card to a finished one.
    #[test]
    fn opt_in_live_workshop() {
        let Ok(model) = std::env::var("IDEATE_TEST_LOCAL_MODEL") else {
            return;
        };
        let (ctx, dir, session) = (egui::Context::default(), folder(), session());
        let mut panel = panel(&dir);
        panel.port = std::env::var("IDEATE_TEST_LOCAL_PORT")
            .unwrap()
            .parse()
            .unwrap();
        (panel.model, panel.automatic) = (model, true);
        let filter = Filter::default();
        panel.advance(&ctx, &session, &filter, Some(&session.current), true);
        let until = Instant::now() + Duration::from_secs(600);
        while panel.working() && Instant::now() < until {
            panel.poll(&ctx);
            std::thread::sleep(Duration::from_millis(50));
        }
        let saved = panel.pantry.as_ref().unwrap().read(&session.current.id);
        println!(
            "{}",
            ideate::fidelity::brief(&session.current, saved.as_ref())
        );
        assert!(saved.is_some(), "{:?}", panel.failure);
        // Then by itself, until something clears the bar.
        while panel.pantry.as_ref().unwrap().stocked() < 2 && Instant::now() < until {
            panel.advance(&ctx, &session, &filter, None, true);
            panel.poll(&ctx);
            std::thread::sleep(Duration::from_millis(50));
        }
        println!("Dropped {} on the way to a second", panel.failed.len());
        assert!(panel.on() && panel.pantry.as_ref().unwrap().stocked() == 2);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
