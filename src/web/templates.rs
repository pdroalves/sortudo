use askama::Template;
use serde::{Deserialize, Serialize};

use crate::db::StatisticsSummary;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatestResultView {
    pub contest_id: i64,
    pub draw_date: String,
    pub numbers: Vec<String>,  // Formatted with leading zeros
    pub prize_6_hits: String,
    pub winners_6_hits: i64,
    pub accumulated: bool,
    pub next_prize_estimate: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultView {
    pub contest_id: i64,
    pub draw_date: String,
    pub numbers: Vec<String>,  // Formatted with leading zeros
    pub prize_6_hits: String,
    pub winners_6_hits: i64,
    pub accumulated: bool,
}

/// Format a number with leading zero if needed
pub fn format_number(n: u8) -> String {
    format!("{:02}", n)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NumberDisplay {
    pub number: String,  // Formatted with leading zeros
    pub matched: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketCheckView {
    pub contest_id: i64,
    pub draw_date: String,
    pub winning_numbers_display: Vec<NumberDisplay>,
    pub ticket_numbers_display: Vec<NumberDisplay>,
    pub match_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeatmapItem {
    pub number: String,  // Formatted with leading zeros
    pub count: i64,
    pub intensity: f64,
    pub intensity_pct: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairItem {
    pub num1: String,  // Formatted with leading zeros
    pub num2: String,  // Formatted with leading zeros
    pub count: i64,
}

#[derive(Template)]
#[template(path = "game_selection.html")]
pub struct GameSelectionTemplate {}

impl GameSelectionTemplate {
    pub fn render(&self) -> String {
        Template::render(self).unwrap_or_else(|e| format!("Template error: {}", e))
    }
}

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate {
    pub game_type: String,
    pub is_loading: bool,
    pub latest_result: Option<LatestResultView>,
    pub next_draw_date: String,
    pub days_until_draw: i64,
}

impl IndexTemplate {
    pub fn render(&self) -> String {
        Template::render(self).unwrap_or_else(|e| format!("Template error: {}", e))
    }
}

#[derive(Template)]
#[template(path = "history.html")]
pub struct HistoryTemplate {
    pub game_type: String,
    pub results: Vec<ResultView>,
    pub current_page: i64,
    pub total_pages: i64,
    pub total_results: i64,
    pub search_query: String,
}

impl HistoryTemplate {
    pub fn render(&self) -> String {
        Template::render(self).unwrap_or_else(|e| format!("Template error: {}", e))
    }
}

#[derive(Template)]
#[template(path = "statistics.html")]
pub struct StatisticsTemplate {
    pub game_type: String,
    pub max_number: u8,
    pub summary: Option<StatisticsSummary>,
    pub heatmap: Vec<HeatmapItem>,
    pub top_pairs: Vec<PairItem>,
}

impl StatisticsTemplate {
    pub fn render(&self) -> String {
        Template::render(self).unwrap_or_else(|e| format!("Template error: {}", e))
    }
}

#[derive(Template)]
#[template(path = "ticket.html")]
pub struct TicketTemplate {
    pub game_type: String,
    pub min_number: u8,
    pub max_number: u8,
    pub min_ticket_numbers: usize,
    pub max_ticket_numbers: usize,
    pub latest_contest: Option<i64>,
    pub check_result: Option<TicketCheckView>,
    pub error: Option<String>,
}

impl TicketTemplate {
    pub fn render(&self) -> String {
        Template::render(self).unwrap_or_else(|e| format!("Template error: {}", e))
    }
}

#[derive(Template)]
#[template(path = "contest_detail.html")]
pub struct ContestDetailTemplate {
    pub result: Option<ResultView>,
}

impl ContestDetailTemplate {
    pub fn render(&self) -> String {
        Template::render(self).unwrap_or_else(|e| format!("Template error: {}", e))
    }
}
