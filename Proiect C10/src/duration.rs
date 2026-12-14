use std::time::Duration;

/// Parsează o durată în format uman (ex: "30s", "1m", "1h", "1h30m", "500ms").
pub fn parse_duration(input: &str) -> Result<Duration, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Durata nu poate fi goală.".to_string());
    }

    let mut chars = trimmed.chars().peekable();
    let mut total = Duration::ZERO;

    while chars.peek().is_some() {
        while matches!(chars.peek(), Some(c) if c.is_whitespace()) {
            chars.next();
        }

        if chars.peek().is_none() {
            break;
        }

        // Citim valoarea numerică
        let mut num_str = String::new();
        while let Some(&c) = chars.peek() {
            if c.is_ascii_digit() {
                num_str.push(c);
                chars.next();
            } else {
                break;
            }
        }

        if num_str.is_empty() {
            return Err(format!(
                "Format invalid pentru durată: '{input}'. Exemple valide: 30s, 1m, 1h, 1h30m."
            ));
        }

        let value: u64 = num_str
            .parse()
            .map_err(|_| format!("Valoare numerică prea mare: '{num_str}'."))?;

        // Citim unitatea de timp
        let mut unit = String::new();
        while let Some(&c) = chars.peek() {
            if c.is_ascii_alphabetic() {
                unit.push(c.to_ascii_lowercase());
                chars.next();
            } else {
                break;
            }
        }

        if unit.is_empty() {
            return Err(format!(
                "Lipsește unitatea de timp după '{num_str}' (folosește ms, s, m, h sau d)."
            ));
        }

        let part = match unit.as_str() {
            "ms" => Duration::from_millis(value),
            "s" | "sec" | "secs" => Duration::from_secs(value),
            "m" | "min" | "mins" => {
                let secs = value
                    .checked_mul(60)
                    .ok_or_else(|| "Durata specificată depășește limita maximă.".to_string())?;
                Duration::from_secs(secs)
            }
            "h" | "hr" | "hrs" => {
                let secs = value
                    .checked_mul(3600)
                    .ok_or_else(|| "Durata specificată depășește limita maximă.".to_string())?;
                Duration::from_secs(secs)
            }
            "d" | "day" | "days" => {
                let secs = value
                    .checked_mul(86_400)
                    .ok_or_else(|| "Durata specificată depășește limita maximă.".to_string())?;
                Duration::from_secs(secs)
            }
            _ => {
                return Err(format!(
                    "Unitate de timp necunoscută: '{unit}'. Folosește ms, s, m, h sau d."
                ));
            }
        };

        total = total
            .checked_add(part)
            .ok_or_else(|| "Durata totală depășește limita maximă.".to_string())?;
    }

    Ok(total)
}

/// Formatează o durată ca HH:MM:SS pentru afișare în terminal.
pub fn format_duration(duration: Duration) -> String {
    let total_secs = duration.as_secs() + u64::from(duration.subsec_nanos() > 0);
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;
    format!("{hours:02}:{mins:02}:{secs:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_units() {
        assert_eq!(parse_duration("500ms").unwrap(), Duration::from_millis(500));
        assert_eq!(parse_duration("45s").unwrap(), Duration::from_secs(45));
        assert_eq!(parse_duration("1m").unwrap(), Duration::from_secs(60));
        assert_eq!(parse_duration("1h").unwrap(), Duration::from_secs(3600));
        assert_eq!(parse_duration("1d").unwrap(), Duration::from_secs(86_400));
    }

    #[test]
    fn test_combined_units() {
        assert_eq!(parse_duration("1h30m").unwrap(), Duration::from_secs(5400));
        assert_eq!(
            parse_duration("1h 2m 3s").unwrap(),
            Duration::from_secs(3723)
        );
    }

    #[test]
    fn test_invalid_inputs() {
        assert!(parse_duration("").is_err());
        assert!(parse_duration("10").is_err());
        assert!(parse_duration("10x").is_err());
        assert!(parse_duration("-5s").is_err());
        assert!(parse_duration("abc").is_err());
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(Duration::from_secs(0)), "00:00:00");
        assert_eq!(format_duration(Duration::from_secs(65)), "00:01:05");
        assert_eq!(format_duration(Duration::from_secs(3661)), "01:01:01");
    }
}
