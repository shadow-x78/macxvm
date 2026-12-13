// MacXVM - guest shell command quoting (Apache-2.0)
// https://github.com/shadow-x78/macxvm

pub fn quote(value: &str) -> String {
    if value.is_empty() {
        return "''".to_string();
    }
    if value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'/' | b':' | b'@'))
    {
        return value.to_string();
    }
    format!("'{}'", value.replace('\'', r#"'\''"#))
}

pub fn launch_app(bundle_id: &str) -> String {
    format!("open -b {}", quote(bundle_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_arguments_stay_bare() {
        assert_eq!(quote("com.apple.Safari"), "com.apple.Safari");
        assert_eq!(
            quote("/Applications/Safari.app"),
            "/Applications/Safari.app"
        );
    }

    #[test]
    fn spaces_and_quotes_are_escaped() {
        assert_eq!(quote("Start Page"), "'Start Page'");
        assert_eq!(quote("it's"), r#"'it'\''s'"#);
        assert_eq!(quote(""), "''");
    }

    #[test]
    fn launch_by_bundle_uses_open() {
        assert_eq!(launch_app("com.apple.Safari"), "open -b com.apple.Safari");
    }
}
