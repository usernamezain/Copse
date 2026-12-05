pub fn apply_transform(input: &str, mode: &str) -> Result<String, String> {
    match mode {
        "trim" => Ok(input.trim().to_string()),
        "uppercase" => Ok(input.to_uppercase()),
        "lowercase" => Ok(input.to_lowercase()),
        "titlecase" => {
            let mut out = String::with_capacity(input.len());
            let mut new_word = true;
            for ch in input.chars() {
                if ch.is_whitespace() {
                    new_word = true;
                    out.push(ch);
                } else if new_word {
                    for up in ch.to_uppercase() {
                        out.push(up);
                    }
                    new_word = false;
                } else {
                    for lo in ch.to_lowercase() {
                        out.push(lo);
                    }
                }
            }
            Ok(out)
        }
        "json_prettify" => {
            let val: serde_json::Value =
                serde_json::from_str(input.trim()).map_err(|e| format!("Invalid JSON: {e}"))?;
            serde_json::to_string_pretty(&val).map_err(|e| format!("Format failed: {e}"))
        }
        _ => Err(format!("Unknown transform mode: {mode}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transforms_work_as_expected() {
        assert_eq!(apply_transform("  hello  ", "trim").unwrap(), "hello");
        assert_eq!(apply_transform("hello", "uppercase").unwrap(), "HELLO");
        assert_eq!(apply_transform("HELLO", "lowercase").unwrap(), "hello");
        assert_eq!(
            apply_transform("hello copse world", "titlecase").unwrap(),
            "Hello Copse World"
        );
        assert_eq!(
            apply_transform("{\"a\":1}", "json_prettify").unwrap(),
            "{\n  \"a\": 1\n}"
        );
        assert!(apply_transform("not json", "json_prettify").is_err());
    }
}
