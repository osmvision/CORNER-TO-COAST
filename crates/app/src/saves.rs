//! Saved lives. Every life is its own world: the player's America, the gangs, the Law and the
//! neighbourhood, which only move when the player ends a week. A player keeps up to three lives in
//! slots; each one saves itself after every action, and there is no going back to an older save.
//!
//! The worlds of recent players stay in memory; a `SaveStore` keeps them for good (Postgres on the
//! server, a map in memory when no database is configured).

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use engine::{FrontPage, Wall, World};
use tokio::sync::Mutex as WorldLock;

use crate::SaveSummary;

/// Lives a player can keep at once.
pub const SLOTS: u8 = crate::LIFE_SLOTS;
/// Worlds kept in memory before the least recently used ones are dropped (they stay saved).
const CACHE_MAX: usize = 256;
/// Chosen slots remembered before starting over.
const SLOTS_MAX: usize = 4096;

pub type Fut<T> = Pin<Box<dyn Future<Output = Result<T, String>> + Send>>;

/// Where lives are kept for good.
pub trait SaveStore: Send + Sync {
    fn load(&self, owner: String, slot: u8) -> Fut<Option<World>>;
    fn save(&self, owner: String, summary: SaveSummary, world: World) -> Fut<()>;
    fn list(&self, owner: String) -> Fut<Vec<SaveSummary>>;
    fn delete(&self, owner: String, slot: u8) -> Fut<()>;
    /// Gives lives of `from` to `to`, all at once or not at all. Each one comes with the slot it
    /// leaves; its summary holds the slot it goes to, which must be free. The wall goes along, even
    /// when there is no life to move.
    fn move_lives(&self, from: String, to: String, moves: Vec<(u8, SaveSummary, World)>)
    -> Fut<()>;
    /// The slot the player last chose, if any.
    fn chosen(&self, owner: String) -> Fut<Option<u8>>;
    fn choose(&self, owner: String, slot: u8) -> Fut<()>;
    /// The front pages of the lives this owner finished, oldest first. Erasing a life leaves them.
    fn wall(&self, owner: String) -> Fut<Vec<FrontPage>>;
    /// Hangs a page; a life already on the wall keeps the page it has.
    fn pin(&self, owner: String, page: FrontPage) -> Fut<()>;
}

/// Hangs `page` unless its life is there already.
fn hang(wall: &mut Vec<FrontPage>, page: FrontPage) {
    if wall.iter().all(|p| p.life != page.life) {
        wall.push(page);
    }
}

/// Lives kept in memory only: they are gone when the server restarts.
#[derive(Default)]
pub struct MemoryStore {
    lives: Mutex<HashMap<(String, u8), (SaveSummary, World)>>,
    chosen: Mutex<HashMap<String, u8>>,
    walls: Mutex<HashMap<String, Vec<FrontPage>>>,
}

impl SaveStore for MemoryStore {
    fn load(&self, owner: String, slot: u8) -> Fut<Option<World>> {
        let w = self
            .lives
            .lock()
            .ok()
            .and_then(|l| l.get(&(owner, slot)).map(|(_, w)| w.clone()));
        Box::pin(async move { Ok(w) })
    }

    fn save(&self, owner: String, summary: SaveSummary, world: World) -> Fut<()> {
        if let Ok(mut l) = self.lives.lock() {
            l.insert((owner, summary.slot), (summary, world));
        }
        Box::pin(async { Ok(()) })
    }

    fn list(&self, owner: String) -> Fut<Vec<SaveSummary>> {
        let mut out: Vec<SaveSummary> = self
            .lives
            .lock()
            .map(|l| {
                l.iter()
                    .filter(|((o, _), _)| *o == owner)
                    .map(|(_, (s, _))| s.clone())
                    .collect()
            })
            .unwrap_or_default();
        out.sort_by_key(|s| s.slot);
        Box::pin(async move { Ok(out) })
    }

    fn delete(&self, owner: String, slot: u8) -> Fut<()> {
        if let Ok(mut l) = self.lives.lock() {
            l.remove(&(owner, slot));
        }
        Box::pin(async { Ok(()) })
    }

    fn move_lives(
        &self,
        from: String,
        to: String,
        moves: Vec<(u8, SaveSummary, World)>,
    ) -> Fut<()> {
        let out = match self.lives.lock() {
            Ok(l)
                if moves
                    .iter()
                    .any(|(_, s, _)| l.contains_key(&(to.clone(), s.slot))) =>
            {
                Err("slot taken".to_owned())
            }
            Ok(mut l) => {
                for (old, summary, world) in moves {
                    l.remove(&(from.clone(), old));
                    l.insert((to.clone(), summary.slot), (summary, world));
                }
                Ok(())
            }
            Err(e) => Err(e.to_string()),
        };
        if out.is_ok()
            && let Ok(mut w) = self.walls.lock()
            && let Some(pages) = w.remove(&from)
        {
            let mine = w.entry(to).or_default();
            pages.into_iter().for_each(|p| hang(mine, p));
        }
        Box::pin(async move { out })
    }

    fn chosen(&self, owner: String) -> Fut<Option<u8>> {
        let s = self.chosen.lock().ok().and_then(|c| c.get(&owner).copied());
        Box::pin(async move { Ok(s) })
    }

    fn choose(&self, owner: String, slot: u8) -> Fut<()> {
        if let Ok(mut c) = self.chosen.lock() {
            c.insert(owner, slot);
        }
        Box::pin(async { Ok(()) })
    }

    fn wall(&self, owner: String) -> Fut<Vec<FrontPage>> {
        let pages = self.walls.lock().ok().and_then(|w| w.get(&owner).cloned());
        Box::pin(async move { Ok(pages.unwrap_or_default()) })
    }

    fn pin(&self, owner: String, page: FrontPage) -> Fut<()> {
        if let Ok(mut w) = self.walls.lock() {
            hang(w.entry(owner).or_default(), page);
        }
        Box::pin(async { Ok(()) })
    }
}

/// A life in memory. `erased` stops a move still waiting its turn from saving it back.
struct Slot {
    world: World,
    erased: bool,
}

type Live = Arc<WorldLock<Slot>>;

fn live_slot(world: World) -> Live {
    Arc::new(WorldLock::new(Slot {
        world,
        erased: false,
    }))
}

/// The lives of every player: a cache in front of the store.
pub struct Saves {
    store: Arc<dyn SaveStore>,
    cache: Mutex<HashMap<(String, u8), (Live, Instant)>>,
    /// The slot each recent player chose, so a move does not ask the database first.
    slots: Mutex<HashMap<String, u8>>,
    /// The world as a new life finds it, shown behind the join screen. It never moves.
    lobby: World,
}

pub type SharedSaves = Arc<Saves>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn fresh_seed() -> u64 {
    let mut b = [0u8; 8];
    if getrandom::fill(&mut b).is_err() {
        return std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1980, |d| d.as_nanos() as u64);
    }
    u64::from_le_bytes(b)
}

impl Saves {
    pub fn new(store: Arc<dyn SaveStore>) -> Self {
        Saves {
            store,
            cache: Mutex::new(HashMap::new()),
            slots: Mutex::new(HashMap::new()),
            lobby: engine::starting_world(1980).expect("data files are valid"),
        }
    }

    pub fn lobby(&self) -> &World {
        &self.lobby
    }

    pub async fn list(&self, owner: &str) -> Result<Vec<SaveSummary>, String> {
        self.store.list(owner.to_owned()).await
    }

    /// The slot the player plays in: the one they chose, else the first.
    pub async fn chosen(&self, owner: &str) -> Result<u8, String> {
        if let Some(s) = self.slots.lock().ok().and_then(|c| c.get(owner).copied()) {
            return Ok(s);
        }
        let slot = self
            .store
            .chosen(owner.to_owned())
            .await?
            .filter(|s| (1..=SLOTS).contains(s))
            .unwrap_or(1);
        self.remember(owner, slot);
        Ok(slot)
    }

    fn remember(&self, owner: &str, slot: u8) {
        if let Ok(mut c) = self.slots.lock() {
            if c.len() >= SLOTS_MAX {
                c.clear();
            }
            c.insert(owner.to_owned(), slot);
        }
    }

    pub async fn choose(&self, owner: &str, slot: u8) -> Result<(), String> {
        if !(1..=SLOTS).contains(&slot) {
            return Err("bad slot".into());
        }
        self.store.choose(owner.to_owned(), slot).await?;
        self.remember(owner, slot);
        Ok(())
    }

    /// Erases a life for good.
    pub async fn delete(&self, owner: &str, slot: u8) -> Result<(), String> {
        // Wait for the move being saved, then turn away the ones behind it.
        let live = self.live(owner, slot).await?;
        let mut held = match &live {
            Some(l) => Some(l.lock().await),
            None => None,
        };
        // Its front page outlives it.
        if let Some(l) = &held {
            self.hang_page(owner, &l.world).await?;
        }
        self.store.delete(owner.to_owned(), slot).await?;
        if let Some(l) = held.as_mut() {
            l.erased = true;
        }
        if let Ok(mut c) = self.cache.lock() {
            c.remove(&(owner.to_owned(), slot));
        }
        Ok(())
    }

    /// Hangs the front page of a finished life on its owner's wall, once.
    async fn hang_page(&self, owner: &str, world: &World) -> Result<(), String> {
        let Some(life) = world.over(owner) else {
            return Ok(());
        };
        let wall = self.store.wall(owner.to_owned()).await?;
        if wall.iter().any(|p| p.life == life) {
            return Ok(());
        }
        match world.front_page(owner, &wall) {
            Some(page) => self.store.pin(owner.to_owned(), page).await,
            None => Ok(()),
        }
    }

    /// Every front page this player ever earned. Lives that ended before there was a wall, or whose
    /// page could not be saved at the time, are pinned now.
    pub async fn wall(&self, owner: &str) -> Result<Wall, String> {
        let chosen = self.chosen(owner).await?;
        let mut now = None;
        for life in self.list(owner).await? {
            if life.ending.is_some()
                && let Some(l) = self.live(owner, life.slot).await?
            {
                let held = l.lock().await;
                self.hang_page(owner, &held.world).await?;
                if life.slot == chosen {
                    now = held.world.over(owner);
                }
            }
        }
        Ok(Wall {
            pages: self.store.wall(owner.to_owned()).await?,
            now,
        })
    }

    /// Moves every life of `from` into the free slots of `to`, all of them or none, and plays on
    /// with the one that was in play. Answers `false` when they do not all fit. The wall always
    /// goes along: it has room for everybody.
    pub async fn adopt(&self, from: &str, to: &str) -> Result<bool, String> {
        let lives = self.list(from).await?;
        if lives.is_empty() {
            return self.move_wall(from, to).await.map(|()| true);
        }
        let taken: Vec<u8> = self.list(to).await?.iter().map(|l| l.slot).collect();
        let mut free: Vec<u8> = (1..=SLOTS).filter(|s| !taken.contains(s)).collect();
        if lives.len() > free.len() {
            return self.move_wall(from, to).await.map(|()| false);
        }
        let playing = self.chosen(from).await?;
        let mut live = Vec::new();
        for life in lives {
            if let Some(l) = self.live(from, life.slot).await? {
                live.push((life.slot, l));
            }
        }
        // Every life is held until all have moved, so none can take a turn half way.
        let mut held = Vec::new();
        let mut moves = Vec::new();
        for (old, l) in &live {
            let h = l.lock().await;
            let mut world = h.world.clone();
            if h.erased || !world.claim(from, to) {
                continue;
            }
            // The same slot when it is free, so the menu looks the same after signing in.
            let at = free.iter().position(|s| s == old).unwrap_or(0);
            let slot = free.remove(at);
            let summary = summary_of(&world, to, slot).ok_or("no player in this life")?;
            held.push((*old, slot, h));
            moves.push((*old, summary, world));
        }
        self.store
            .move_lives(from.to_owned(), to.to_owned(), moves)
            .await?;
        let mut now_playing = None;
        for (old, slot, mut h) in held {
            h.erased = true;
            if let Ok(mut c) = self.cache.lock() {
                c.remove(&(from.to_owned(), old));
                c.remove(&(to.to_owned(), slot));
            }
            if old == playing {
                now_playing = Some(slot);
            }
        }
        match now_playing {
            Some(slot) => self.choose(to, slot).await.map(|()| true),
            None => Ok(true),
        }
    }

    async fn move_wall(&self, from: &str, to: &str) -> Result<(), String> {
        if self.store.wall(from.to_owned()).await?.is_empty() {
            return Ok(());
        }
        self.store
            .move_lives(from.to_owned(), to.to_owned(), Vec::new())
            .await
    }

    /// The world of the chosen life, loaded once and then kept in memory.
    async fn live(&self, owner: &str, slot: u8) -> Result<Option<Live>, String> {
        let key = (owner.to_owned(), slot);
        if let Ok(mut c) = self.cache.lock()
            && let Some((w, used)) = c.get_mut(&key)
        {
            *used = Instant::now();
            return Ok(Some(w.clone()));
        }
        let Some(mut world) = self.store.load(owner.to_owned(), slot).await? else {
            return Ok(None);
        };
        world.upgrade();
        let live = live_slot(world);
        let mut c = self.cache.lock().map_err(err)?;
        let live = c
            .entry(key)
            .or_insert_with(|| (live, Instant::now()))
            .0
            .clone();
        if c.len() > CACHE_MAX {
            let idle: Vec<_> = {
                let mut v: Vec<_> = c
                    .iter()
                    .filter(|(_, (w, _))| Arc::strong_count(w) == 1)
                    .map(|(k, (_, t))| (k.clone(), *t))
                    .collect();
                v.sort_by_key(|(_, t)| *t);
                v.into_iter()
                    .take(c.len() - CACHE_MAX)
                    .map(|(k, _)| k)
                    .collect()
            };
            for k in idle {
                c.remove(&k);
            }
        }
        Ok(Some(live))
    }

    /// Reads the chosen life, if it has begun.
    pub async fn read<T>(
        &self,
        owner: &str,
        f: impl FnOnce(&World) -> T,
    ) -> Result<Option<T>, String> {
        let slot = self.chosen(owner).await?;
        match self.live(owner, slot).await? {
            Some(w) => Ok(Some(f(&w.lock().await.world))),
            None => Ok(None),
        }
    }

    /// Changes the chosen life and saves it before answering, so nothing is lost if the player
    /// closes the page. `start` makes a fresh world when the slot is empty (a new life); without
    /// it an empty slot is an error.
    pub async fn write<T>(
        &self,
        owner: &str,
        start: bool,
        f: impl FnOnce(&mut World) -> Result<T, String>,
    ) -> Result<T, String> {
        let slot = self.chosen(owner).await?;
        let live = match self.live(owner, slot).await? {
            Some(w) => w,
            None if start => {
                let world = engine::starting_world(fresh_seed()).map_err(err)?;
                let mut c = self.cache.lock().map_err(err)?;
                c.entry((owner.to_owned(), slot))
                    .or_insert_with(|| (live_slot(world), Instant::now()))
                    .0
                    .clone()
            }
            None => return Err("NoLife".into()),
        };
        let mut held = live.lock().await;
        if held.erased {
            return Err("NoLife".into());
        }
        // Played on a copy: if the save fails, the life in memory has not moved either.
        let mut next = held.world.clone();
        let out = f(&mut next)?;
        if let Some(summary) = summary_of(&next, owner, slot) {
            self.store
                .save(owner.to_owned(), summary, next.clone())
                .await?;
        }
        let ended = held.world.over(owner).is_none() && next.over(owner).is_some();
        held.world = next;
        // The life is safe already: a page that cannot be hung now is hung with the next look at
        // the wall.
        if ended && let Err(e) = self.hang_page(owner, &held.world).await {
            eprintln!("a front page is late: {e}");
        }
        Ok(out)
    }
}

/// What the slot menu shows of a life, without loading its world.
pub fn summary_of(w: &World, owner: &str, slot: u8) -> Option<SaveSummary> {
    let p = w.player(owner)?;
    let date = engine::date_at(w.tick);
    Some(SaveSummary {
        slot,
        name: p.name.clone(),
        nickname: p.nickname.clone(),
        portrait: p.identity.portrait.clone(),
        city: w
            .cities
            .iter()
            .find(|c| c.id == p.city)
            .map_or_else(|| p.city.clone(), |c| c.name.clone()),
        week: date.week,
        year: date.year,
        month: date.month,
        rung: p.rung(),
        title: p.says(&p.title().name),
        corners: p.corners,
        cash: p.cash,
        respect: p.respect,
        age: p.life.age,
        difficulty: p.difficulty,
        ending: p
            .life
            .ending
            .as_deref()
            .and_then(engine::ending)
            .map(|e| p.says(&e.title)),
        saved_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saves() -> Saves {
        Saves::new(Arc::new(MemoryStore::default()))
    }

    async fn begin(s: &Saves, owner: &str, name: &str) {
        let city = s.lobby().cities[0].id.clone();
        s.write(owner, true, |w| {
            w.join(owner, name, "", &city)
                .map(|_| ())
                .map_err(|e| e.to_string())
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn a_guest_who_signs_in_keeps_every_life() {
        let s = saves();
        let (guest, me) = ("p-guest-test", "p-account-test");
        begin(&s, me, "Rosa").await;
        begin(&s, guest, "Deacon").await;
        s.choose(guest, 2).await.unwrap();
        begin(&s, guest, "Lulu").await;

        assert!(s.adopt(guest, me).await.unwrap());
        let mut names: Vec<_> = s
            .list(me)
            .await
            .unwrap()
            .into_iter()
            .map(|l| l.name)
            .collect();
        names.sort();
        assert_eq!(names, vec!["Deacon", "Lulu", "Rosa"]);
        assert!(s.list(guest).await.unwrap().is_empty());
        // The life they were playing is the one they go on with.
        let name = s
            .read(me, |w| w.player(me).map(|p| p.name.clone()))
            .await
            .unwrap();
        assert_eq!(name.flatten().as_deref(), Some("Lulu"));
        assert!(s.write(me, false, |_| Ok(())).await.is_ok());

        // A full account takes nothing, and the guest loses nothing.
        begin(&s, "p-guest-late", "Kim").await;
        assert!(!s.adopt("p-guest-late", me).await.unwrap());
        assert_eq!(s.list("p-guest-late").await.unwrap().len(), 1);
        // Signing in without a life is always fine.
        assert!(s.adopt("p-guest-empty", me).await.unwrap());
    }

    #[tokio::test]
    async fn three_lives_kept_apart_and_erased_for_good() {
        let s = saves();
        let me = "p-saves-test";
        assert_eq!(s.chosen(me).await.unwrap(), 1);
        begin(&s, me, "Rosa").await;

        s.choose(me, 2).await.unwrap();
        assert!(
            s.read(me, |w| w.player(me).is_some())
                .await
                .unwrap()
                .is_none()
        );
        assert!(s.write(me, false, |_| Ok(())).await.is_err());
        begin(&s, me, "Deacon").await;

        let lives = s.list(me).await.unwrap();
        let names: Vec<_> = lives.iter().map(|l| (l.slot, l.name.as_str())).collect();
        assert_eq!(names, vec![(1, "Rosa"), (2, "Deacon")]);

        s.choose(me, 1).await.unwrap();
        let name = s
            .read(me, |w| w.player(me).map(|p| p.name.clone()))
            .await
            .unwrap();
        assert_eq!(name.flatten().as_deref(), Some("Rosa"));

        s.delete(me, 2).await.unwrap();
        assert_eq!(s.list(me).await.unwrap().len(), 1);
        assert!(s.choose(me, 4).await.is_err());
    }

    #[tokio::test]
    async fn a_life_reloads_from_the_store_after_the_cache_forgets_it() {
        let store: Arc<dyn SaveStore> = Arc::new(MemoryStore::default());
        let me = "p-saves-reload";
        begin(&Saves::new(store.clone()), me, "Lulu").await;
        let later = Saves::new(store);
        let name = later
            .read(me, |w| w.player(me).map(|p| p.name.clone()))
            .await
            .unwrap();
        assert_eq!(name.flatten().as_deref(), Some("Lulu"));
    }

    /// A store whose saves can be made to fail.
    #[derive(Default)]
    struct Flaky {
        inner: MemoryStore,
        down: std::sync::atomic::AtomicBool,
    }

    impl SaveStore for Flaky {
        fn load(&self, owner: String, slot: u8) -> Fut<Option<World>> {
            self.inner.load(owner, slot)
        }
        fn save(&self, owner: String, summary: SaveSummary, world: World) -> Fut<()> {
            if self.down.load(std::sync::atomic::Ordering::Relaxed) {
                return Box::pin(async { Err("down".into()) });
            }
            self.inner.save(owner, summary, world)
        }
        fn list(&self, owner: String) -> Fut<Vec<SaveSummary>> {
            self.inner.list(owner)
        }
        fn delete(&self, owner: String, slot: u8) -> Fut<()> {
            self.inner.delete(owner, slot)
        }
        fn move_lives(
            &self,
            from: String,
            to: String,
            moves: Vec<(u8, SaveSummary, World)>,
        ) -> Fut<()> {
            if self.down.load(std::sync::atomic::Ordering::Relaxed) {
                return Box::pin(async { Err("down".into()) });
            }
            self.inner.move_lives(from, to, moves)
        }
        fn chosen(&self, owner: String) -> Fut<Option<u8>> {
            self.inner.chosen(owner)
        }
        fn choose(&self, owner: String, slot: u8) -> Fut<()> {
            self.inner.choose(owner, slot)
        }
        fn wall(&self, owner: String) -> Fut<Vec<FrontPage>> {
            self.inner.wall(owner)
        }
        fn pin(&self, owner: String, page: FrontPage) -> Fut<()> {
            if self.down.load(std::sync::atomic::Ordering::Relaxed) {
                return Box::pin(async { Err("down".into()) });
            }
            self.inner.pin(owner, page)
        }
    }

    async fn finish(s: &Saves, owner: &str, ending: &str) {
        s.write(owner, false, |w| {
            w.players[0].life.ending = Some(ending.into());
            Ok(())
        })
        .await
        .unwrap();
    }

    fn endings_of(w: &Wall) -> Vec<&str> {
        w.pages.iter().map(|p| p.ending.as_str()).collect()
    }

    /// The database holds summaries as they were written. One that no longer reads hides every life
    /// its player has.
    #[test]
    fn the_menu_reads_a_summary_from_before_levels_and_an_older_server_reads_a_new_one() {
        let old = r#"{"slot":2,"name":"Rosa","nickname":"","portrait":"","city":"Albuquerque",
            "week":9,"year":1980,"month":3,"rung":"Block","corners":2,"cash":310,"respect":12,
            "saved_at":1766000000}"#;
        let s: SaveSummary = serde_json::from_str(old).unwrap();
        assert_eq!((s.slot, s.corners, s.title.en.as_str()), (2, 2, ""));
        let new = serde_json::to_value(&s).unwrap();
        assert_eq!(new["rung"], "Block");
    }

    /// Opens saves another version wrote and plays on: `OLD_SAVES=<folder of worlds as json>`.
    #[test]
    #[ignore = "needs saves from another version"]
    fn old_saves_open_and_play_on() {
        let dir = std::env::var("OLD_SAVES").expect("a folder");
        let (mut opened, mut over, mut weeks, mut cards) = (0, 0, 0, 0);
        for file in std::fs::read_dir(dir).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            let at = path.display().to_string();
            let mut w: World = serde_json::from_str(&std::fs::read_to_string(&path).unwrap())
                .unwrap_or_else(|e| panic!("{at}: {e}"));
            let id = w.players[0].id.clone();
            let was = (w.players[0].cash, w.players[0].corners);
            w.upgrade();
            let p = &w.players[0];
            assert_eq!((p.cash, p.corners), was, "{at}");
            opened += 1;
            summary_of(&w, &id, 1).unwrap();
            crate::view_for(&w, &id).unwrap();
            if w.over(&id).is_some() {
                over += 1;
                assert!(w.front_page(&id, &[]).is_some(), "{at}");
                continue;
            }
            for _ in 0..30 {
                for _ in 0..12 {
                    let Some(card) = w.players[0].situation.clone() else {
                        break;
                    };
                    let done = (0..5).any(|c| w.choose(&id, &card, c).is_ok());
                    cards += u32::from(done);
                    if !done {
                        break;
                    }
                }
                weeks += u32::from(w.end_week(&id).is_ok());
                crate::view_for(&w, &id).unwrap();
            }
            serde_json::to_string(&w).unwrap();
        }
        println!(
            "{opened} saves opened, {over} finished, {cards} cards and {weeks} weeks played on"
        );
    }

    #[tokio::test]
    async fn a_finished_life_hangs_on_the_wall_and_stays_there_when_erased() {
        let s = saves();
        let me = "p-wall-test";
        begin(&s, me, "Rosa").await;
        assert_eq!(s.wall(me).await.unwrap(), Wall::default());
        finish(&s, me, "ghost").await;
        let wall = s.wall(me).await.unwrap();
        assert_eq!(endings_of(&wall), ["ghost"]);
        assert_eq!(wall.now.as_ref(), Some(&wall.pages[0].life));
        assert!(wall.owns("bus_ticket"));
        // Looked at again, or moved on, it is still one page.
        s.write(me, false, |_| Ok(())).await.unwrap();
        assert_eq!(s.wall(me).await.unwrap().pages.len(), 1);
        s.delete(me, 1).await.unwrap();
        begin(&s, me, "Deacon").await;
        let wall = s.wall(me).await.unwrap();
        assert_eq!(endings_of(&wall), ["ghost"]);
        assert_eq!((wall.now.as_deref(), wall.reached()), (None, 1));
    }

    #[tokio::test]
    async fn lives_that_ended_before_the_wall_are_pinned_too() {
        let store = Arc::new(Flaky::default());
        let s = Saves::new(store.clone());
        let me = "p-wall-old";
        begin(&s, me, "Rosa").await;
        // Written past `Saves`, as an older server would have.
        let mut w = store.load(me.into(), 1).await.unwrap().unwrap();
        w.players[0].life.ending = Some("pops_store".into());
        let summary = summary_of(&w, me, 1).unwrap();
        store.save(me.into(), summary, w).await.unwrap();
        let later = Saves::new(store.clone());
        // The page must be up before the life goes: when it cannot be, nothing goes.
        store.down.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(later.delete(me, 1).await.is_err());
        store
            .down
            .store(false, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(later.list(me).await.unwrap().len(), 1);
        later.delete(me, 1).await.unwrap();
        assert_eq!(endings_of(&later.wall(me).await.unwrap()), ["pops_store"]);
    }

    #[tokio::test]
    async fn a_guest_who_signs_in_keeps_the_wall() {
        let s = saves();
        let (guest, me) = ("p-wall-guest", "p-wall-account");
        begin(&s, me, "Rosa").await;
        finish(&s, me, "ghost").await;
        // One life finished and erased, one finished and kept.
        begin(&s, guest, "Lulu").await;
        finish(&s, guest, "upstate").await;
        s.delete(guest, 1).await.unwrap();
        begin(&s, guest, "Kim").await;
        finish(&s, guest, "long_table").await;
        assert!(s.adopt(guest, me).await.unwrap());
        let wall = s.wall(me).await.unwrap();
        assert_eq!(endings_of(&wall), ["ghost", "upstate", "long_table"]);
        assert!(s.wall(guest).await.unwrap().pages.is_empty());
        // Nothing but a wall to bring.
        begin(&s, "p-wall-late", "Sol").await;
        finish(&s, "p-wall-late", "dynasty").await;
        s.delete("p-wall-late", 1).await.unwrap();
        assert!(s.adopt("p-wall-late", me).await.unwrap());
        assert_eq!(s.wall(me).await.unwrap().reached(), 4);
    }

    #[tokio::test]
    async fn a_failed_save_leaves_the_life_where_it_was() {
        let store = Arc::new(Flaky::default());
        let s = Saves::new(store.clone());
        let me = "p-saves-flaky";
        begin(&s, me, "Rosa").await;
        store.down.store(true, std::sync::atomic::Ordering::Relaxed);
        let moved = s
            .write(me, false, |w| {
                w.tick += 24;
                Ok(())
            })
            .await;
        assert!(moved.is_err());
        assert_eq!(s.read(me, |w| w.tick).await.unwrap(), Some(0));
    }

    #[tokio::test]
    async fn a_guest_loses_nothing_when_the_move_fails() {
        let store = Arc::new(Flaky::default());
        let s = Saves::new(store.clone());
        begin(&s, "p-guest-flaky", "Rosa").await;
        store.down.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(s.adopt("p-guest-flaky", "p-account-flaky").await.is_err());
        store
            .down
            .store(false, std::sync::atomic::Ordering::Relaxed);
        assert!(s.list("p-account-flaky").await.unwrap().is_empty());
        // The life goes on as a guest, and the next try moves it.
        assert!(s.write("p-guest-flaky", false, |_| Ok(())).await.is_ok());
        assert!(s.adopt("p-guest-flaky", "p-account-flaky").await.unwrap());
        assert_eq!(s.list("p-account-flaky").await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn an_erased_life_stays_erased_with_a_move_in_flight() {
        let s = saves();
        let me = "p-saves-erase";
        begin(&s, me, "Rosa").await;
        let stale = s.live(me, 1).await.unwrap().unwrap();
        s.delete(me, 1).await.unwrap();
        assert!(stale.lock().await.erased);
        assert!(s.write(me, false, |_| Ok(())).await.is_err());
        assert!(s.list(me).await.unwrap().is_empty());
    }
}
