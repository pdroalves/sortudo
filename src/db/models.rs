use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "TEXT", rename_all = "lowercase")]
pub enum GameType {
    Megasena,
    Lotofacil,
}

impl GameType {
    pub fn as_str(&self) -> &'static str {
        match self {
            GameType::Megasena => "megasena",
            GameType::Lotofacil => "lotofacil",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "megasena" => Some(GameType::Megasena),
            "lotofacil" => Some(GameType::Lotofacil),
            _ => None,
        }
    }

    pub fn min_number(&self) -> u8 {
        1
    }

    pub fn max_number(&self) -> u8 {
        match self {
            GameType::Megasena => 60,
            GameType::Lotofacil => 25,
        }
    }

    pub fn numbers_per_draw(&self) -> usize {
        match self {
            GameType::Megasena => 6,
            GameType::Lotofacil => 15,
        }
    }

    pub fn min_ticket_numbers(&self) -> usize {
        match self {
            GameType::Megasena => 6,
            GameType::Lotofacil => 15,
        }
    }

    pub fn max_ticket_numbers(&self) -> usize {
        match self {
            GameType::Megasena => 15,
            GameType::Lotofacil => 20,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct LotteryResult {
    pub contest_id: i64,
    pub game_type: String, // Stored as "megasena" or "lotofacil"
    pub draw_date: NaiveDate,
    pub numbers: String, // JSON array stored as string
    pub prize_6_hits: Option<f64>,
    pub prize_5_hits: Option<f64>,
    pub prize_4_hits: Option<f64>,
    pub winners_6_hits: Option<i64>,
    pub next_draw_date: Option<NaiveDate>,
    pub next_prize_estimate: Option<f64>,
    pub accumulated: bool,
}

impl LotteryResult {
    pub fn get_game_type(&self) -> GameType {
        GameType::from_str(&self.game_type).unwrap_or(GameType::Megasena)
    }

    pub fn get_numbers(&self) -> Vec<u8> {
        serde_json::from_str(&self.numbers).unwrap_or_default()
    }

    pub fn set_numbers(&mut self, numbers: Vec<u8>) {
        self.numbers = serde_json::to_string(&numbers).unwrap_or_else(|_| "[]".to_string());
    }
}

// Keep MegasenaResult for backward compatibility during migration
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MegasenaResult {
    pub contest_id: i64,
    pub draw_date: NaiveDate,
    pub numbers: String, // JSON array stored as string
    pub prize_6_hits: Option<f64>,
    pub prize_5_hits: Option<f64>,
    pub prize_4_hits: Option<f64>,
    pub winners_6_hits: Option<i64>,
    pub next_draw_date: Option<NaiveDate>,
    pub next_prize_estimate: Option<f64>,
    pub accumulated: bool,
}

impl MegasenaResult {
    pub fn get_numbers(&self) -> Vec<u8> {
        serde_json::from_str(&self.numbers).unwrap_or_default()
    }

    pub fn set_numbers(&mut self, numbers: Vec<u8>) {
        self.numbers = serde_json::to_string(&numbers).unwrap_or_else(|_| "[]".to_string());
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct NumberStatistic {
    pub number: i64,
    pub game_type: String, // Stored as "megasena" or "lotofacil"
    pub total_appearances: i64,
    pub last_appearance_contest: Option<i64>,
    pub last_appearance_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NumberFrequency {
    pub number: u8,
    pub count: i64,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColdNumber {
    pub number: u8,
    pub contests_since_last: i64,
    pub last_contest: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatisticsSummary {
    pub total_contests: i64,
    pub most_frequent: Vec<NumberFrequency>,
    pub least_frequent: Vec<NumberFrequency>,
    pub coldest_numbers: Vec<ColdNumber>,
    pub hottest_numbers: Vec<NumberFrequency>,
    pub even_odd_ratio: (f64, f64),
    pub high_low_ratio: (f64, f64),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketCheckResult {
    pub contest_id: i64,
    pub draw_date: NaiveDate,
    pub winning_numbers: Vec<u8>,
    pub ticket_numbers: Vec<u8>,
    pub matched_numbers: Vec<u8>,
    pub match_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SavedTicket {
    pub id: i64,
    pub game_type: String, // Stored as "megasena" or "lotofacil"
    pub contest_id: i64,
    pub numbers: String, // JSON array stored as string
    pub created_at: NaiveDateTime,
    pub checked_at: Option<NaiveDateTime>,
    pub match_count: Option<i64>,
}

impl SavedTicket {
    pub fn get_game_type(&self) -> GameType {
        GameType::from_str(&self.game_type).unwrap_or(GameType::Megasena)
    }

    pub fn get_numbers(&self) -> Vec<u8> {
        serde_json::from_str(&self.numbers).unwrap_or_default()
    }

    pub fn set_numbers(&mut self, numbers: Vec<u8>) {
        self.numbers = serde_json::to_string(&numbers).unwrap_or_else(|_| "[]".to_string());
    }
}

