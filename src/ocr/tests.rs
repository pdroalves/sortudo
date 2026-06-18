#[cfg(test)]
mod tests {
    use regex::Regex;

    fn extract_lottery_numbers(text: &str, max_number: u8, max_count: usize) -> Vec<u8> {
        let mut numbers = Vec::new();
        let number_regex = Regex::new(r"\b(\d{1,2})\b").unwrap();

        for cap in number_regex.captures_iter(text) {
            if let Ok(num) = cap[1].parse::<u8>() {
                if num >= 1 && num <= max_number && !numbers.contains(&num) {
                    numbers.push(num);
                }
            }
        }

        numbers.sort();
        numbers.truncate(max_count);
        numbers
    }

    #[test]
    fn test_extract_numbers_standard_format() {
        let text = "MEGA-SENA\n05 12 23 34 45 56\nConcurso: 2800";
        let numbers = extract_lottery_numbers(text, 60, 15);
        assert_eq!(numbers, vec![5, 12, 23, 34, 45, 56]);
    }

    #[test]
    fn test_extract_numbers_with_leading_zeros() {
        let text = "01 02 03 04 05 06";
        let numbers = extract_lottery_numbers(text, 60, 15);
        assert_eq!(numbers, vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn test_extract_numbers_mixed_format() {
        let text = "Numeros: 5-12-23-34-45-56";
        let numbers = extract_lottery_numbers(text, 60, 15);
        assert_eq!(numbers, vec![5, 12, 23, 34, 45, 56]);
    }

    #[test]
    fn test_extract_numbers_with_noise() {
        let text = "CAIXA ECONOMICA FEDERAL\nMEGA-SENA\n123456789\n10 20 30 40 50 60\nValor: R$ 5,00";
        let numbers = extract_lottery_numbers(text, 60, 15);
        assert!(numbers.contains(&10));
        assert!(numbers.contains(&20));
        assert!(numbers.contains(&30));
        assert!(numbers.contains(&40));
        assert!(numbers.contains(&50));
        assert!(numbers.contains(&60));
    }

    #[test]
    fn test_extract_numbers_ignores_out_of_range() {
        let text = "Numbers: 0 61 70 100 5 10 15";
        let numbers = extract_lottery_numbers(text, 60, 15);
        assert!(!numbers.contains(&0));
        assert!(!numbers.contains(&61));
        assert!(!numbers.contains(&70));
        assert!(numbers.contains(&5));
        assert!(numbers.contains(&10));
        assert!(numbers.contains(&15));
    }

    #[test]
    fn test_extract_numbers_no_duplicates() {
        let text = "10 10 20 20 30 30 40 40 50 50 60 60";
        let numbers = extract_lottery_numbers(text, 60, 15);
        let unique_count = numbers.len();
        let mut sorted = numbers.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(unique_count, sorted.len());
    }

    #[test]
    fn test_extract_numbers_max_15() {
        let text = "1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20";
        let numbers = extract_lottery_numbers(text, 60, 15);
        assert!(numbers.len() <= 15);
    }

    #[test]
    fn test_extract_numbers_empty_text() {
        let text = "";
        let numbers = extract_lottery_numbers(text, 60, 15);
        assert!(numbers.is_empty());
    }

    #[test]
    fn test_extract_numbers_no_valid_numbers() {
        let text = "MEGA-SENA Concurso especial de fim de ano";
        let numbers = extract_lottery_numbers(text, 60, 15);
        assert!(numbers.is_empty());
    }

    #[test]
    fn test_extract_numbers_boundary_values() {
        let text = "1 30 31 60";
        let numbers = extract_lottery_numbers(text, 60, 15);
        assert_eq!(numbers, vec![1, 30, 31, 60]);
    }

    #[test]
    fn test_extract_numbers_typical_ticket() {
        let text = r#"
            CAIXA ECONOMICA FEDERAL
            MEGA-SENA
            Concurso 2800 - 14/12/2024

            JOGO 01
            05 - 12 - 23 - 34 - 45 - 56

            Valor: R$ 5,00
            Codigo: 123.456.789
        "#;
        let numbers = extract_lottery_numbers(text, 60, 15);
        assert!(numbers.contains(&5));
        assert!(numbers.contains(&12));
        assert!(numbers.contains(&23));
        assert!(numbers.contains(&34));
        assert!(numbers.contains(&45));
        assert!(numbers.contains(&56));
    }

    #[test]
    fn test_extract_numbers_bolao_ticket() {
        let text = "BOLAO: 01 05 10 15 20 25 30 35 40 45 50 55 58 59 60";
        let numbers = extract_lottery_numbers(text, 60, 15);
        assert_eq!(numbers.len(), 15);
    }

    // LotoFácil-specific tests

    #[test]
    fn test_extract_numbers_lotofacil_standard() {
        let text = "LOTOFACIL\n01 03 05 07 09 10 11 13 15 17 18 19 20 22 25";
        let numbers = extract_lottery_numbers(text, 25, 20);
        assert_eq!(numbers, vec![1, 3, 5, 7, 9, 10, 11, 13, 15, 17, 18, 19, 20, 22, 25]);
    }

    #[test]
    fn test_extract_numbers_lotofacil_filters_high() {
        let text = "01 05 10 15 20 25 30 40 50 60";
        let numbers = extract_lottery_numbers(text, 25, 20);
        assert_eq!(numbers, vec![1, 5, 10, 15, 20, 25]);
    }

    #[test]
    fn test_extract_numbers_lotofacil_max_20() {
        let text = "1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25";
        let numbers = extract_lottery_numbers(text, 25, 20);
        assert_eq!(numbers.len(), 20);
    }

    #[test]
    fn test_extract_numbers_lotofacil_boundary() {
        let text = "1 12 13 25 26";
        let numbers = extract_lottery_numbers(text, 25, 20);
        assert_eq!(numbers, vec![1, 12, 13, 25]);
        assert!(!numbers.contains(&26));
    }
}
