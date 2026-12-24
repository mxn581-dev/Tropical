use regex::Regex;
use std::sync::LazyLock;
pub fn limit(s: &str, n: usize) -> String {
    if s.len() > n {
        format!("{}…", &s[..s.floor_char_boundary(n)])
    } else {
        s.to_owned()
    }
}
pub fn clean(s: &str) -> String {
    static SECRET: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)(?:\b(?:\w*(?:key|token|secret|password|passwd|authorization|cookie|credential)\w*)["']?\s*[:=]|bearer\s+|sk-[a-z0-9_-]{8}|gh[pousr]_|github_pat_|AKIA[A-Z0-9]{12}|https?://[^/\s]*:[^/\s]*@|-----BEGIN [^-\n]*PRIVATE KEY)[^\r\n]*"#).unwrap()
    });
    let s = s
        .chars()
        .filter(|c| {
            matches!(c, '\n' | '\t')
                || (!c.is_control() && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        })
        .collect::<String>();
    if s.contains("PRIVATE KEY-----") {
        return "[private material removed]".into();
    }
    SECRET.replace_all(&s, "[redacted]").into_owned()
}
#[test]
fn redact() {
    assert_eq!(clean("API_KEY=abc\nnext\x1b"), "[redacted]\nnext");
    assert!(!clean("Authorization: Bearer test").contains("test"))
}
