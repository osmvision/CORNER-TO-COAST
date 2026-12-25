use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::player::{Player, Tone, tx};
use crate::progress::{EventKind, Perk};
use crate::world::Text;

const PAGE_REP: u32 = 25;
const BOOK_REP: u32 = 250;

/// Pages that belong together; holding all of them grants the perk for good.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BookSet {
    pub name: Text,
    pub perk: Perk,
    pub bonus: Text,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub number: u8,
    pub set: u8,
    pub title: Text,
    pub teaser: Text,
}

#[derive(Deserialize)]
struct Book {
    sets: Vec<BookSet>,
    pages: Vec<Page>,
}

fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| {
        ron::from_str(include_str!("../../../data/book.ron")).expect("data/book.ron is valid")
    })
}

pub fn book_sets() -> &'static [BookSet] {
    &book().sets
}

pub fn pages() -> &'static [Page] {
    &book().pages
}

pub fn page(number: u8) -> Option<&'static Page> {
    pages().iter().find(|p| p.number == number)
}

impl Player {
    pub fn has_set(&self, set: u8) -> bool {
        pages()
            .iter()
            .filter(|p| p.set == set)
            .all(|p| self.pages.contains(&p.number))
    }

    /// A page found by chance, once the player has heard of the Book.
    pub(crate) fn chance_page(&mut self, tick: u64, permille: u32) -> bool {
        self.knows_the_book() && self.roll_page(tick, permille)
    }

    /// A roll for a missing page. Every miss makes the next roll a little likelier.
    pub(crate) fn roll_page(&mut self, tick: u64, permille: u32) -> bool {
        let missing: Vec<u8> = pages()
            .iter()
            .map(|p| p.number)
            .filter(|n| !self.pages.contains(n))
            .collect();
        if missing.is_empty() {
            return false;
        }
        let chance = permille + 5 * self.page_misses + 10 * self.perks(Perk::SharpEye);
        let mut rng = self.luck();
        if rng.range(1, 1000) as u32 > chance {
            self.page_misses += 1;
            return false;
        }
        self.page_misses = 0;
        let number = missing[rng.range(0, missing.len() as i64 - 1) as usize];
        self.add_page(tick, number);
        true
    }

    fn add_page(&mut self, tick: u64, number: u8) {
        let p = page(number).expect("only listed pages drop");
        self.pages.push(number);
        self.pages.sort_unstable();
        self.note(
            tick,
            tx(
                format!(
                    "Black Book, page {number}: {}. \"{}\"",
                    p.title.en, p.teaser.en
                ),
                format!(
                    "Carnet noir, page {number} : {}. « {} »",
                    p.title.fr, p.teaser.fr
                ),
            ),
            Tone::Good,
        );
        self.event(
            tick,
            EventKind::PageFound {
                page: number,
                title: p.title.clone(),
                teaser: p.teaser.clone(),
            },
        );
        if self.has_set(p.set) {
            let set = &book_sets()[p.set as usize];
            self.note(
                tick,
                tx(
                    format!("You hold all of {}. {}", set.name.en, set.bonus.en),
                    format!("Tu as réuni {} au complet. {}", set.name.fr, set.bonus.fr),
                ),
                Tone::Good,
            );
            self.event(
                tick,
                EventKind::SetComplete {
                    set: p.set,
                    name: set.name.clone(),
                    bonus: set.bonus.clone(),
                },
            );
        }
        if self.pages.len() == pages().len() {
            self.note(
                tick,
                tx(
                    "The whole Black Book, in your hands. Nobody has ever held all of it.",
                    "Le Carnet noir tout entier, entre tes mains. Personne ne l'avait jamais réuni.",
                ),
                Tone::Good,
            );
            self.event(tick, EventKind::BookComplete { rep: BOOK_REP });
            self.gain_rep(tick, BOOK_REP);
        }
        self.gain_rep(tick, PAGE_REP);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::street_player;

    #[test]
    fn twelve_pages_in_four_sets() {
        let numbers: Vec<u8> = pages().iter().map(|p| p.number).collect();
        assert_eq!(numbers, (1..=12).collect::<Vec<u8>>());
        assert_eq!(book_sets().len(), 4);
        for (i, s) in book_sets().iter().enumerate() {
            assert!(!s.name.fr.is_empty() && !s.bonus.fr.is_empty());
            assert_eq!(pages().iter().filter(|p| p.set as usize == i).count(), 3);
        }
        assert!(
            pages()
                .iter()
                .all(|p| !p.teaser.fr.is_empty() && !p.title.fr.is_empty())
        );
    }

    #[test]
    fn page_drops_are_deterministic_and_never_repeat() {
        let mut a = street_player();
        let mut b = street_player();
        for tick in 0..400 {
            assert_eq!(a.roll_page(tick, 20), b.roll_page(tick, 20));
        }
        assert_eq!(a.pages, b.pages);
        assert!(!a.pages.is_empty());
        let mut unique = a.pages.clone();
        unique.dedup();
        assert_eq!(unique, a.pages);
    }

    #[test]
    fn misses_make_the_next_page_likelier() {
        let mut p = street_player();
        while p.roll_page(0, 0) {}
        assert_eq!(p.page_misses, 1);
        for _ in 0..500 {
            if p.roll_page(0, 0) {
                break;
            }
        }
        assert_eq!(p.pages.len(), 1);
        assert_eq!(p.page_misses, 0);
    }

    #[test]
    fn sets_and_the_whole_book_pay_off() {
        let mut p = street_player();
        while p.roll_page(0, 1000) {}
        assert_eq!(p.pages.len(), 12);
        assert!(!p.roll_page(0, 1000));
        assert!((0..4).all(|s| p.has_set(s)));
        let mut bare = p.clone();
        bare.pages.clear();
        assert_eq!(p.hustle_max(), bare.hustle_max() + 1);
        assert_eq!(p.take_bonus(), bare.take_bonus() + 10);
        assert_eq!(p.raid_floor(), bare.raid_floor() + 5);
        let said = |s: &str| p.ledger.iter().filter(|e| e.text.en.starts_with(s)).count();
        assert_eq!(said("You hold all of"), 4);
        assert_eq!(said("The whole Black Book"), 1);
        assert!(matches!(
            p.events
                .iter()
                .rev()
                .find(|e| !matches!(e.kind, EventKind::LevelUp { .. }))
                .unwrap()
                .kind,
            EventKind::BookComplete { .. }
        ));
        assert!(p.rep >= 12 * PAGE_REP + BOOK_REP);
    }

    #[test]
    fn the_laundromat_floor_holds_a_page() {
        let mut p = street_player();
        p.situation = Some("book".into());
        p.choose(0, 0, "book", 0, None).unwrap();
        for t in 1..=12 {
            p.tick(t, &mut crate::rng::Rng::for_tick(1, t));
        }
        assert_eq!(p.pages.len(), 1);
    }
}
