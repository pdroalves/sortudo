use anyhow::Result;
use std::sync::Arc;
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::{error, info};

use crate::config::Config;
use crate::db::{GameType, Repository};
use crate::lottery::LotteryFetcher;

pub struct LotteryScheduler {
    scheduler: JobScheduler,
}

impl LotteryScheduler {
    pub async fn new(config: Arc<Config>, repo: Arc<Repository>) -> Result<Self> {
        let scheduler = JobScheduler::new().await?;

        // Job to fetch latest results every 30 minutes during draw days between 19:00-22:00
        // Megasena: Wed(3), Sat(6). LotoFácil: Mon(1), Wed(3), Fri(5).
        // Cron: "0 */30 19-22 * * 1,3,5,6" covers all draw days for both games.
        let draw_day_config = config.clone();
        let draw_day_repo = repo.clone();
        let draw_day_job = Job::new_async("0 */30 19-22 * * 1,3,5,6", move |_uuid, _lock| {
            let config = draw_day_config.clone();
            let repo = draw_day_repo.clone();
            Box::pin(async move {
                info!("Running draw day fetch job...");
                let fetcher = LotteryFetcher::new(&config.caixa_api_base_url);
                
                // Fetch Mega-Sena
                match fetcher.fetch_and_store_latest(&repo, GameType::Megasena).await {
                    Ok(Some(result)) => {
                        info!("New Mega-Sena contest {} stored successfully", result.contest_id);
                    }
                    Ok(None) => {
                        info!("No new Mega-Sena contest available");
                    }
                    Err(e) => {
                        error!("Failed to fetch latest Mega-Sena result: {}", e);
                    }
                }
                
                // Fetch LotoFácil (draws Mon, Wed, Fri)
                match fetcher.fetch_and_store_latest(&repo, GameType::Lotofacil).await {
                    Ok(Some(result)) => {
                        info!("New LotoFácil contest {} stored successfully", result.contest_id);
                    }
                    Ok(None) => {
                        info!("No new LotoFácil contest available");
                    }
                    Err(e) => {
                        error!("Failed to fetch latest LotoFácil result: {}", e);
                    }
                }
            })
        })?;
        scheduler.add(draw_day_job).await?;

        // Job to check once daily at 10:00 for any missed results
        let daily_config = config.clone();
        let daily_repo = repo.clone();
        let daily_job = Job::new_async("0 0 10 * * *", move |_uuid, _lock| {
            let config = daily_config.clone();
            let repo = daily_repo.clone();
            Box::pin(async move {
                info!("Running daily catch-up job...");
                let fetcher = LotteryFetcher::new(&config.caixa_api_base_url);

                // Check Mega-Sena
                match fetcher.fetch_and_store_latest(&repo, GameType::Megasena).await {
                    Ok(Some(result)) => {
                        info!("New Mega-Sena contest {} stored successfully", result.contest_id);
                    }
                    Ok(None) => {
                        info!("No new Mega-Sena contest available");
                    }
                    Err(e) => {
                        error!("Failed to fetch latest Mega-Sena result: {}", e);
                    }
                }

                // Check LotoFácil
                match fetcher.fetch_and_store_latest(&repo, GameType::Lotofacil).await {
                    Ok(Some(result)) => {
                        info!("New LotoFácil contest {} stored successfully", result.contest_id);
                    }
                    Ok(None) => {
                        info!("No new LotoFácil contest available");
                    }
                    Err(e) => {
                        error!("Failed to fetch latest LotoFácil result: {}", e);
                    }
                }
            })
        })?;
        scheduler.add(daily_job).await?;

        Ok(Self { scheduler })
    }

    pub async fn start(&self) -> Result<()> {
        info!("Starting lottery scheduler...");
        self.scheduler.start().await?;
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        info!("Shutting down lottery scheduler...");
        self.scheduler.shutdown().await?;
        Ok(())
    }
}

pub async fn initial_data_load(config: &Config, repo: &Repository) -> Result<()> {
    let fetcher = LotteryFetcher::new(&config.caixa_api_base_url);

    // Check Mega-Sena
    let latest_megasena = repo.get_latest_result(GameType::Megasena).await?;
    if let Some(latest) = latest_megasena {
        info!("Found existing Mega-Sena data. Latest contest: {}", latest.contest_id);
        fetcher.fetch_and_store_latest(repo, GameType::Megasena).await?;
    } else {
        info!("No existing Mega-Sena data found. Starting initial backfill...");
        fetcher.backfill_history(repo, GameType::Megasena, 1).await?;
    }

    // Check LotoFácil
    let latest_lotofacil = repo.get_latest_result(GameType::Lotofacil).await?;
    if let Some(latest) = latest_lotofacil {
        info!("Found existing LotoFácil data. Latest contest: {}", latest.contest_id);
        fetcher.fetch_and_store_latest(repo, GameType::Lotofacil).await?;
    } else {
        info!("No existing LotoFácil data found. Starting initial backfill...");
        fetcher.backfill_history(repo, GameType::Lotofacil, 1).await?;
    }

    Ok(())
}

