use chrono::{Datelike, Duration, Local, NaiveDate, Timelike, Weekday};

use crate::db::GameType;

fn draw_weekdays(game_type: GameType) -> &'static [Weekday] {
    match game_type {
        GameType::Megasena => &[Weekday::Wed, Weekday::Sat],
        GameType::Lotofacil => &[Weekday::Mon, Weekday::Wed, Weekday::Fri],
    }
}

pub fn get_next_draw_date(game_type: GameType) -> NaiveDate {
    let now = Local::now();
    let today = now.date_naive();
    let weekday = today.weekday();
    let draw_days = draw_weekdays(game_type);

    if draw_days.contains(&weekday) && now.hour() < 20 {
        return today;
    }

    for offset in 1..=7 {
        let candidate = today + Duration::days(offset);
        if draw_days.contains(&candidate.weekday()) {
            return candidate;
        }
    }

    today + Duration::days(1)
}

pub fn is_draw_day(game_type: GameType) -> bool {
    let today = Local::now().date_naive();
    draw_weekdays(game_type).contains(&today.weekday())
}

pub fn is_draw_time_window(game_type: GameType) -> bool {
    if !is_draw_day(game_type) {
        return false;
    }

    let now = Local::now();
    let hour = now.hour();
    (19..=22).contains(&hour)
}

pub fn format_prize(value: f64) -> String {
    if value >= 1_000_000.0 {
        format!("R$ {:.2} milhões", value / 1_000_000.0)
    } else if value >= 1_000.0 {
        format!("R$ {:.2} mil", value / 1_000.0)
    } else {
        format!("R$ {:.2}", value)
    }
}

pub fn format_date_brazilian(date: NaiveDate) -> String {
    date.format("%d/%m/%Y").to_string()
}

pub fn days_until_draw(game_type: GameType) -> i64 {
    let next_draw = get_next_draw_date(game_type);
    let today = Local::now().date_naive();
    (next_draw - today).num_days()
}

pub fn check_ticket_numbers(winning_numbers: &[u8], ticket_numbers: &[u8]) -> Vec<u8> {
    ticket_numbers
        .iter()
        .filter(|n| winning_numbers.contains(n))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_ticket_numbers() {
        let winning = vec![1, 10, 20, 30, 40, 50];
        let ticket = vec![1, 5, 10, 15, 20, 25];

        let matches = check_ticket_numbers(&winning, &ticket);
        assert_eq!(matches, vec![1, 10, 20]);
    }

    #[test]
    fn test_format_prize() {
        assert_eq!(format_prize(150_000_000.0), "R$ 150.00 milhões");
        assert_eq!(format_prize(50_000.0), "R$ 50.00 mil");
        assert_eq!(format_prize(500.0), "R$ 500.00");
    }

    #[test]
    fn test_get_next_draw_date_megasena_is_wed_or_sat() {
        let next_draw = get_next_draw_date(GameType::Megasena);
        let weekday = next_draw.weekday();
        assert!(
            weekday == Weekday::Wed || weekday == Weekday::Sat,
            "Megasena next draw should be Wed or Sat, got {:?}",
            weekday
        );
    }

    #[test]
    fn test_get_next_draw_date_lotofacil_is_mon_wed_fri() {
        let next_draw = get_next_draw_date(GameType::Lotofacil);
        let weekday = next_draw.weekday();
        assert!(
            weekday == Weekday::Mon || weekday == Weekday::Wed || weekday == Weekday::Fri,
            "LotoFácil next draw should be Mon, Wed, or Fri, got {:?}",
            weekday
        );
    }

    #[test]
    fn test_get_next_draw_date_is_in_future_or_today() {
        let today = Local::now().date_naive();
        assert!(get_next_draw_date(GameType::Megasena) >= today);
        assert!(get_next_draw_date(GameType::Lotofacil) >= today);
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
