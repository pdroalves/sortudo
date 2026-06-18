#[cfg(test)]
mod tests {
    use super::super::templates::*;
    use crate::db::{NumberFrequency, ColdNumber, StatisticsSummary};

    #[test]
    fn test_latest_result_view_creation() {
        let view = LatestResultView {
            contest_id: 2800,
            draw_date: "14/12/2024".to_string(),
            numbers: vec!["05".to_string(), "12".to_string(), "23".to_string(), "34".to_string(), "45".to_string(), "56".to_string()],
            prize_6_hits: "R$ 50.00 milhões".to_string(),
            winners_6_hits: 0,
            accumulated: true,
            next_prize_estimate: "R$ 60.00 milhões".to_string(),
        };

        assert_eq!(view.contest_id, 2800);
        assert_eq!(view.numbers.len(), 6);
        assert!(view.accumulated);
    }

    #[test]
    fn test_result_view_creation() {
        let view = ResultView {
            contest_id: 2799,
            draw_date: "11/12/2024".to_string(),
            numbers: vec!["01".to_string(), "10".to_string(), "20".to_string(), "30".to_string(), "40".to_string(), "50".to_string()],
            prize_6_hits: "R$ 45.00 milhões".to_string(),
            winners_6_hits: 1,
            accumulated: false,
        };

        assert_eq!(view.contest_id, 2799);
        assert_eq!(view.winners_6_hits, 1);
        assert!(!view.accumulated);
    }

    #[test]
    fn test_ticket_check_view_full_match() {
        let view = TicketCheckView {
            contest_id: 2800,
            draw_date: "14/12/2024".to_string(),
            winning_numbers_display: vec![
                NumberDisplay { number: "05".to_string(), matched: true },
                NumberDisplay { number: "12".to_string(), matched: true },
                NumberDisplay { number: "23".to_string(), matched: true },
                NumberDisplay { number: "34".to_string(), matched: true },
                NumberDisplay { number: "45".to_string(), matched: true },
                NumberDisplay { number: "56".to_string(), matched: true },
            ],
            ticket_numbers_display: vec![
                NumberDisplay { number: "05".to_string(), matched: true },
                NumberDisplay { number: "12".to_string(), matched: true },
                NumberDisplay { number: "23".to_string(), matched: true },
                NumberDisplay { number: "34".to_string(), matched: true },
                NumberDisplay { number: "45".to_string(), matched: true },
                NumberDisplay { number: "56".to_string(), matched: true },
            ],
            match_count: 6,
        };

        assert_eq!(view.match_count, 6);
        assert_eq!(view.winning_numbers_display.len(), 6);
    }

    #[test]
    fn test_ticket_check_view_partial_match() {
        let view = TicketCheckView {
            contest_id: 2800,
            draw_date: "14/12/2024".to_string(),
            winning_numbers_display: vec![
                NumberDisplay { number: "05".to_string(), matched: true },
                NumberDisplay { number: "12".to_string(), matched: false },
                NumberDisplay { number: "23".to_string(), matched: true },
                NumberDisplay { number: "34".to_string(), matched: false },
                NumberDisplay { number: "45".to_string(), matched: true },
                NumberDisplay { number: "56".to_string(), matched: false },
            ],
            ticket_numbers_display: vec![
                NumberDisplay { number: "05".to_string(), matched: true },
                NumberDisplay { number: "10".to_string(), matched: false },
                NumberDisplay { number: "23".to_string(), matched: true },
                NumberDisplay { number: "30".to_string(), matched: false },
                NumberDisplay { number: "45".to_string(), matched: true },
                NumberDisplay { number: "60".to_string(), matched: false },
            ],
            match_count: 3,
        };

        assert_eq!(view.match_count, 3);
        assert_eq!(view.winning_numbers_display.iter().filter(|n| n.matched).count(), 3);
        assert_eq!(view.ticket_numbers_display.iter().filter(|n| n.matched).count(), 3);
    }

    #[test]
    fn test_ticket_check_view_no_match() {
        let view = TicketCheckView {
            contest_id: 2800,
            draw_date: "14/12/2024".to_string(),
            winning_numbers_display: vec![
                NumberDisplay { number: "05".to_string(), matched: false },
                NumberDisplay { number: "12".to_string(), matched: false },
                NumberDisplay { number: "23".to_string(), matched: false },
                NumberDisplay { number: "34".to_string(), matched: false },
                NumberDisplay { number: "45".to_string(), matched: false },
                NumberDisplay { number: "56".to_string(), matched: false },
            ],
            ticket_numbers_display: vec![
                NumberDisplay { number: "01".to_string(), matched: false },
                NumberDisplay { number: "02".to_string(), matched: false },
                NumberDisplay { number: "03".to_string(), matched: false },
                NumberDisplay { number: "04".to_string(), matched: false },
                NumberDisplay { number: "06".to_string(), matched: false },
                NumberDisplay { number: "07".to_string(), matched: false },
            ],
            match_count: 0,
        };

        assert_eq!(view.match_count, 0);
        assert!(view.winning_numbers_display.iter().all(|n| !n.matched));
    }

    #[test]
    fn test_index_template_render() {
        let template = IndexTemplate {
            game_type: "megasena".to_string(),
            is_loading: false,
            latest_result: Some(LatestResultView {
                contest_id: 2800,
                draw_date: "14/12/2024".to_string(),
                numbers: vec!["05".to_string(), "12".to_string(), "23".to_string(), "34".to_string(), "45".to_string(), "56".to_string()],
                prize_6_hits: "R$ 50.00 milhões".to_string(),
                winners_6_hits: 0,
                accumulated: true,
                next_prize_estimate: "R$ 60.00 milhões".to_string(),
            }),
            next_draw_date: "18/12/2024".to_string(),
            days_until_draw: 4,
        };

        let html = template.render();
        assert!(html.contains("2800"));
        assert!(html.contains("14/12/2024"));
    }

    #[test]
    fn test_index_template_render_no_data() {
        let template = IndexTemplate {
            game_type: "megasena".to_string(),
            is_loading: true,
            latest_result: None,
            next_draw_date: "18/12/2024".to_string(),
            days_until_draw: 4,
        };

        let html = template.render();
        assert!(html.contains("Sincronizando"));
    }

    #[test]
    fn test_history_template_render() {
        let results = vec![
            ResultView {
                contest_id: 2800,
                draw_date: "14/12/2024".to_string(),
                numbers: vec!["05".to_string(), "12".to_string(), "23".to_string(), "34".to_string(), "45".to_string(), "56".to_string()],
                prize_6_hits: "R$ 50.00 milhões".to_string(),
                winners_6_hits: 0,
                accumulated: true,
            },
            ResultView {
                contest_id: 2799,
                draw_date: "11/12/2024".to_string(),
                numbers: vec!["01".to_string(), "10".to_string(), "20".to_string(), "30".to_string(), "40".to_string(), "50".to_string()],
                prize_6_hits: "R$ 45.00 milhões".to_string(),
                winners_6_hits: 1,
                accumulated: false,
            },
        ];

        let template = HistoryTemplate {
            game_type: "megasena".to_string(),
            results,
            current_page: 1,
            total_pages: 100,
            total_results: 2800,
            search_query: String::new(),
        };

        let html = template.render();
        assert!(html.contains("2800"));
        assert!(html.contains("2799"));
    }

    #[test]
    fn test_history_template_empty() {
        let template = HistoryTemplate {
            game_type: "megasena".to_string(),
            results: vec![],
            current_page: 1,
            total_pages: 0,
            total_results: 0,
            search_query: "invalid".to_string(),
        };

        let html = template.render();
        assert!(html.contains("Nenhum resultado encontrado"));
    }

    #[test]
    fn test_statistics_template_render() {
        let summary = StatisticsSummary {
            total_contests: 2800,
            most_frequent: vec![
                NumberFrequency { number: 10, count: 300, percentage: 1.79 },
                NumberFrequency { number: 23, count: 295, percentage: 1.76 },
            ],
            least_frequent: vec![
                NumberFrequency { number: 55, count: 200, percentage: 1.19 },
            ],
            coldest_numbers: vec![
                ColdNumber { number: 42, contests_since_last: 20, last_contest: 2780 },
            ],
            hottest_numbers: vec![
                NumberFrequency { number: 7, count: 5, percentage: 4.17 },
            ],
            even_odd_ratio: (50.5, 49.5),
            high_low_ratio: (48.0, 52.0),
        };

        let template = StatisticsTemplate {
            game_type: "megasena".to_string(),
            max_number: 60,
            summary: Some(summary),
            heatmap: vec![
                HeatmapItem { number: "01".to_string(), count: 100, intensity: 0.6, intensity_pct: 50 },
                HeatmapItem { number: "02".to_string(), count: 150, intensity: 1.0, intensity_pct: 100 },
                HeatmapItem { number: "03".to_string(), count: 120, intensity: 0.76, intensity_pct: 70 },
            ],
            top_pairs: vec![
                PairItem { num1: "10".to_string(), num2: "23".to_string(), count: 50 },
                PairItem { num1: "05".to_string(), num2: "12".to_string(), count: 48 },
            ],
        };

        let html = template.render();
        assert!(html.contains("2800"));
        assert!(html.contains("Mapa de Calor"));
    }

    #[test]
    fn test_ticket_template_render() {
        let template = TicketTemplate {
            game_type: "megasena".to_string(),
            min_number: 1,
            max_number: 60,
            min_ticket_numbers: 6,
            max_ticket_numbers: 15,
            latest_contest: Some(2800),
            check_result: None,
            error: None,
        };

        let html = template.render();
        assert!(html.contains("Conferir Bilhete"));
        assert!(html.contains("2800"));
    }

    #[test]
    fn test_ticket_template_with_error() {
        let template = TicketTemplate {
            game_type: "megasena".to_string(),
            min_number: 1,
            max_number: 60,
            min_ticket_numbers: 6,
            max_ticket_numbers: 15,
            latest_contest: Some(2800),
            check_result: None,
            error: Some("Failed to read ticket".to_string()),
        };

        let html = template.render();
        assert!(html.contains("Failed to read ticket"));
    }

    #[test]
    fn test_ticket_template_with_result() {
        let template = TicketTemplate {
            game_type: "megasena".to_string(),
            min_number: 1,
            max_number: 60,
            min_ticket_numbers: 6,
            max_ticket_numbers: 15,
            latest_contest: Some(2800),
            check_result: Some(TicketCheckView {
                contest_id: 2800,
                draw_date: "14/12/2024".to_string(),
                winning_numbers_display: vec![
                    NumberDisplay { number: "05".to_string(), matched: true },
                    NumberDisplay { number: "12".to_string(), matched: false },
                    NumberDisplay { number: "23".to_string(), matched: true },
                    NumberDisplay { number: "34".to_string(), matched: false },
                    NumberDisplay { number: "45".to_string(), matched: true },
                    NumberDisplay { number: "56".to_string(), matched: false },
                ],
                ticket_numbers_display: vec![
                    NumberDisplay { number: "05".to_string(), matched: true },
                    NumberDisplay { number: "10".to_string(), matched: false },
                    NumberDisplay { number: "23".to_string(), matched: true },
                    NumberDisplay { number: "30".to_string(), matched: false },
                    NumberDisplay { number: "45".to_string(), matched: true },
                    NumberDisplay { number: "60".to_string(), matched: false },
                ],
                match_count: 3,
            }),
            error: None,
        };

        let html = template.render();
        assert!(html.contains("3 acertos"));
    }
}
