use axum::{
    extract::{Form, Json, Multipart, Path, Query, State},
    response::{Html, IntoResponse},
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::db::{GameType, Repository};
use crate::lottery::{
    check_ticket_numbers, days_until_draw, format_date_brazilian, format_prize, get_next_draw_date,
    StatisticsCalculator,
};
use crate::ocr::TicketReader;

use super::templates::{*, format_number};

fn get_game_type_from_query(game: Option<String>) -> GameType {
    game.and_then(|g| GameType::from_str(&g))
        .unwrap_or(GameType::Megasena)
}

pub struct AppState {
    pub repo: Arc<Repository>,
}

impl AppState {
    pub fn new(repo: Arc<Repository>) -> Self {
        Self { repo }
    }
}

#[derive(Deserialize)]
pub struct IndexParams {
    pub game: Option<String>,
}

// Dashboard handler
pub async fn index(
    State(state): State<Arc<AppState>>,
    Query(params): Query<IndexParams>,
) -> impl IntoResponse {
    // If no game is selected, show game selection page
    if params.game.is_none() {
        let template = GameSelectionTemplate {};
        return Html(template.render());
    }

    let game_type = get_game_type_from_query(params.game);
    let latest = state.repo.get_latest_result(game_type).await.ok().flatten();
    
    // Check if data is still loading (old data from initial backfill)
    let is_loading = if let Some(ref result) = latest {
        use chrono::Local;
        // If the latest result is more than 1 year old, it's likely still loading
        let one_year_ago = Local::now().date_naive() - chrono::Duration::days(365);
        result.draw_date < one_year_ago
    } else {
        true // No data means loading
    };
    
    let next_draw = get_next_draw_date(game_type);
    let days_until = days_until_draw(game_type);

    let template = IndexTemplate {
        game_type: game_type.as_str().to_string(),
        is_loading,
        latest_result: latest.map(|r| LatestResultView {
            contest_id: r.contest_id,
            draw_date: format_date_brazilian(r.draw_date),
            numbers: r.get_numbers().into_iter().map(format_number).collect(),
            prize_6_hits: r.prize_6_hits.map(format_prize).unwrap_or_default(),
            winners_6_hits: r.winners_6_hits.unwrap_or(0),
            accumulated: r.accumulated,
            next_prize_estimate: r
                .next_prize_estimate
                .map(format_prize)
                .unwrap_or_else(|| "A definir".to_string()),
        }),
        next_draw_date: format_date_brazilian(next_draw),
        days_until_draw: days_until,
    };

    Html(template.render())
}

#[derive(Deserialize)]
pub struct PaginationParams {
    pub page: Option<i64>,
    pub search: Option<String>,
    pub game: Option<String>,
}

// History handler
pub async fn history(
    State(state): State<Arc<AppState>>,
    Query(params): Query<PaginationParams>,
) -> impl IntoResponse {
    let game_type = get_game_type_from_query(params.game);
    let page = if params.search.is_some() { 1 } else { params.page.unwrap_or(1) };
    let per_page = 20;

    let (results, total) = if let Some(ref search) = params.search {
        let results = state
            .repo
            .search_results(game_type, search)
            .await
            .unwrap_or_default();
        let total = results.len() as i64;
        (results, total)
    } else {
        state
            .repo
            .get_results_paginated(game_type, page, per_page)
            .await
            .unwrap_or_default()
    };

    let total_pages = (total as f64 / per_page as f64).ceil() as i64;

    let result_views: Vec<ResultView> = results
        .into_iter()
        .map(|r| ResultView {
            contest_id: r.contest_id,
            draw_date: format_date_brazilian(r.draw_date),
            numbers: r.get_numbers().into_iter().map(format_number).collect(),
            prize_6_hits: r.prize_6_hits.map(format_prize).unwrap_or_default(),
            winners_6_hits: r.winners_6_hits.unwrap_or(0),
            accumulated: r.accumulated,
        })
        .collect();

    let template = HistoryTemplate {
        game_type: game_type.as_str().to_string(),
        results: result_views,
        current_page: page,
        total_pages,
        total_results: total,
        search_query: params.search.unwrap_or_default(),
    };

    Html(template.render())
}

#[derive(Deserialize)]
pub struct StatisticsParams {
    pub game: Option<String>,
}

// Statistics handler
pub async fn statistics(
    State(state): State<Arc<AppState>>,
    Query(params): Query<StatisticsParams>,
) -> impl IntoResponse {
    let game_type = get_game_type_from_query(params.game);
    let calculator = StatisticsCalculator::new(&state.repo, game_type);
    let summary = calculator.get_full_summary().await.ok();
    let raw_heatmap = calculator.get_number_heatmap().await.unwrap_or_default();
    let raw_pairs = calculator.get_consecutive_pairs().await.unwrap_or_default();

    // Calculate max for intensity
    let max_count = raw_heatmap.iter().map(|(_, c)| *c).max().unwrap_or(1);

    // Convert heatmap to HeatmapItem
    let heatmap: Vec<HeatmapItem> = raw_heatmap
        .into_iter()
        .map(|(num, count)| {
            let intensity_pct = (count as f64 / max_count as f64 * 100.0) as i64;
            let intensity = intensity_pct as f64 / 100.0 * 0.8 + 0.2;
            HeatmapItem {
                number: format_number(num),
                count,
                intensity,
                intensity_pct,
            }
        })
        .collect();

    // Convert pairs to PairItem
    let top_pairs: Vec<PairItem> = raw_pairs
        .into_iter()
        .map(|((n1, n2), count)| PairItem {
            num1: format_number(n1),
            num2: format_number(n2),
            count,
        })
        .collect();

    let template = StatisticsTemplate {
        game_type: game_type.as_str().to_string(),
        max_number: game_type.max_number(),
        summary,
        heatmap,
        top_pairs,
    };

    Html(template.render())
}

#[derive(Deserialize)]
pub struct TicketParams {
    pub game: Option<String>,
}

// Ticket checker page
pub async fn ticket_page(
    State(state): State<Arc<AppState>>,
    Query(params): Query<TicketParams>,
) -> impl IntoResponse {
    let game_type = get_game_type_from_query(params.game);
    let latest = state.repo.get_latest_result(game_type).await.ok().flatten();

    let template = TicketTemplate {
        game_type: game_type.as_str().to_string(),
        min_number: game_type.min_number(),
        max_number: game_type.max_number(),
        min_ticket_numbers: game_type.min_ticket_numbers(),
        max_ticket_numbers: game_type.max_ticket_numbers(),
        latest_contest: latest.map(|r| r.contest_id),
        check_result: None,
        error: None,
    };

    Html(template.render())
}

// Ticket check handler (POST)
pub async fn check_ticket(
    State(state): State<Arc<AppState>>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut image_data: Option<Vec<u8>> = None;
    let mut game_type_str: Option<String> = None;

    while let Some(field) = multipart.next_field().await.ok().flatten() {
        let name = field.name().unwrap_or("").to_string();

        if name == "ticket_image" {
            if let Ok(data) = field.bytes().await {
                if !data.is_empty() {
                    image_data = Some(data.to_vec());
                }
            }
        } else if name == "game_type" {
            if let Ok(text) = field.text().await {
                game_type_str = Some(text);
            }
        }
    }

    let game_type = game_type_str
        .and_then(|g| GameType::from_str(&g))
        .unwrap_or(GameType::Megasena);
    let latest = state.repo.get_latest_result(game_type).await.ok().flatten();

    let (check_result, error) = match image_data {
        Some(data) => {
            let mut reader = match TicketReader::new() {
                Ok(r) => r,
                Err(e) => {
                    return Html(
                        TicketTemplate {
                            game_type: game_type.as_str().to_string(),
                            min_number: game_type.min_number(),
                            max_number: game_type.max_number(),
                            min_ticket_numbers: game_type.min_ticket_numbers(),
                            max_ticket_numbers: game_type.max_ticket_numbers(),
                            latest_contest: latest.map(|r| r.contest_id),
                            check_result: None,
                            error: Some(format!("Failed to initialize OCR: {}", e)),
                        }
                        .render(),
                    );
                }
            };

            match reader.read_from_bytes_for_game(&data, game_type.max_number(), game_type.max_ticket_numbers()) {
                Ok(ticket_data) => {
                    let ticket_numbers = ticket_data.numbers;
                    let contest_id = ticket_data.contest_id;

                    if ticket_numbers.is_empty() {
                        return Html(
                            TicketTemplate {
                                game_type: game_type.as_str().to_string(),
                                min_number: game_type.min_number(),
                                max_number: game_type.max_number(),
                                min_ticket_numbers: game_type.min_ticket_numbers(),
                                max_ticket_numbers: game_type.max_ticket_numbers(),
                                latest_contest: latest.map(|r| r.contest_id),
                                check_result: None,
                                error: Some("Não foi possível extrair números do bilhete. Por favor, verifique se a imagem está clara e tente novamente.".to_string()),
                            }
                            .render(),
                        );
                    }

                    // If contest number was extracted, use it; otherwise try latest contest
                    let contest_to_check = match contest_id {
                        Some(cid) => cid,
                        None => {
                            if let Some(ref latest_result) = latest {
                                latest_result.contest_id
                            } else {
                                return Html(
                                    TicketTemplate {
                                        game_type: game_type.as_str().to_string(),
                                        min_number: game_type.min_number(),
                                        max_number: game_type.max_number(),
                                        min_ticket_numbers: game_type.min_ticket_numbers(),
                                        max_ticket_numbers: game_type.max_ticket_numbers(),
                                        latest_contest: None,
                                        check_result: None,
                                        error: Some("Não foi possível identificar o número do concurso no bilhete. Por favor, use a opção de digitar números manualmente.".to_string()),
                                    }
                                    .render(),
                                );
                            }
                        }
                    };

                    match state.repo.get_result_by_contest(game_type, contest_to_check).await {
                        Ok(Some(result)) => {
                            let winning_numbers = result.get_numbers();
                            let matched = check_ticket_numbers(&winning_numbers, &ticket_numbers);
                            let match_count = matched.len();

                            // Create display arrays with match info
                            let winning_numbers_display: Vec<NumberDisplay> = winning_numbers
                                .iter()
                                .map(|&num| NumberDisplay {
                                    number: format_number(num),
                                    matched: matched.contains(&num),
                                })
                                .collect();

                            let ticket_numbers_display: Vec<NumberDisplay> = ticket_numbers
                                .iter()
                                .map(|&num| NumberDisplay {
                                    number: format_number(num),
                                    matched: matched.contains(&num),
                                })
                                .collect();

                            let check_view = TicketCheckView {
                                contest_id: result.contest_id,
                                draw_date: format_date_brazilian(result.draw_date),
                                winning_numbers_display,
                                ticket_numbers_display,
                                match_count,
                            };

                            (Some(check_view), None)
                        }
                        Ok(None) => {
                            let error_msg = if let Some(cid) = contest_id {
                                format!("Concurso {} não encontrado. O resultado ainda não está disponível.", cid)
                            } else {
                                "Concurso não encontrado.".to_string()
                            };
                            (None, Some(error_msg))
                        }
                        Err(e) => (None, Some(format!("Erro no banco de dados: {}", e))),
                    }
                }
                Err(e) => (None, Some(format!("Falha ao ler bilhete: {}", e))),
            }
        }
        None => (None, Some("Por favor, envie uma foto do bilhete".to_string())),
    };

    let template = TicketTemplate {
        game_type: game_type.as_str().to_string(),
        min_number: game_type.min_number(),
        max_number: game_type.max_number(),
        min_ticket_numbers: game_type.min_ticket_numbers(),
        max_ticket_numbers: game_type.max_ticket_numbers(),
        latest_contest: latest.map(|r| r.contest_id),
        check_result,
        error,
    };

    Html(template.render())
}

// Manual ticket check handler (POST)
#[derive(Deserialize)]
pub struct ManualTicketForm {
    pub game_type: String,
    pub contest_id: i64,
    #[serde(deserialize_with = "deserialize_numbers")]
    pub numbers: Vec<u8>,
}

fn deserialize_numbers<'de, D>(deserializer: D) -> Result<Vec<u8>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::Deserialize;
    let s = String::deserialize(deserializer)?;
    if s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(',')
        .map(|n| n.trim().parse::<u8>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(serde::de::Error::custom)
}

pub async fn check_ticket_manual(
    State(state): State<Arc<AppState>>,
    Form(form): Form<ManualTicketForm>,
) -> impl IntoResponse {
    let game_type = GameType::from_str(&form.game_type).unwrap_or(GameType::Megasena);
    let latest = state.repo.get_latest_result(game_type).await.ok().flatten();

    // Parse and validate numbers
    let min_num = game_type.min_number();
    let max_num = game_type.max_number();
    let min_ticket = game_type.min_ticket_numbers();
    let max_ticket = game_type.max_ticket_numbers();

    // Numbers are already parsed by deserializer, just validate
    let ticket_numbers: Result<Vec<u8>, String> = form
        .numbers
        .into_iter()
        .filter(|&n| n >= min_num && n <= max_num)
        .collect::<Vec<_>>()
        .into_iter()
        .try_fold(Vec::new(), |mut acc, num| {
            if acc.contains(&num) {
                Err(format!("Número duplicado: {}", num))
            } else {
                acc.push(num);
                Ok(acc)
            }
        });

    let ticket_numbers = match ticket_numbers {
        Ok(nums) => {
            if nums.len() < min_ticket {
                return Html(
                    TicketTemplate {
                        game_type: game_type.as_str().to_string(),
                        min_number: min_num,
                        max_number: max_num,
                        min_ticket_numbers: min_ticket,
                        max_ticket_numbers: max_ticket,
                        latest_contest: latest.map(|r| r.contest_id),
                        check_result: None,
                        error: Some(format!("Por favor, digite pelo menos {} números", min_ticket)),
                    }
                    .render(),
                );
            }
            if nums.len() > max_ticket {
                return Html(
                    TicketTemplate {
                        game_type: game_type.as_str().to_string(),
                        min_number: min_num,
                        max_number: max_num,
                        min_ticket_numbers: min_ticket,
                        max_ticket_numbers: max_ticket,
                        latest_contest: latest.map(|r| r.contest_id),
                        check_result: None,
                        error: Some(format!("Por favor, digite no máximo {} números", max_ticket)),
                    }
                    .render(),
                );
            }
            nums
        }
        Err(e) => {
            return Html(
                TicketTemplate {
                    game_type: game_type.as_str().to_string(),
                    min_number: min_num,
                    max_number: max_num,
                    min_ticket_numbers: min_ticket,
                    max_ticket_numbers: max_ticket,
                    latest_contest: latest.map(|r| r.contest_id),
                    check_result: None,
                    error: Some(e),
                }
                .render(),
            );
        }
    };

    // Check if contest exists (past) or is future
    match state.repo.get_result_by_contest(game_type, form.contest_id).await {
        Ok(Some(result)) => {
            // Past contest - check immediately
            let winning_numbers = result.get_numbers();
            let matched = check_ticket_numbers(&winning_numbers, &ticket_numbers);
            let match_count = matched.len();

            let winning_numbers_display: Vec<NumberDisplay> = winning_numbers
                .iter()
                .map(|&num| NumberDisplay {
                    number: format_number(num),
                    matched: matched.contains(&num),
                })
                .collect();

            let ticket_numbers_display: Vec<NumberDisplay> = ticket_numbers
                .iter()
                .map(|&num| NumberDisplay {
                    number: format_number(num),
                    matched: matched.contains(&num),
                })
                .collect();

            let check_view = TicketCheckView {
                contest_id: result.contest_id,
                draw_date: format_date_brazilian(result.draw_date),
                winning_numbers_display,
                ticket_numbers_display,
                match_count,
            };

            Html(
                TicketTemplate {
                    game_type: game_type.as_str().to_string(),
                    min_number: min_num,
                    max_number: max_num,
                    min_ticket_numbers: min_ticket,
                    max_ticket_numbers: max_ticket,
                    latest_contest: latest.map(|r| r.contest_id),
                    check_result: Some(check_view),
                    error: None,
                }
                .render(),
            )
        }
        Ok(None) => {
            // Future contest - save for later checking
            match state.repo.save_ticket(game_type, form.contest_id, ticket_numbers.clone()).await {
                Ok(_) => {
                    Html(
                        TicketTemplate {
                            game_type: game_type.as_str().to_string(),
                            min_number: min_num,
                            max_number: max_num,
                            min_ticket_numbers: min_ticket,
                            max_ticket_numbers: max_ticket,
                            latest_contest: latest.map(|r| r.contest_id),
                            check_result: None,
                            error: Some(format!(
                                "Concurso {} ainda não foi sorteado. Seus números foram salvos e serão conferidos automaticamente quando o resultado estiver disponível.",
                                form.contest_id
                            )),
                        }
                        .render(),
                    )
                }
                Err(e) => {
                    Html(
                        TicketTemplate {
                            game_type: game_type.as_str().to_string(),
                            min_number: min_num,
                            max_number: max_num,
                            min_ticket_numbers: min_ticket,
                            max_ticket_numbers: max_ticket,
                            latest_contest: latest.map(|r| r.contest_id),
                            check_result: None,
                            error: Some(format!("Erro ao salvar ticket: {}", e)),
                        }
                        .render(),
                    )
                }
            }
        }
        Err(e) => {
            Html(
                TicketTemplate {
                    game_type: game_type.as_str().to_string(),
                    min_number: min_num,
                    max_number: max_num,
                    min_ticket_numbers: min_ticket,
                    max_ticket_numbers: max_ticket,
                    latest_contest: latest.map(|r| r.contest_id),
                    check_result: None,
                    error: Some(format!("Erro no banco de dados: {}", e)),
                }
                .render(),
            )
        }
    }
}

// API endpoint for getting a specific contest
pub async fn get_contest(
    State(state): State<Arc<AppState>>,
    Path((game_str, contest_id)): Path<(String, i64)>,
) -> impl IntoResponse {
    let game_type = GameType::from_str(&game_str).unwrap_or(GameType::Megasena);
    match state.repo.get_result_by_contest(game_type, contest_id).await {
        Ok(Some(result)) => {
            let view = ResultView {
                contest_id: result.contest_id,
                draw_date: format_date_brazilian(result.draw_date),
                numbers: result.get_numbers().into_iter().map(format_number).collect(),
                prize_6_hits: result.prize_6_hits.map(format_prize).unwrap_or_default(),
                winners_6_hits: result.winners_6_hits.unwrap_or(0),
                accumulated: result.accumulated,
            };
            Html(ContestDetailTemplate { result: Some(view) }.render())
        }
        _ => Html(ContestDetailTemplate { result: None }.render()),
    }
}

// ─── JSON API ───────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct ApiLatestResponse {
    pub game_type: String,
    pub is_loading: bool,
    pub latest_result: Option<LatestResultView>,
    pub next_draw_date: String,
    pub days_until_draw: i64,
}

pub async fn api_latest(
    State(state): State<Arc<AppState>>,
    Path(game_str): Path<String>,
) -> impl IntoResponse {
    let game_type = GameType::from_str(&game_str).unwrap_or(GameType::Megasena);
    let latest = state.repo.get_latest_result(game_type).await.ok().flatten();

    let is_loading = if let Some(ref result) = latest {
        use chrono::Local;
        let one_year_ago = Local::now().date_naive() - chrono::Duration::days(365);
        result.draw_date < one_year_ago
    } else {
        true
    };

    let next_draw = get_next_draw_date(game_type);
    let days_until = days_until_draw(game_type);

    Json(ApiLatestResponse {
        game_type: game_type.as_str().to_string(),
        is_loading,
        latest_result: latest.map(|r| LatestResultView {
            contest_id: r.contest_id,
            draw_date: format_date_brazilian(r.draw_date),
            numbers: r.get_numbers().into_iter().map(format_number).collect(),
            prize_6_hits: r.prize_6_hits.map(format_prize).unwrap_or_default(),
            winners_6_hits: r.winners_6_hits.unwrap_or(0),
            accumulated: r.accumulated,
            next_prize_estimate: r
                .next_prize_estimate
                .map(format_prize)
                .unwrap_or_else(|| "A definir".to_string()),
        }),
        next_draw_date: format_date_brazilian(next_draw),
        days_until_draw: days_until,
    })
}

#[derive(Serialize)]
pub struct ApiHistoryResponse {
    pub game_type: String,
    pub results: Vec<ResultView>,
    pub current_page: i64,
    pub total_pages: i64,
    pub total_results: i64,
}

pub async fn api_history(
    State(state): State<Arc<AppState>>,
    Path(game_str): Path<String>,
    Query(params): Query<PaginationParams>,
) -> impl IntoResponse {
    let game_type = GameType::from_str(&game_str).unwrap_or(GameType::Megasena);
    let page = if params.search.is_some() { 1 } else { params.page.unwrap_or(1) };
    let per_page = 20;

    let (results, total) = if let Some(ref search) = params.search {
        let results = state.repo.search_results(game_type, search).await.unwrap_or_default();
        let total = results.len() as i64;
        (results, total)
    } else {
        state.repo.get_results_paginated(game_type, page, per_page).await.unwrap_or_default()
    };

    let total_pages = (total as f64 / per_page as f64).ceil() as i64;

    let result_views: Vec<ResultView> = results
        .into_iter()
        .map(|r| ResultView {
            contest_id: r.contest_id,
            draw_date: format_date_brazilian(r.draw_date),
            numbers: r.get_numbers().into_iter().map(format_number).collect(),
            prize_6_hits: r.prize_6_hits.map(format_prize).unwrap_or_default(),
            winners_6_hits: r.winners_6_hits.unwrap_or(0),
            accumulated: r.accumulated,
        })
        .collect();

    Json(ApiHistoryResponse {
        game_type: game_type.as_str().to_string(),
        results: result_views,
        current_page: page,
        total_pages,
        total_results: total,
    })
}

#[derive(Serialize)]
pub struct ApiStatsResponse {
    pub game_type: String,
    pub max_number: u8,
    pub summary: Option<crate::db::StatisticsSummary>,
    pub heatmap: Vec<HeatmapItem>,
    pub top_pairs: Vec<PairItem>,
}

pub async fn api_stats(
    State(state): State<Arc<AppState>>,
    Path(game_str): Path<String>,
) -> impl IntoResponse {
    let game_type = GameType::from_str(&game_str).unwrap_or(GameType::Megasena);
    let calculator = StatisticsCalculator::new(&state.repo, game_type);
    let summary = calculator.get_full_summary().await.ok();
    let raw_heatmap = calculator.get_number_heatmap().await.unwrap_or_default();
    let raw_pairs = calculator.get_consecutive_pairs().await.unwrap_or_default();

    let max_count = raw_heatmap.iter().map(|(_, c)| *c).max().unwrap_or(1);

    let heatmap: Vec<HeatmapItem> = raw_heatmap
        .into_iter()
        .map(|(num, count)| {
            let intensity_pct = (count as f64 / max_count as f64 * 100.0) as i64;
            let intensity = intensity_pct as f64 / 100.0 * 0.8 + 0.2;
            HeatmapItem {
                number: format_number(num),
                count,
                intensity,
                intensity_pct,
            }
        })
        .collect();

    let top_pairs: Vec<PairItem> = raw_pairs
        .into_iter()
        .map(|((n1, n2), count)| PairItem {
            num1: format_number(n1),
            num2: format_number(n2),
            count,
        })
        .collect();

    Json(ApiStatsResponse {
        game_type: game_type.as_str().to_string(),
        max_number: game_type.max_number(),
        summary,
        heatmap,
        top_pairs,
    })
}

#[derive(Deserialize)]
pub struct ApiCheckTicketRequest {
    pub game_type: String,
    pub contest_id: i64,
    pub numbers: Vec<u8>,
}

#[derive(Serialize)]
pub struct ApiCheckTicketResponse {
    pub contest_id: i64,
    pub draw_date: String,
    pub winning_numbers: Vec<NumberDisplay>,
    pub ticket_numbers: Vec<NumberDisplay>,
    pub match_count: usize,
}

#[derive(Serialize)]
pub struct ApiTicketResult {
    pub result: Option<ApiCheckTicketResponse>,
    pub saved: bool,
    pub message: Option<String>,
    pub error: Option<String>,
}

pub async fn api_check_ticket(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ApiCheckTicketRequest>,
) -> impl IntoResponse {
    let game_type = GameType::from_str(&req.game_type).unwrap_or(GameType::Megasena);

    let min_num = game_type.min_number();
    let max_num = game_type.max_number();
    let min_ticket = game_type.min_ticket_numbers();
    let max_ticket = game_type.max_ticket_numbers();

    let ticket_numbers: Vec<u8> = req.numbers.iter()
        .copied()
        .filter(|&n| n >= min_num && n <= max_num)
        .collect();

    if ticket_numbers.len() < min_ticket {
        return Json(ApiTicketResult {
            result: None,
            saved: false,
            message: None,
            error: Some(format!("Por favor, digite pelo menos {} números", min_ticket)),
        });
    }
    if ticket_numbers.len() > max_ticket {
        return Json(ApiTicketResult {
            result: None,
            saved: false,
            message: None,
            error: Some(format!("Por favor, digite no máximo {} números", max_ticket)),
        });
    }

    match state.repo.get_result_by_contest(game_type, req.contest_id).await {
        Ok(Some(result)) => {
            let winning_numbers = result.get_numbers();
            let matched = check_ticket_numbers(&winning_numbers, &ticket_numbers);
            let match_count = matched.len();

            let winning_display: Vec<NumberDisplay> = winning_numbers.iter()
                .map(|&num| NumberDisplay {
                    number: format_number(num),
                    matched: matched.contains(&num),
                })
                .collect();

            let ticket_display: Vec<NumberDisplay> = ticket_numbers.iter()
                .map(|&num| NumberDisplay {
                    number: format_number(num),
                    matched: matched.contains(&num),
                })
                .collect();

            Json(ApiTicketResult {
                result: Some(ApiCheckTicketResponse {
                    contest_id: result.contest_id,
                    draw_date: format_date_brazilian(result.draw_date),
                    winning_numbers: winning_display,
                    ticket_numbers: ticket_display,
                    match_count,
                }),
                saved: false,
                message: None,
                error: None,
            })
        }
        Ok(None) => {
            let saved = state.repo.save_ticket(game_type, req.contest_id, ticket_numbers).await.is_ok();
            Json(ApiTicketResult {
                result: None,
                saved,
                message: Some(format!(
                    "Concurso {} ainda não foi sorteado. {}",
                    req.contest_id,
                    if saved { "Seus números foram salvos e serão conferidos automaticamente." }
                    else { "Não foi possível salvar seus números." }
                )),
                error: None,
            })
        }
        Err(e) => {
            Json(ApiTicketResult {
                result: None,
                saved: false,
                message: None,
                error: Some(format!("Erro no banco de dados: {}", e)),
            })
        }
    }
}

#[derive(Serialize)]
pub struct ApiGameInfo {
    pub game_type: String,
    pub display_name: String,
    pub min_number: u8,
    pub max_number: u8,
    pub numbers_per_draw: usize,
    pub min_ticket_numbers: usize,
    pub max_ticket_numbers: usize,
}

pub async fn api_game_info(
    Path(game_str): Path<String>,
) -> impl IntoResponse {
    let game_type = GameType::from_str(&game_str).unwrap_or(GameType::Megasena);
    let display_name = match game_type {
        GameType::Megasena => "Mega-Sena",
        GameType::Lotofacil => "LotoFácil",
    };
    Json(ApiGameInfo {
        game_type: game_type.as_str().to_string(),
        display_name: display_name.to_string(),
        min_number: game_type.min_number(),
        max_number: game_type.max_number(),
        numbers_per_draw: game_type.numbers_per_draw(),
        min_ticket_numbers: game_type.min_ticket_numbers(),
        max_ticket_numbers: game_type.max_ticket_numbers(),
    })
}
