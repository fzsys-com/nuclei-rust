//! Matchers: compare response against template conditions.

use crate::template::{Matcher as TemplateMatcher, Extractor as TemplateExtractor};
use regex::Regex;

pub fn match_response(
    status: u16,
    body: &str,
    _headers: &std::collections::HashMap<String, String>,
    matchers: &[TemplateMatcher],
) -> bool {
    for m in matchers {
        match m.kind.as_str() {
            "status" => {
                if let Some(codes) = &m.status_code {
                    for code in codes {
                        if code == &status.to_string() {
                            return true;
                        }
                    }
                }
            }
            "word" => {
                if let Some(words) = &m.words {
                    for word in words {
                        if body.to_lowercase().contains(&word.to_lowercase()) {
                            return true;
                        }
                    }
                }
                if let Some(word) = &m.word {
                    if body.to_lowercase().contains(&word.to_lowercase()) {
                        return true;
                    }
                }
            }
            "regex" => {
                if let Some(regexes) = &m.regex {
                    for pattern in regexes {
                        if let Ok(re) = Regex::new(pattern) {
                            if re.is_match(body) {
                                return true;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    false
}

pub fn extract_response(
    body: &str,
    _headers: &std::collections::HashMap<String, String>,
    extractors: &[TemplateExtractor],
) -> Vec<String> {
    let mut results = Vec::new();
    
    for e in extractors {
        match e.kind.as_str() {
            "regex" => {
                if let Some(regexes) = &e.regex {
                    for pattern in regexes {
                        if let Ok(re) = Regex::new(pattern) {
                            if let Some(caps) = re.captures(body) {
                                for i in 0..caps.len() {
                                    if let Some(m) = caps.get(i) {
                                        results.push(m.as_str().to_string());
                                    }
                                }
                            }
                        }
                    }
                }
            }
            "word" => {
                if let Some(word) = &e.word {
                    if body.to_lowercase().contains(&word.to_lowercase()) {
                        results.push(word.clone());
                    }
                }
            }
            _ => {}
        }
    }
    
    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::template::{Matcher, Extractor};
    use std::collections::HashMap;
    
    #[test]
    fn test_match_status() {
        let matchers = vec![Matcher {
            kind: "status".to_string(),
            status_code: Some(vec!["200".to_string()]),
            words: None,
            regex: None,
            word: None,
            part: None,
        }];
        let result = match_response(200, "ok", &HashMap::new(), &matchers);
        assert!(result);
    }
    
    #[test]
    fn test_match_word() {
        let matchers = vec![Matcher {
            kind: "word".to_string(),
            status_code: None,
            words: Some(vec!["hello".to_string()]),
            regex: None,
            word: None,
            part: None,
        }];
        let result = match_response(200, "Hello World", &HashMap::new(), &matchers);
        assert!(result);
    }
    
    #[test]
    fn test_no_match() {
        let matchers = vec![Matcher {
            kind: "word".to_string(),
            status_code: None,
            words: Some(vec!["hello".to_string()]),
            regex: None,
            word: None,
            part: None,
        }];
        let result = match_response(200, "Goodbye", &HashMap::new(), &matchers);
        assert!(!result);
    }
}
