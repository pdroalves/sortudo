#[cfg(test)]
mod tests {
    use regex::Regex;

    // Test the number extraction logic without requiring Tesseract
    fn extract_lottery_numbers(text: &str) -> Vec<u8> {
        let mut numbers = Vec::new();
        let number_regex = Regex::new(r"\b(0?[1-9]|[1-5][0-9]|60)\b").unwrap();

        for cap in number_regex.captures_iter(text) {
            if let Ok(num) = cap[1].parse::<u8>() {
                if num >= 1 && num <= 60 && !numbers.contains(&num) {
                    numbers.push(num);
                }
            }
        }

        numbers.sort();
        numbers.truncate(15);
        numbers
    }

    #[test]
    fn test_extract_numbers_standard_format() {
        let text = "MEGA-SENA\n05 12 23 34 45 56\nConcurso: 2800";
        let numbers = extract_lottery_numbers(text);
        assert_eq!(numbers, vec![5, 12, 23, 34, 45, 56]);
    }

    #[test]
    fn test_extract_numbers_with_leading_zeros() {
        let text = "01 02 03 04 05 06";
        let numbers = extract_lottery_numbers(text);
        assert_eq!(numbers, vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn test_extract_numbers_mixed_format() {
        let text = "Numeros: 5-12-23-34-45-56";
        let numbers = extract_lottery_numbers(text);
        assert_eq!(numbers, vec![5, 12, 23, 34, 45, 56]);
    }

    #[test]
    fn test_extract_numbers_with_noise() {
        let text = "CAIXA ECONOMICA FEDERAL\nMEGA-SENA\n123456789\n10 20 30 40 50 60\nValor: R$ 5,00";
        let numbers = extract_lottery_numbers(text);
        // Should extract valid Megasena numbers (1-60)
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
        let numbers = extract_lottery_numbers(text);
        // Should only contain valid numbers 1-60
        assert!(!numbers.contains(&0));
        assert!(!numbers.contains(&61));
        assert!(!numbers.contains(&70));
        assert!(!numbers.contains(&100));
        assert!(numbers.contains(&5));
        assert!(numbers.contains(&10));
        assert!(numbers.contains(&15));
    }

    #[test]
    fn test_extract_numbers_no_duplicates() {
        let text = "10 10 20 20 30 30 40 40 50 50 60 60";
        let numbers = extract_lottery_numbers(text);
        // Should have no duplicates
        let unique_count = numbers.len();
        let mut sorted = numbers.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(unique_count, sorted.len());
    }

    #[test]
    fn test_extract_numbers_max_15() {
        let text = "1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20";
        let numbers = extract_lottery_numbers(text);
        // Should be limited to 15 numbers max
        assert!(numbers.len() <= 15);
    }

    #[test]
    fn test_extract_numbers_empty_text() {
        let text = "";
        let numbers = extract_lottery_numbers(text);
        assert!(numbers.is_empty());
    }

    #[test]
    fn test_extract_numbers_no_valid_numbers() {
        let text = "MEGA-SENA Concurso especial de fim de ano";
        let numbers = extract_lottery_numbers(text);
        assert!(numbers.is_empty());
    }

    #[test]
    fn test_extract_numbers_boundary_values() {
        let text = "1 30 31 60";
        let numbers = extract_lottery_numbers(text);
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
        let numbers = extract_lottery_numbers(text);
        assert!(numbers.contains(&5));
        assert!(numbers.contains(&12));
        assert!(numbers.contains(&23));
        assert!(numbers.contains(&34));
        assert!(numbers.contains(&45));
        assert!(numbers.contains(&56));
    }

    #[test]
    fn test_extract_numbers_bolao_ticket() {
        // Bolão tickets can have up to 15 numbers
        let text = "BOLAO: 01 05 10 15 20 25 30 35 40 45 50 55 58 59 60";
        let numbers = extract_lottery_numbers(text);
        assert_eq!(numbers.len(), 15);
    }
}

