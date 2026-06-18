#[cfg(test)]
mod tests {
    use super::super::draw_schedule::*;
    use crate::db::GameType;
    use chrono::{Datelike, Local, NaiveDate};

    #[test]
    fn test_format_prize_millions() {
        assert_eq!(format_prize(150_000_000.0), "R$ 150.00 milhões");
        assert_eq!(format_prize(50_000_000.0), "R$ 50.00 milhões");
        assert_eq!(format_prize(1_000_000.0), "R$ 1.00 milhões");
    }

    #[test]
    fn test_format_prize_thousands() {
        assert_eq!(format_prize(500_000.0), "R$ 500.00 mil");
        assert_eq!(format_prize(50_000.0), "R$ 50.00 mil");
        assert_eq!(format_prize(1_000.0), "R$ 1.00 mil");
    }

    #[test]
    fn test_format_prize_small() {
        assert_eq!(format_prize(999.0), "R$ 999.00");
        assert_eq!(format_prize(500.0), "R$ 500.00");
        assert_eq!(format_prize(0.0), "R$ 0.00");
    }

    #[test]
    fn test_format_date_brazilian() {
        let date = NaiveDate::from_ymd_opt(2024, 12, 14).unwrap();
        assert_eq!(format_date_brazilian(date), "14/12/2024");

        let date2 = NaiveDate::from_ymd_opt(1996, 3, 11).unwrap();
        assert_eq!(format_date_brazilian(date2), "11/03/1996");
    }

    #[test]
    fn test_check_ticket_numbers_all_match() {
        let winning = vec![1, 10, 20, 30, 40, 50];
        let ticket = vec![1, 10, 20, 30, 40, 50];

        let matches = check_ticket_numbers(&winning, &ticket);
        assert_eq!(matches.len(), 6);
        assert_eq!(matches, vec![1, 10, 20, 30, 40, 50]);
    }

    #[test]
    fn test_check_ticket_numbers_partial_match() {
        let winning = vec![1, 10, 20, 30, 40, 50];
        let ticket = vec![1, 5, 10, 15, 20, 25];

        let matches = check_ticket_numbers(&winning, &ticket);
        assert_eq!(matches.len(), 3);
        assert_eq!(matches, vec![1, 10, 20]);
    }

    #[test]
    fn test_check_ticket_numbers_no_match() {
        let winning = vec![1, 10, 20, 30, 40, 50];
        let ticket = vec![2, 11, 21, 31, 41, 51];

        let matches = check_ticket_numbers(&winning, &ticket);
        assert!(matches.is_empty());
    }

    #[test]
    fn test_check_ticket_numbers_empty_ticket() {
        let winning = vec![1, 10, 20, 30, 40, 50];
        let ticket: Vec<u8> = vec![];

        let matches = check_ticket_numbers(&winning, &ticket);
        assert!(matches.is_empty());
    }

    #[test]
    fn test_check_ticket_numbers_more_than_six() {
        // Ticket with 12 numbers (common for bolão)
        let winning = vec![5, 12, 23, 34, 45, 56];
        let ticket = vec![1, 5, 10, 12, 20, 23, 30, 34, 40, 45, 50, 56];

        let matches = check_ticket_numbers(&winning, &ticket);
        assert_eq!(matches.len(), 6);
    }

    #[test]
    fn test_get_next_draw_date_megasena_is_in_future_or_today() {
        let next_draw = get_next_draw_date(GameType::Megasena);
        let today = Local::now().date_naive();
        assert!(next_draw >= today);
    }

    #[test]
    fn test_get_next_draw_date_megasena_is_wed_or_sat() {
        let next_draw = get_next_draw_date(GameType::Megasena);
        let weekday = next_draw.weekday();
        assert!(
            weekday == chrono::Weekday::Wed || weekday == chrono::Weekday::Sat,
            "Megasena next draw should be Wed or Sat, got {:?}",
            weekday
        );
    }

    #[test]
    fn test_get_next_draw_date_lotofacil_is_mon_wed_fri() {
        let next_draw = get_next_draw_date(GameType::Lotofacil);
        let weekday = next_draw.weekday();
        assert!(
            weekday == chrono::Weekday::Mon || weekday == chrono::Weekday::Wed || weekday == chrono::Weekday::Fri,
            "LotoFácil next draw should be Mon, Wed, or Fri, got {:?}",
            weekday
        );
    }

    #[test]
    fn test_days_until_draw_non_negative() {
        assert!(days_until_draw(GameType::Megasena) >= 0);
        assert!(days_until_draw(GameType::Lotofacil) >= 0);
    }

    #[test]
    fn test_days_until_draw_megasena_max_four() {
        let days = days_until_draw(GameType::Megasena);
        assert!(days <= 4, "Megasena days until draw should be at most 4, got {}", days);
    }

    #[test]
    fn test_days_until_draw_lotofacil_max_three() {
        let days = days_until_draw(GameType::Lotofacil);
        assert!(days <= 3, "LotoFácil days until draw should be at most 3, got {}", days);
    }
}

#[cfg(test)]
mod fetcher_tests {
    use super::super::fetcher::{CaixaApiResponse, PrizeInfo};
    use crate::db::GameType;

    #[test]
    fn test_caixa_api_response_to_lottery_result() {
        let api_response = CaixaApiResponse {
            numero: 2800,
            data_apuracao: "14/12/2024".to_string(),
            lista_dezenas: vec![
                "05".to_string(),
                "12".to_string(),
                "23".to_string(),
                "34".to_string(),
                "45".to_string(),
                "56".to_string(),
            ],
            lista_rateio_premio: vec![
                PrizeInfo { faixa: 1, numero_de_ganhadores: 0, valor_premio: 50_000_000.0 },
                PrizeInfo { faixa: 2, numero_de_ganhadores: 50, valor_premio: 50_000.0 },
                PrizeInfo { faixa: 3, numero_de_ganhadores: 3000, valor_premio: 1_000.0 },
            ],
            data_proximo_concurso: Some("18/12/2024".to_string()),
            valor_estimado_proximo_concurso: Some(60_000_000.0),
            valor_acumulado_proximo_concurso: None,
            acumulado: true,
        };

        let result = api_response.to_lottery_result(GameType::Megasena).unwrap();

        assert_eq!(result.contest_id, 2800);
        assert_eq!(result.get_numbers(), vec![5, 12, 23, 34, 45, 56]);
        assert_eq!(result.prize_6_hits, Some(50_000_000.0));
        assert!(result.accumulated);
    }

    #[test]
    fn test_caixa_api_response_parse_date() {
        let api_response = CaixaApiResponse {
            numero: 1,
            data_apuracao: "11/03/1996".to_string(),
            lista_dezenas: vec![
                "04".to_string(),
                "05".to_string(),
                "30".to_string(),
                "33".to_string(),
                "41".to_string(),
                "52".to_string(),
            ],
            lista_rateio_premio: vec![],
            data_proximo_concurso: None,
            valor_estimado_proximo_concurso: None,
            valor_acumulado_proximo_concurso: None,
            acumulado: false,
        };

        let result = api_response.to_lottery_result(GameType::Megasena).unwrap();
        assert_eq!(result.draw_date.to_string(), "1996-03-11");
    }
}

#[cfg(test)]
mod statistics_tests {
    use crate::db::LotteryResult;
    use chrono::NaiveDate;

    fn create_test_result(contest_id: i64, numbers: Vec<u8>) -> LotteryResult {
        LotteryResult {
            contest_id,
            game_type: "megasena".to_string(),
            draw_date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            numbers: serde_json::to_string(&numbers).unwrap(),
            prize_6_hits: None,
            prize_5_hits: None,
            prize_4_hits: None,
            winners_6_hits: None,
            next_draw_date: None,
            next_prize_estimate: None,
            accumulated: false,
        }
    }

    #[test]
    fn test_even_odd_counting() {
        let result = create_test_result(1, vec![2, 4, 6, 8, 10, 12]); // All even
        let numbers = result.get_numbers();

        let even_count = numbers.iter().filter(|n| *n % 2 == 0).count();
        let odd_count = numbers.iter().filter(|n| *n % 2 != 0).count();

        assert_eq!(even_count, 6);
        assert_eq!(odd_count, 0);
    }

    #[test]
    fn test_high_low_counting() {
        let result = create_test_result(1, vec![1, 15, 30, 31, 45, 60]); // 3 low, 3 high
        let numbers = result.get_numbers();

        let low_count = numbers.iter().filter(|n| **n <= 30).count();
        let high_count = numbers.iter().filter(|n| **n > 30).count();

        assert_eq!(low_count, 3);
        assert_eq!(high_count, 3);
    }

    #[test]
    fn test_number_range_validity() {
        let result = create_test_result(1, vec![1, 10, 20, 30, 40, 60]);
        let numbers = result.get_numbers();

        for num in numbers {
            assert!(num >= 1 && num <= 60, "Number {} out of valid range", num);
        }
    }
}

