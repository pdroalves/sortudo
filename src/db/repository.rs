use anyhow::Result;
use chrono::{NaiveDate, Utc};
use sqlx::{Pool, Sqlite, SqlitePool};
use tracing::info;

use super::models::{GameType, LotteryResult, NumberStatistic, SavedTicket};

#[derive(Clone)]
pub struct Repository {
    pool: Pool<Sqlite>,
}

impl Repository {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = SqlitePool::connect(database_url).await?;
        Ok(Self { pool })
    }

    pub async fn run_migrations(&self) -> Result<()> {
        // Create new unified lottery_results table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS lottery_results (
                contest_id INTEGER NOT NULL,
                game_type TEXT NOT NULL,
                draw_date DATE NOT NULL,
                numbers TEXT NOT NULL,
                prize_6_hits REAL,
                prize_5_hits REAL,
                prize_4_hits REAL,
                winners_6_hits INTEGER,
                next_draw_date DATE,
                next_prize_estimate REAL,
                accumulated BOOLEAN DEFAULT FALSE,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                PRIMARY KEY (contest_id, game_type)
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        // Migrate data from old megasena_results table if it exists
        let table_exists: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='megasena_results'"
        )
        .fetch_one(&self.pool)
        .await?;

        if table_exists.0 > 0 {
            info!("Migrating data from megasena_results to lottery_results...");
            sqlx::query(
                r#"
                INSERT OR IGNORE INTO lottery_results 
                (contest_id, game_type, draw_date, numbers, prize_6_hits, prize_5_hits, prize_4_hits, 
                 winners_6_hits, next_draw_date, next_prize_estimate, accumulated, created_at)
                SELECT contest_id, 'megasena', draw_date, numbers, prize_6_hits, prize_5_hits, prize_4_hits,
                       winners_6_hits, next_draw_date, next_prize_estimate, accumulated, created_at
                FROM megasena_results
                "#,
            )
            .execute(&self.pool)
            .await?;
        }

        // Check if old number_statistics table exists without game_type
        let table_info: Vec<(String,)> = sqlx::query_as(
            "SELECT sql FROM sqlite_master WHERE type='table' AND name='number_statistics'"
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        let needs_migration = !table_info.is_empty() && !table_info[0].0.contains("game_type");

        if needs_migration {
            // Rename old table first
            sqlx::query("ALTER TABLE number_statistics RENAME TO number_statistics_old")
                .execute(&self.pool)
                .await?;
        }

        // Create new number_statistics table with game_type
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS number_statistics (
                number INTEGER NOT NULL,
                game_type TEXT NOT NULL,
                total_appearances INTEGER DEFAULT 0,
                last_appearance_contest INTEGER,
                last_appearance_date DATE,
                PRIMARY KEY (number, game_type)
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        if needs_migration {
            // Migrate old data
            info!("Migrating old number_statistics data...");
            sqlx::query(
                r#"
                INSERT OR IGNORE INTO number_statistics 
                (number, game_type, total_appearances, last_appearance_contest, last_appearance_date)
                SELECT number, 'megasena', total_appearances, last_appearance_contest, last_appearance_date
                FROM number_statistics_old
                "#,
            )
            .execute(&self.pool)
            .await?;
        }

        // Initialize number statistics for all games
        for game_type in [GameType::Megasena, GameType::Lotofacil] {
            let max_num = game_type.max_number();
            for num in 1..=max_num {
                sqlx::query(
                    r#"
                    INSERT OR IGNORE INTO number_statistics (number, game_type, total_appearances)
                    VALUES (?, ?, 0)
                    "#,
                )
                .bind(num as i64)
                .bind(game_type.as_str())
                .execute(&self.pool)
                .await?;
            }
        }


        // Create new saved_tickets table with game_type
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS saved_tickets (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                game_type TEXT NOT NULL,
                contest_id INTEGER NOT NULL,
                numbers TEXT NOT NULL,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                checked_at TIMESTAMP,
                match_count INTEGER
            )
            "#,
        )
        .execute(&self.pool)
        .await?;

        // Migrate old saved_tickets if they exist
        let old_tickets_exists: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='saved_tickets_old'"
        )
        .fetch_one(&self.pool)
        .await?;

        if old_tickets_exists.0 == 0 {
            let columns: Vec<(String,)> = sqlx::query_as(
                "SELECT sql FROM sqlite_master WHERE type='table' AND name='saved_tickets'"
            )
            .fetch_all(&self.pool)
            .await
            .unwrap_or_default();

            if !columns.is_empty() {
                let has_game_type = columns[0].0.contains("game_type");
                if !has_game_type {
                    // Rename and migrate
                    sqlx::query("ALTER TABLE saved_tickets RENAME TO saved_tickets_old")
                        .execute(&self.pool)
                        .await?;

                    sqlx::query(
                        r#"
                        INSERT INTO saved_tickets 
                        (game_type, contest_id, numbers, created_at, checked_at, match_count)
                        SELECT 'megasena', contest_id, numbers, created_at, checked_at, match_count
                        FROM saved_tickets_old
                        "#,
                    )
                    .execute(&self.pool)
                    .await?;
                }
            }
        }

        Ok(())
    }

    pub async fn get_latest_result(&self, game_type: GameType) -> Result<Option<LotteryResult>> {
        let result = sqlx::query_as::<_, LotteryResult>(
            "SELECT * FROM lottery_results WHERE game_type = ? ORDER BY contest_id DESC LIMIT 1",
        )
        .bind(game_type.as_str())
        .fetch_optional(&self.pool)
        .await?;

        Ok(result)
    }

    pub async fn get_result_by_contest(&self, game_type: GameType, contest_id: i64) -> Result<Option<LotteryResult>> {
        let result = sqlx::query_as::<_, LotteryResult>(
            "SELECT * FROM lottery_results WHERE game_type = ? AND contest_id = ?",
        )
        .bind(game_type.as_str())
        .bind(contest_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(result)
    }

    pub async fn get_results_paginated(
        &self,
        game_type: GameType,
        page: i64,
        per_page: i64,
    ) -> Result<(Vec<LotteryResult>, i64)> {
        let offset = (page - 1) * per_page;

        let results = sqlx::query_as::<_, LotteryResult>(
            "SELECT * FROM lottery_results WHERE game_type = ? ORDER BY contest_id DESC LIMIT ? OFFSET ?",
        )
        .bind(game_type.as_str())
        .bind(per_page)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM lottery_results WHERE game_type = ?"
        )
        .bind(game_type.as_str())
        .fetch_one(&self.pool)
        .await?;

        Ok((results, count.0))
    }

    pub async fn get_all_results(&self, game_type: GameType) -> Result<Vec<LotteryResult>> {
        let results = sqlx::query_as::<_, LotteryResult>(
            "SELECT * FROM lottery_results WHERE game_type = ? ORDER BY contest_id ASC",
        )
        .bind(game_type.as_str())
        .fetch_all(&self.pool)
        .await?;

        Ok(results)
    }

    pub async fn insert_result(&self, result: &LotteryResult) -> Result<()> {
        sqlx::query(
            r#"
            INSERT OR REPLACE INTO lottery_results 
            (contest_id, game_type, draw_date, numbers, prize_6_hits, prize_5_hits, prize_4_hits, 
             winners_6_hits, next_draw_date, next_prize_estimate, accumulated)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(result.contest_id)
        .bind(&result.game_type)
        .bind(result.draw_date)
        .bind(&result.numbers)
        .bind(result.prize_6_hits)
        .bind(result.prize_5_hits)
        .bind(result.prize_4_hits)
        .bind(result.winners_6_hits)
        .bind(result.next_draw_date)
        .bind(result.next_prize_estimate)
        .bind(result.accumulated)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_number_statistics(&self, game_type: GameType) -> Result<Vec<NumberStatistic>> {
        let stats = sqlx::query_as::<_, NumberStatistic>(
            "SELECT * FROM number_statistics WHERE game_type = ? ORDER BY number ASC",
        )
        .bind(game_type.as_str())
        .fetch_all(&self.pool)
        .await?;

        Ok(stats)
    }

    pub async fn update_number_statistic(
        &self,
        game_type: GameType,
        number: i64,
        contest_id: i64,
        draw_date: NaiveDate,
    ) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE number_statistics 
            SET total_appearances = total_appearances + 1,
                last_appearance_contest = ?,
                last_appearance_date = ?
            WHERE number = ? AND game_type = ?
            "#,
        )
        .bind(contest_id)
        .bind(draw_date)
        .bind(number)
        .bind(game_type.as_str())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn recalculate_all_statistics(&self, game_type: GameType) -> Result<()> {
        // Reset all statistics for this game
        sqlx::query(
            "UPDATE number_statistics SET total_appearances = 0, last_appearance_contest = NULL, last_appearance_date = NULL WHERE game_type = ?"
        )
        .bind(game_type.as_str())
        .execute(&self.pool)
        .await?;

        // Get all results for this game
        let results = self.get_all_results(game_type).await?;

        // Recalculate for each result
        for result in results {
            let numbers = result.get_numbers();
            for num in numbers {
                self.update_number_statistic(game_type, num as i64, result.contest_id, result.draw_date)
                    .await?;
            }
        }

        Ok(())
    }

    pub async fn get_most_frequent_numbers(&self, game_type: GameType, limit: i64) -> Result<Vec<NumberStatistic>> {
        let stats = sqlx::query_as::<_, NumberStatistic>(
            "SELECT * FROM number_statistics WHERE game_type = ? ORDER BY total_appearances DESC LIMIT ?",
        )
        .bind(game_type.as_str())
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(stats)
    }

    pub async fn get_least_frequent_numbers(&self, game_type: GameType, limit: i64) -> Result<Vec<NumberStatistic>> {
        let stats = sqlx::query_as::<_, NumberStatistic>(
            "SELECT * FROM number_statistics WHERE game_type = ? ORDER BY total_appearances ASC LIMIT ?",
        )
        .bind(game_type.as_str())
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(stats)
    }

    pub async fn get_coldest_numbers(&self, game_type: GameType, limit: i64) -> Result<Vec<NumberStatistic>> {
        let stats = sqlx::query_as::<_, NumberStatistic>(
            r#"
            SELECT * FROM number_statistics 
            WHERE game_type = ? AND last_appearance_contest IS NOT NULL
            ORDER BY last_appearance_contest ASC 
            LIMIT ?
            "#,
        )
        .bind(game_type.as_str())
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(stats)
    }

    pub async fn search_results(&self, game_type: GameType, query: &str) -> Result<Vec<LotteryResult>> {
        let escaped = query.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
        let results = sqlx::query_as::<_, LotteryResult>(
            r#"
            SELECT * FROM lottery_results
            WHERE game_type = ? AND (CAST(contest_id AS TEXT) LIKE ? ESCAPE '\' OR numbers LIKE ? ESCAPE '\')
            ORDER BY contest_id DESC
            LIMIT 50
            "#,
        )
        .bind(game_type.as_str())
        .bind(format!("%{}%", escaped))
        .bind(format!("%{}%", escaped))
        .fetch_all(&self.pool)
        .await?;

        Ok(results)
    }

    // Saved tickets methods
    pub async fn save_ticket(&self, game_type: GameType, contest_id: i64, numbers: Vec<u8>) -> Result<i64> {
        let numbers_json = serde_json::to_string(&numbers)?;
        let now = Utc::now().naive_utc();

        let result = sqlx::query(
            r#"
            INSERT INTO saved_tickets (game_type, contest_id, numbers, created_at)
            VALUES (?, ?, ?, ?)
            "#,
        )
        .bind(game_type.as_str())
        .bind(contest_id)
        .bind(&numbers_json)
        .bind(now)
        .execute(&self.pool)
        .await?;

        Ok(result.last_insert_rowid())
    }

    pub async fn get_saved_tickets_for_contest(&self, game_type: GameType, contest_id: i64) -> Result<Vec<SavedTicket>> {
        let tickets = sqlx::query_as::<_, SavedTicket>(
            r#"
            SELECT * FROM saved_tickets 
            WHERE game_type = ? AND contest_id = ?
            ORDER BY created_at DESC
            "#,
        )
        .bind(game_type.as_str())
        .bind(contest_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(tickets)
    }

    pub async fn get_unchecked_tickets_for_contest(&self, game_type: GameType, contest_id: i64) -> Result<Vec<SavedTicket>> {
        let tickets = sqlx::query_as::<_, SavedTicket>(
            r#"
            SELECT * FROM saved_tickets 
            WHERE game_type = ? AND contest_id = ? AND checked_at IS NULL
            ORDER BY created_at DESC
            "#,
        )
        .bind(game_type.as_str())
        .bind(contest_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(tickets)
    }

    pub async fn update_ticket_check(
        &self,
        ticket_id: i64,
        match_count: i64,
    ) -> Result<()> {
        let now = Utc::now().naive_utc();

        sqlx::query(
            r#"
            UPDATE saved_tickets 
            SET checked_at = ?, match_count = ?
            WHERE id = ?
            "#,
        )
        .bind(now)
        .bind(match_count)
        .bind(ticket_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_all_saved_tickets(&self) -> Result<Vec<SavedTicket>> {
        let tickets = sqlx::query_as::<_, SavedTicket>(
            r#"
            SELECT * FROM saved_tickets 
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(tickets)
    }
}

