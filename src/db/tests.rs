#[cfg(test)]
mod tests {
    use super::super::models::*;
    use chrono::NaiveDate;

    #[test]
    fn test_lottery_result_get_numbers() {
        let result = LotteryResult {
            contest_id: 2800,
            game_type: "megasena".to_string(),
            draw_date: NaiveDate::from_ymd_opt(2024, 12, 14).unwrap(),
            numbers: "[5, 12, 23, 34, 45, 56]".to_string(),
            prize_6_hits: Some(50_000_000.0),
            prize_5_hits: Some(50_000.0),
            prize_4_hits: Some(1_000.0),
            winners_6_hits: Some(0),
            next_draw_date: Some(NaiveDate::from_ymd_opt(2024, 12, 18).unwrap()),
            next_prize_estimate: Some(60_000_000.0),
            accumulated: true,
        };

        let numbers = result.get_numbers();
        assert_eq!(numbers, vec![5, 12, 23, 34, 45, 56]);
    }

    #[test]
    fn test_lottery_result_set_numbers() {
        let mut result = LotteryResult {
            contest_id: 2800,
            game_type: "megasena".to_string(),
            draw_date: NaiveDate::from_ymd_opt(2024, 12, 14).unwrap(),
            numbers: "[]".to_string(),
            prize_6_hits: None,
            prize_5_hits: None,
            prize_4_hits: None,
            winners_6_hits: None,
            next_draw_date: None,
            next_prize_estimate: None,
            accumulated: false,
        };

        result.set_numbers(vec![1, 10, 20, 30, 40, 50]);
        assert_eq!(result.numbers, "[1,10,20,30,40,50]");
        assert_eq!(result.get_numbers(), vec![1, 10, 20, 30, 40, 50]);
    }

    #[test]
    fn test_lottery_result_empty_numbers() {
        let result = LotteryResult {
            contest_id: 1,
            game_type: "megasena".to_string(),
            draw_date: NaiveDate::from_ymd_opt(1996, 3, 11).unwrap(),
            numbers: "[]".to_string(),
            prize_6_hits: None,
            prize_5_hits: None,
            prize_4_hits: None,
            winners_6_hits: None,
            next_draw_date: None,
            next_prize_estimate: None,
            accumulated: false,
        };

        let numbers = result.get_numbers();
        assert!(numbers.is_empty());
    }

    #[test]
    fn test_lottery_result_invalid_json() {
        let result = LotteryResult {
            contest_id: 1,
            game_type: "megasena".to_string(),
            draw_date: NaiveDate::from_ymd_opt(1996, 3, 11).unwrap(),
            numbers: "invalid json".to_string(),
            prize_6_hits: None,
            prize_5_hits: None,
            prize_4_hits: None,
            winners_6_hits: None,
            next_draw_date: None,
            next_prize_estimate: None,
            accumulated: false,
        };

        // Should return empty vec on invalid JSON
        let numbers = result.get_numbers();
        assert!(numbers.is_empty());
    }

    #[test]
    fn test_number_frequency_creation() {
        let freq = NumberFrequency {
            number: 10,
            count: 250,
            percentage: 4.17,
        };

        assert_eq!(freq.number, 10);
        assert_eq!(freq.count, 250);
        assert!((freq.percentage - 4.17).abs() < 0.001);
    }

    #[test]
    fn test_cold_number_creation() {
        let cold = ColdNumber {
            number: 42,
            contests_since_last: 15,
            last_contest: 2785,
        };

        assert_eq!(cold.number, 42);
        assert_eq!(cold.contests_since_last, 15);
        assert_eq!(cold.last_contest, 2785);
    }

    #[test]
    fn test_ticket_check_result() {
        let result = TicketCheckResult {
            contest_id: 2800,
            draw_date: NaiveDate::from_ymd_opt(2024, 12, 14).unwrap(),
            winning_numbers: vec![5, 12, 23, 34, 45, 56],
            ticket_numbers: vec![5, 10, 23, 30, 45, 50],
            matched_numbers: vec![5, 23, 45],
            match_count: 3,
        };

        assert_eq!(result.match_count, 3);
        assert_eq!(result.matched_numbers.len(), 3);
        assert!(result.matched_numbers.contains(&5));
        assert!(result.matched_numbers.contains(&23));
        assert!(result.matched_numbers.contains(&45));
    }
}
