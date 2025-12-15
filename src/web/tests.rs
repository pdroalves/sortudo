#[cfg(test)]
mod tests {
    use super::super::templates::*;
    use crate::db::{NumberFrequency, ColdNumber, StatisticsSummary};

    #[test]
    fn test_latest_result_view_creation() {
        let view = LatestResultView {
            contest_id: 2800,
            draw_date: "14/12/2024".to_string(),
            numbers: vec![5, 12, 23, 34, 45, 56],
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
            numbers: vec![1, 10, 20, 30, 40, 50],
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
            winning_numbers: vec![5, 12, 23, 34, 45, 56],
            ticket_numbers: vec![5, 12, 23, 34, 45, 56],
            matched_numbers: vec![5, 12, 23, 34, 45, 56],
            match_count: 6,
        };

        assert_eq!(view.match_count, 6);
        assert_eq!(view.matched_numbers.len(), 6);
    }

    #[test]
    fn test_ticket_check_view_partial_match() {
        let view = TicketCheckView {
            contest_id: 2800,
            draw_date: "14/12/2024".to_string(),
            winning_numbers: vec![5, 12, 23, 34, 45, 56],
            ticket_numbers: vec![5, 10, 23, 30, 45, 60],
            matched_numbers: vec![5, 23, 45],
            match_count: 3,
        };

        assert_eq!(view.match_count, 3);
        assert!(view.matched_numbers.contains(&5));
        assert!(view.matched_numbers.contains(&23));
        assert!(view.matched_numbers.contains(&45));
    }

    #[test]
    fn test_ticket_check_view_no_match() {
        let view = TicketCheckView {
            contest_id: 2800,
            draw_date: "14/12/2024".to_string(),
            winning_numbers: vec![5, 12, 23, 34, 45, 56],
            ticket_numbers: vec![1, 2, 3, 4, 6, 7],
            matched_numbers: vec![],
            match_count: 0,
        };

        assert_eq!(view.match_count, 0);
        assert!(view.matched_numbers.is_empty());
    }

    #[test]
    fn test_index_template_render() {
        let template = IndexTemplate {
            latest_result: Some(LatestResultView {
                contest_id: 2800,
                draw_date: "14/12/2024".to_string(),
                numbers: vec![5, 12, 23, 34, 45, 56],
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
            latest_result: None,
            next_draw_date: "18/12/2024".to_string(),
            days_until_draw: 4,
        };

        let html = template.render();
        assert!(html.contains("Carregando dados"));
    }

    #[test]
    fn test_history_template_render() {
        let results = vec![
            ResultView {
                contest_id: 2800,
                draw_date: "14/12/2024".to_string(),
                numbers: vec![5, 12, 23, 34, 45, 56],
                prize_6_hits: "R$ 50.00 milhões".to_string(),
                winners_6_hits: 0,
                accumulated: true,
            },
            ResultView {
                contest_id: 2799,
                draw_date: "11/12/2024".to_string(),
                numbers: vec![1, 10, 20, 30, 40, 50],
                prize_6_hits: "R$ 45.00 milhões".to_string(),
                winners_6_hits: 1,
                accumulated: false,
            },
        ];

        let template = HistoryTemplate {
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
            summary: Some(summary),
            heatmap: vec![(1, 100), (2, 150), (3, 120)],
            top_pairs: vec![((10, 23), 50), ((5, 12), 48)],
        };

        let html = template.render();
        assert!(html.contains("2800"));
        assert!(html.contains("Mapa de Calor"));
    }

    #[test]
    fn test_ticket_template_render() {
        let template = TicketTemplate {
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
            latest_contest: Some(2800),
            check_result: None,
            error: Some("Failed to read ticket".to_string()),
        };

        let html = template.render();
        assert!(html.contains("Failed to read ticket"));
        assert!(html.contains("Erro ao processar"));
    }

    #[test]
    fn test_ticket_template_with_result() {
        let template = TicketTemplate {
            latest_contest: Some(2800),
            check_result: Some(TicketCheckView {
                contest_id: 2800,
                draw_date: "14/12/2024".to_string(),
                winning_numbers: vec![5, 12, 23, 34, 45, 56],
                ticket_numbers: vec![5, 10, 23, 30, 45, 60],
                matched_numbers: vec![5, 23, 45],
                match_count: 3,
            }),
            error: None,
        };

        let html = template.render();
        assert!(html.contains("3 acertos"));
    }
}

