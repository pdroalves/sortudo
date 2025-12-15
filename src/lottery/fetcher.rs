use anyhow::{Context, Result};
use chrono::NaiveDate;
use reqwest::Client;
use serde::Deserialize;
use tracing::{info, warn};

use crate::db::{GameType, LotteryResult, Repository};
use crate::lottery::check_ticket_numbers;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrizeInfo {
    pub faixa: i64,
    pub numero_de_ganhadores: i64,
    pub valor_premio: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaixaApiResponse {
    pub numero: i64,
    pub data_apuracao: String,
    pub lista_dezenas: Vec<String>,
    #[serde(default)]
    pub lista_rateio_premio: Vec<PrizeInfo>,
    pub data_proximo_concurso: Option<String>,
    pub valor_estimado_proximo_concurso: Option<f64>,
    pub valor_acumulado_proximo_concurso: Option<f64>,
    pub acumulado: bool,
}

impl CaixaApiResponse {
    pub fn to_lottery_result(&self, game_type: GameType) -> Result<LotteryResult> {
        let draw_date = parse_brazilian_date(&self.data_apuracao)?;

        let numbers: Vec<u8> = self
            .lista_dezenas
            .iter()
            .filter_map(|s| s.parse().ok())
            .collect();

        let next_draw_date = self
            .data_proximo_concurso
            .as_ref()
            .filter(|d| !d.is_empty())
            .and_then(|d| parse_brazilian_date(d).ok());

        // Extract prize info from listaRateioPremio
        // For Mega-Sena: faixa 1 = 6 hits, faixa 2 = 5 hits, faixa 3 = 4 hits
        // For LotoFácil: faixa 1 = 15 hits, faixa 2 = 14 hits, faixa 3 = 13 hits
        let prize_6_hits = self
            .lista_rateio_premio
            .iter()
            .find(|p| p.faixa == 1)
            .map(|p| p.valor_premio);

        let prize_5_hits = self
            .lista_rateio_premio
            .iter()
            .find(|p| p.faixa == 2)
            .map(|p| p.valor_premio);

        let prize_4_hits = self
            .lista_rateio_premio
            .iter()
            .find(|p| p.faixa == 3)
            .map(|p| p.valor_premio);

        let winners_6_hits = self
            .lista_rateio_premio
            .iter()
            .find(|p| p.faixa == 1)
            .map(|p| p.numero_de_ganhadores);

        // Use accumulated value or estimated value for next prize
        let next_prize_estimate = self
            .valor_acumulado_proximo_concurso
            .or(self.valor_estimado_proximo_concurso);

        Ok(LotteryResult {
            contest_id: self.numero,
            game_type: game_type.as_str().to_string(),
            draw_date,
            numbers: serde_json::to_string(&numbers)?,
            prize_6_hits,
            prize_5_hits,
            prize_4_hits,
            winners_6_hits,
            next_draw_date,
            next_prize_estimate,
            accumulated: self.acumulado,
        })
    }

    // Keep for backward compatibility
    pub fn to_megasena_result(&self) -> Result<LotteryResult> {
        self.to_lottery_result(GameType::Megasena)
    }
}

fn parse_brazilian_date(date_str: &str) -> Result<NaiveDate> {
    // Brazilian date format: DD/MM/YYYY
    NaiveDate::parse_from_str(date_str, "%d/%m/%Y")
        .context(format!("Failed to parse date: {}", date_str))
}

pub struct LotteryFetcher {
    client: Client,
    base_url: String,
}

impl LotteryFetcher {
    pub fn new(base_url: &str) -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .expect("Failed to create HTTP client"),
            base_url: base_url.to_string(),
        }
    }

    pub async fn fetch_latest(&self, game_type: GameType) -> Result<CaixaApiResponse> {
        let game_path = game_type.as_str();
        let url = format!("{}/{}", self.base_url, game_path);
        info!("Fetching latest {} result from: {}", game_path, url);

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to send request to Caixa API")?;

        let result = response
            .json::<CaixaApiResponse>()
            .await
            .context("Failed to parse Caixa API response")?;

        Ok(result)
    }

    pub async fn fetch_by_contest(&self, game_type: GameType, contest_id: i64) -> Result<CaixaApiResponse> {
        let game_path = game_type.as_str();
        let url = format!("{}/{}/{}", self.base_url, game_path, contest_id);
        info!("Fetching {} contest {} from: {}", game_path, contest_id, url);

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .context("Failed to send request to Caixa API")?;

        if !response.status().is_success() {
            anyhow::bail!("Contest {} not found", contest_id);
        }

        let result = response
            .json::<CaixaApiResponse>()
            .await
            .context("Failed to parse Caixa API response")?;

        Ok(result)
    }

    pub async fn backfill_history(&self, repo: &Repository, game_type: GameType, start_contest: i64) -> Result<i64> {
        let mut count = 0;
        let mut current_contest = start_contest;

        loop {
            match self.fetch_by_contest(game_type, current_contest).await {
                Ok(api_result) => {
                    let result = api_result.to_lottery_result(game_type)?;
                    repo.insert_result(&result).await?;

                    // Update number statistics
                    for num in result.get_numbers() {
                        repo.update_number_statistic(game_type, num as i64, result.contest_id, result.draw_date)
                            .await?;
                    }

                    count += 1;
                    current_contest += 1;

                    if count % 100 == 0 {
                        info!("Backfilled {} contests...", count);
                    }

                    // Small delay to be nice to the API
                    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                }
                Err(e) => {
                    warn!("Stopping backfill at contest {}: {}", current_contest, e);
                    break;
                }
            }
        }

        info!("Backfill complete. Added {} contests.", count);
        Ok(count)
    }

    pub async fn fetch_and_store_latest(&self, repo: &Repository, game_type: GameType) -> Result<Option<LotteryResult>> {
        let api_result = self.fetch_latest(game_type).await?;
        let result = api_result.to_lottery_result(game_type)?;

        // Check if we already have this contest
        if let Some(existing) = repo.get_result_by_contest(game_type, result.contest_id).await? {
            info!(
                "Contest {} already exists, skipping",
                existing.contest_id
            );
            return Ok(None);
        }

        // Store the new result
        repo.insert_result(&result).await?;

        // Update number statistics
        for num in result.get_numbers() {
            repo.update_number_statistic(game_type, num as i64, result.contest_id, result.draw_date)
                .await?;
        }

        info!("Stored new contest: {}", result.contest_id);

        // Check saved tickets for this contest
        self.check_saved_tickets(repo, &result).await?;

        Ok(Some(result))
    }

    async fn check_saved_tickets(&self, repo: &Repository, result: &LotteryResult) -> Result<()> {
        let game_type = result.get_game_type();
        let saved_tickets = repo
            .get_unchecked_tickets_for_contest(game_type, result.contest_id)
            .await?;

        if saved_tickets.is_empty() {
            return Ok(());
        }

        info!(
            "Checking {} saved tickets for contest {}",
            saved_tickets.len(),
            result.contest_id
        );

        let winning_numbers = result.get_numbers();

        for ticket in saved_tickets {
            let ticket_numbers = ticket.get_numbers();
            let matched = check_ticket_numbers(&winning_numbers, &ticket_numbers);
            let match_count = matched.len() as i64;

            repo.update_ticket_check(ticket.id, match_count).await?;

            info!(
                "Ticket {} for contest {}: {} matches",
                ticket.id, result.contest_id, match_count
            );
        }

        Ok(())
    }
}
