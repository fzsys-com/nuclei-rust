//! Output formatting for scan results.

use crate::engine::ScanResult;
use serde::Serialize;

#[derive(Serialize)]
pub struct OutputResult {
    pub template_id: String,
    pub template_name: String,
    pub severity: String,
    pub url: String,
    pub matched: bool,
    pub extracts: Vec<String>,
    pub status: u16,
}

pub fn format_plain(r: &ScanResult) -> String {
    let severity = if r.severity.is_empty() { "?" } else { &r.severity };
    format!(
        "[{}] {} {} [{}] [{}]",
        severity,
        r.template_id,
        r.url,
        r.status,
        r.template_name
    )
}

pub fn format_json(r: &ScanResult) -> String {
    let out = OutputResult {
        template_id: r.template_id.clone(),
        template_name: r.template_name.clone(),
        severity: r.severity.clone(),
        url: r.url.clone(),
        matched: r.matched,
        extracts: r.extracts.clone(),
        status: r.status,
    };
    serde_json::to_string(&out).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    fn test_result() -> ScanResult {
        ScanResult {
            template_id: "test".to_string(),
            template_name: "Test Template".to_string(),
            severity: "medium".to_string(),
            url: "http://example.com".to_string(),
            matched: true,
            extracts: vec!["found".to_string()],
            status: 200,
        }
    }
    
    #[test]
    fn test_format_plain() {
        let s = format_plain(&test_result());
        assert!(s.contains("medium"));
        assert!(s.contains("test"));
        assert!(s.contains("http://example.com"));
    }
    
    #[test]
    fn test_format_json() {
        let s = format_json(&test_result());
        assert!(s.contains("\"template_id\""));
        assert!(s.contains("test"));
    }
}
