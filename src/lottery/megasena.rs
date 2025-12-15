use chrono::{Datelike, Duration, Local, NaiveDate, Timelike, Weekday};

/// Megasena draws happen on Wednesdays and Saturdays at 20:00 (Brasilia time)
pub fn get_next_draw_date() -> NaiveDate {
    let today = Local::now().date_naive();
    let weekday = today.weekday();

    let days_until_next = match weekday {
        Weekday::Sun => 3, // Wednesday
        Weekday::Mon => 2, // Wednesday
        Weekday::Tue => 1, // Wednesday
        Weekday::Wed => {
            // If before 20:00, it's today, otherwise Saturday
            let now = Local::now();
            if now.hour() < 20 {
                0
            } else {
                3
            }
        }
        Weekday::Thu => 2, // Saturday
        Weekday::Fri => 1, // Saturday
        Weekday::Sat => {
            // If before 20:00, it's today, otherwise Wednesday
            let now = Local::now();
            if now.hour() < 20 {
                0
            } else {
                4
            }
        }
    };

    today + Duration::days(days_until_next)
}

pub fn is_draw_day() -> bool {
    let today = Local::now().date_naive();
    matches!(today.weekday(), Weekday::Wed | Weekday::Sat)
}

pub fn is_draw_time_window() -> bool {
    if !is_draw_day() {
        return false;
    }

    let now = Local::now();
    let hour = now.hour();
    // Draw window: 19:00 to 22:00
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

pub fn days_until_draw() -> i64 {
    let next_draw = get_next_draw_date();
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
}

