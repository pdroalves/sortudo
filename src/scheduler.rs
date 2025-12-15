use anyhow::Result;
use std::sync::Arc;
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::{error, info};

use crate::config::Config;
use crate::db::{GameType, Repository};
use crate::lottery::{is_draw_day, LotteryFetcher};

pub struct LotteryScheduler {
    scheduler: JobScheduler,
}

impl LotteryScheduler {
    pub async fn new(config: Arc<Config>, repo: Arc<Repository>) -> Result<Self> {
        let scheduler = JobScheduler::new().await?;

        // Job to fetch latest results every 30 minutes during draw days (Wed, Sat) between 19:00-22:00
        // Cron: "0 */30 19-22 * * 3,6" = Every 30 min, hours 19-22, on Wed(3) and Sat(6)
        let draw_day_config = config.clone();
        let draw_day_repo = repo.clone();
        let draw_day_job = Job::new_async("0 */30 19-22 * * 3,6", move |_uuid, _lock| {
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
                if !is_draw_day() {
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
    if latest_megasena.is_none() {
        info!("No existing Mega-Sena data found. Starting initial backfill...");
        fetcher.backfill_history(repo, GameType::Megasena, 1).await?;
    } else {
        let latest = latest_megasena.unwrap();
        info!("Found existing Mega-Sena data. Latest contest: {}", latest.contest_id);
        fetcher.fetch_and_store_latest(repo, GameType::Megasena).await?;
    }

    // Check LotoFácil
    let latest_lotofacil = repo.get_latest_result(GameType::Lotofacil).await?;
    if latest_lotofacil.is_none() {
        info!("No existing LotoFácil data found. Starting initial backfill...");
        fetcher.backfill_history(repo, GameType::Lotofacil, 1).await?;
    } else {
        let latest = latest_lotofacil.unwrap();
        info!("Found existing LotoFácil data. Latest contest: {}", latest.contest_id);
        fetcher.fetch_and_store_latest(repo, GameType::Lotofacil).await?;
    }

    Ok(())
}

