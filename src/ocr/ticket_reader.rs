use anyhow::{Context, Result};
use image::{DynamicImage, GrayImage, ImageBuffer, Luma};
use leptess::LepTess;
use std::path::Path;
use tracing::info;

#[derive(Debug, Clone)]
pub struct TicketData {
    pub numbers: Vec<u8>,
    pub contest_id: Option<i64>,
}

pub struct TicketReader {
    tesseract: LepTess,
}

impl TicketReader {
    pub fn new() -> Result<Self> {
        let tesseract = LepTess::new(None, "por")
            .or_else(|_| LepTess::new(None, "eng"))
            .context("Failed to initialize Tesseract OCR")?;

        Ok(Self { tesseract })
    }

    pub fn read_from_bytes_for_game(&mut self, image_data: &[u8], max_number: u8, max_count: usize) -> Result<TicketData> {
        let img = image::load_from_memory(image_data).context("Failed to load image")?;

        let processed = self.preprocess_image(&img);

        let temp_path = std::env::temp_dir().join(format!("lottery_ticket_{}.png", uuid::Uuid::new_v4()));
        processed.save(&temp_path)?;

        self.tesseract
            .set_image(&temp_path)
            .context("Failed to set image for OCR")?;

        let text = self
            .tesseract
            .get_utf8_text()
            .context("Failed to extract text")?;

        info!("OCR extracted text: {}", text);

        let numbers = self.extract_lottery_numbers(&text, max_number, max_count);
        let contest_id = self.extract_contest_number(&text);

        let _ = std::fs::remove_file(&temp_path);

        Ok(TicketData {
            numbers,
            contest_id,
        })
    }

    pub fn read_from_bytes(&mut self, image_data: &[u8]) -> Result<TicketData> {
        self.read_from_bytes_for_game(image_data, 60, 15)
    }

    pub fn read_numbers_from_bytes(&mut self, image_data: &[u8]) -> Result<Vec<u8>> {
        let data = self.read_from_bytes(image_data)?;
        Ok(data.numbers)
    }

    pub fn read_from_file<P: AsRef<Path>>(&mut self, path: P) -> Result<TicketData> {
        let image_data = std::fs::read(path.as_ref())?;
        self.read_from_bytes(&image_data)
    }

    fn preprocess_image(&self, img: &DynamicImage) -> GrayImage {
        let gray = img.to_luma8();
        let thresholded = self.adaptive_threshold(&gray);
        thresholded
    }

    fn adaptive_threshold(&self, img: &GrayImage) -> GrayImage {
        let (width, height) = img.dimensions();
        let mut output: GrayImage = ImageBuffer::new(width, height);

        let threshold = self.calculate_otsu_threshold(img);

        for y in 0..height {
            for x in 0..width {
                let pixel = img.get_pixel(x, y);
                let value = if pixel[0] > threshold { 255 } else { 0 };
                output.put_pixel(x, y, Luma([value]));
            }
        }

        output
    }

    fn calculate_otsu_threshold(&self, img: &GrayImage) -> u8 {
        let mut histogram = [0u32; 256];
        let (width, height) = img.dimensions();
        let total_pixels = (width * height) as f64;

        for pixel in img.pixels() {
            histogram[pixel[0] as usize] += 1;
        }

        let mut sum = 0.0;
        for (i, &count) in histogram.iter().enumerate() {
            sum += i as f64 * count as f64;
        }

        let mut sum_b = 0.0;
        let mut w_b = 0.0;
        let mut max_variance = 0.0;
        let mut threshold = 0u8;

        for (i, &count) in histogram.iter().enumerate() {
            w_b += count as f64;
            if w_b == 0.0 {
                continue;
            }

            let w_f = total_pixels - w_b;
            if w_f == 0.0 {
                break;
            }

            sum_b += i as f64 * count as f64;

            let m_b = sum_b / w_b;
            let m_f = (sum - sum_b) / w_f;

            let variance = w_b * w_f * (m_b - m_f) * (m_b - m_f);

            if variance > max_variance {
                max_variance = variance;
                threshold = i as u8;
            }
        }

        threshold
    }

    fn extract_lottery_numbers(&self, text: &str, max_number: u8, max_count: usize) -> Vec<u8> {
        let mut numbers = Vec::new();

        let number_regex = regex::Regex::new(r"\b(\d{1,2})\b").unwrap();

        for cap in number_regex.captures_iter(text) {
            if let Ok(num) = cap[1].parse::<u8>() {
                if num >= 1 && num <= max_number && !numbers.contains(&num) {
                    numbers.push(num);
                }
            }
        }

        numbers.sort();
        numbers.truncate(max_count);

        info!("Extracted lottery numbers: {:?}", numbers);
        numbers
    }

    fn extract_contest_number(&self, text: &str) -> Option<i64> {
        let contest_patterns = vec![
            r"(?i)concurso\s*:?\s*(\d{1,5})",
            r"(?i)numero\s*:?\s*(\d{1,5})",
            r"\b(\d{4,5})\b",
        ];

        for pattern in contest_patterns {
            if let Ok(re) = regex::Regex::new(pattern) {
                if let Some(cap) = re.captures(text) {
                    if let Some(contest_str) = cap.get(1) {
                        if let Ok(contest_id) = contest_str.as_str().parse::<i64>() {
                            if contest_id >= 1 && contest_id <= 99999 {
                                info!("Extracted contest number: {}", contest_id);
                                return Some(contest_id);
                            }
                        }
                    }
                }
            }
        }

        info!("No contest number found in ticket");
        None
    }
}

impl Default for TicketReader {
    fn default() -> Self {
        Self::new().expect("Failed to create TicketReader")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_lottery_numbers_megasena() {
        let reader = TicketReader::new().unwrap();
        let text = "MEGA-SENA\n05 12 23 34 45 56\nConcurso: 2800";
        let numbers = reader.extract_lottery_numbers(text, 60, 15);
        assert_eq!(numbers, vec![5, 12, 23, 34, 45, 56]);
    }

    #[test]
    fn test_extract_lottery_numbers_lotofacil() {
        let reader = TicketReader::new().unwrap();
        let text = "LOTOFACIL\n01 03 05 07 09 10 11 13 15 17 18 19 20 22 25";
        let numbers = reader.extract_lottery_numbers(text, 25, 20);
        assert_eq!(numbers, vec![1, 3, 5, 7, 9, 10, 11, 13, 15, 17, 18, 19, 20, 22, 25]);
    }

    #[test]
    fn test_extract_lottery_numbers_lotofacil_filters_high_numbers() {
        let reader = TicketReader::new().unwrap();
        let text = "01 05 10 15 20 25 30 40 50 60";
        let numbers = reader.extract_lottery_numbers(text, 25, 20);
        assert_eq!(numbers, vec![1, 5, 10, 15, 20, 25]);
    }
}
