use anyhow::Result;

use crate::db::{ColdNumber, GameType, LotteryResult, NumberFrequency, Repository, StatisticsSummary};

pub struct StatisticsCalculator<'a> {
    repo: &'a Repository,
    game_type: GameType,
}

impl<'a> StatisticsCalculator<'a> {
    pub fn new(repo: &'a Repository, game_type: GameType) -> Self {
        Self { repo, game_type }
    }

    pub async fn get_full_summary(&self) -> Result<StatisticsSummary> {
        let _all_stats = self.repo.get_number_statistics(self.game_type).await?;
        let all_results = self.repo.get_all_results(self.game_type).await?;
        let total_contests = all_results.len() as i64;

        if total_contests == 0 {
            return Ok(StatisticsSummary {
                total_contests: 0,
                most_frequent: vec![],
                least_frequent: vec![],
                coldest_numbers: vec![],
                hottest_numbers: vec![],
                even_odd_ratio: (0.0, 0.0),
                high_low_ratio: (0.0, 0.0),
            });
        }

        let numbers_per_draw = self.game_type.numbers_per_draw();
        let total_numbers_drawn = total_contests * numbers_per_draw as i64;

        // Most frequent
        let most_freq_stats = self.repo.get_most_frequent_numbers(self.game_type, 10).await?;
        let most_frequent: Vec<NumberFrequency> = most_freq_stats
            .into_iter()
            .map(|s| NumberFrequency {
                number: s.number as u8,
                count: s.total_appearances,
                percentage: (s.total_appearances as f64 / total_numbers_drawn as f64) * 100.0,
            })
            .collect();

        // Least frequent
        let least_freq_stats = self.repo.get_least_frequent_numbers(self.game_type, 10).await?;
        let least_frequent: Vec<NumberFrequency> = least_freq_stats
            .into_iter()
            .map(|s| NumberFrequency {
                number: s.number as u8,
                count: s.total_appearances,
                percentage: (s.total_appearances as f64 / total_numbers_drawn as f64) * 100.0,
            })
            .collect();

        // Coldest numbers (longest without appearing)
        let latest = self.repo.get_latest_result(self.game_type).await?;
        let current_contest = latest.map(|r| r.contest_id).unwrap_or(0);

        let cold_stats = self.repo.get_coldest_numbers(self.game_type, 10).await?;
        let coldest_numbers: Vec<ColdNumber> = cold_stats
            .into_iter()
            .filter_map(|s| {
                s.last_appearance_contest.map(|last| ColdNumber {
                    number: s.number as u8,
                    contests_since_last: current_contest - last,
                    last_contest: last,
                })
            })
            .collect();

        // Hottest numbers (most appearances in last 20 draws)
        let recent_results: Vec<&LotteryResult> = all_results.iter().rev().take(20).collect();
        let hottest_numbers = self.calculate_hot_numbers(&recent_results);

        // Even/Odd ratio
        let (even_count, odd_count) = self.calculate_even_odd_ratio(&all_results);
        let total = even_count + odd_count;
        let even_odd_ratio = if total > 0 {
            (
                (even_count as f64 / total as f64) * 100.0,
                (odd_count as f64 / total as f64) * 100.0,
            )
        } else {
            (0.0, 0.0)
        };

        // High/Low ratio (game-specific)
        let (low_count, high_count) = self.calculate_high_low_ratio(&all_results);
        let total = low_count + high_count;
        let high_low_ratio = if total > 0 {
            (
                (high_count as f64 / total as f64) * 100.0,
                (low_count as f64 / total as f64) * 100.0,
            )
        } else {
            (0.0, 0.0)
        };

        Ok(StatisticsSummary {
            total_contests,
            most_frequent,
            least_frequent,
            coldest_numbers,
            hottest_numbers,
            even_odd_ratio,
            high_low_ratio,
        })
    }

    fn calculate_hot_numbers(&self, recent_results: &[&LotteryResult]) -> Vec<NumberFrequency> {
        let mut counts: std::collections::HashMap<u8, i64> = std::collections::HashMap::new();

        for result in recent_results {
            for num in result.get_numbers() {
                *counts.entry(num).or_insert(0) += 1;
            }
        }

        let numbers_per_draw = self.game_type.numbers_per_draw();
        let total = recent_results.len() as i64 * numbers_per_draw as i64;
        let mut freq: Vec<NumberFrequency> = counts
            .into_iter()
            .map(|(number, count)| NumberFrequency {
                number,
                count,
                percentage: (count as f64 / total as f64) * 100.0,
            })
            .collect();

        freq.sort_by(|a, b| b.count.cmp(&a.count));
        freq.truncate(10);
        freq
    }

    fn calculate_even_odd_ratio(&self, results: &[LotteryResult]) -> (i64, i64) {
        let mut even = 0i64;
        let mut odd = 0i64;

        for result in results {
            for num in result.get_numbers() {
                if num % 2 == 0 {
                    even += 1;
                } else {
                    odd += 1;
                }
            }
        }

        (even, odd)
    }

    fn calculate_high_low_ratio(&self, results: &[LotteryResult]) -> (i64, i64) {
        let max_num = self.game_type.max_number();
        let midpoint = max_num / 2;
        let mut low = 0i64;
        let mut high = 0i64;

        for result in results {
            for num in result.get_numbers() {
                if num <= midpoint {
                    low += 1;
                } else {
                    high += 1;
                }
            }
        }

        (low, high)
    }

    pub async fn get_number_heatmap(&self) -> Result<Vec<(u8, i64)>> {
        let stats = self.repo.get_number_statistics(self.game_type).await?;
        Ok(stats
            .into_iter()
            .map(|s| (s.number as u8, s.total_appearances))
            .collect())
    }

    pub async fn get_consecutive_pairs(&self) -> Result<Vec<((u8, u8), i64)>> {
        let results = self.repo.get_all_results(self.game_type).await?;
        let mut pair_counts: std::collections::HashMap<(u8, u8), i64> =
            std::collections::HashMap::new();

        for result in results {
            let numbers = result.get_numbers();
            for i in 0..numbers.len() {
                for j in (i + 1)..numbers.len() {
                    let pair = if numbers[i] < numbers[j] {
                        (numbers[i], numbers[j])
                    } else {
                        (numbers[j], numbers[i])
                    };
                    *pair_counts.entry(pair).or_insert(0) += 1;
                }
            }
        }

        let mut pairs: Vec<_> = pair_counts.into_iter().collect();
        pairs.sort_by(|a, b| b.1.cmp(&a.1));
        pairs.truncate(20);
        Ok(pairs)
    }
}

