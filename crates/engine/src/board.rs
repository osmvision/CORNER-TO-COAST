use serde::{Deserialize, Serialize};

use crate::player::Player;
use crate::world::{Text, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Board {
    Rep,
    Cash,
    Corners,
}

impl Board {
    pub const ALL: [Board; 3] = [Board::Rep, Board::Cash, Board::Corners];

    pub fn parse(s: &str) -> Option<Board> {
        Board::ALL.into_iter().find(|b| format!("{b:?}") == s)
    }

    fn score(self, p: &Player) -> i64 {
        match self {
            Board::Rep => p.rep as i64,
            Board::Cash => p.cash,
            Board::Corners => p.corners as i64,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rank {
    pub place: u32,
    pub name: String,
    pub nickname: String,
    pub city: String,
    pub title: Text,
    pub value: i64,
    pub you: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Leaderboard {
    pub board: Board,
    pub city: Option<String>,
    pub total: u32,
    pub top: Vec<Rank>,
    pub you: Option<Rank>,
    /// How far the viewer is behind the next player above them.
    pub gap: Option<i64>,
}

impl World {
    /// Player ids never leave the server: rows carry names, and `viewer` only marks its own row.
    pub fn leaderboard(
        &self,
        board: Board,
        city: Option<&str>,
        viewer: Option<&str>,
        limit: usize,
    ) -> Leaderboard {
        let mut field: Vec<&Player> = self
            .players
            .iter()
            .filter(|p| city.is_none_or(|c| p.city == c))
            .collect();
        field.sort_by(|a, b| {
            board
                .score(b)
                .cmp(&board.score(a))
                .then(a.joined.cmp(&b.joined))
                .then(a.name.cmp(&b.name))
        });
        let mut ranks: Vec<Rank> = Vec::with_capacity(field.len());
        for (i, p) in field.iter().enumerate() {
            let value = board.score(p);
            let place = match ranks.last() {
                Some(r) if r.value == value => r.place,
                _ => i as u32 + 1,
            };
            ranks.push(Rank {
                place,
                name: p.name.clone(),
                nickname: p.nickname.clone(),
                city: p.city.clone(),
                title: p.says(&p.title().name),
                value,
                you: viewer == Some(p.id.as_str()),
            });
        }
        let mine = ranks.iter().position(|r| r.you);
        let gap = mine.and_then(|i| {
            ranks[..i]
                .iter()
                .rev()
                .find(|r| r.value > ranks[i].value)
                .map(|r| r.value - ranks[i].value)
        });
        Leaderboard {
            board,
            city: city.map(String::from),
            total: ranks.len() as u32,
            you: mine.map(|i| ranks[i].clone()),
            top: ranks.into_iter().take(limit).collect(),
            gap,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        let mut w = crate::starting_world(4).unwrap();
        for (id, name, city, rep, cash) in [
            ("player-aaaa-0001", "Ana", "philly", 300, 50),
            ("player-bbbb-0002", "Bo", "nyc", 120, 900),
            ("player-cccc-0003", "Cy", "philly", 300, 10),
            ("player-dddd-0004", "Di", "philly", 40, 400),
        ] {
            w.join(id, name, "", city).unwrap();
            let p = w.players.last_mut().unwrap();
            p.rep = rep;
            p.cash = cash;
        }
        w
    }

    #[test]
    fn ranks_share_places_on_ties() {
        let w = world();
        let b = w.leaderboard(Board::Rep, None, None, 10);
        let rows: Vec<(u32, &str)> = b.top.iter().map(|r| (r.place, r.name.as_str())).collect();
        assert_eq!(rows, [(1, "Ana"), (1, "Cy"), (3, "Bo"), (4, "Di")]);
        assert_eq!(b.total, 4);
        assert!(b.you.is_none() && b.gap.is_none());
    }

    #[test]
    fn city_boards_and_your_own_row() {
        let w = world();
        let b = w.leaderboard(Board::Cash, Some("philly"), Some("player-cccc-0003"), 2);
        assert_eq!(b.total, 3);
        assert_eq!(b.top.len(), 2);
        assert_eq!(b.top[0].name, "Di");
        let you = b.you.unwrap();
        assert_eq!((you.place, you.value, you.you), (3, 10, true));
        assert_eq!(b.gap, Some(40));
        assert_eq!(Board::parse("Corners"), Some(Board::Corners));
    }

    #[test]
    fn ids_stay_on_the_server() {
        let w = world();
        let b = w.leaderboard(Board::Rep, None, Some("player-aaaa-0001"), 10);
        assert!(!ron::to_string(&b).unwrap().contains("player-"));
    }
}
