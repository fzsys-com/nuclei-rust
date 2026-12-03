//! Scan engine: load templates, execute against targets, match results.

use crate::template::{Template, HttpRequest};
use crate::matcher::{match_response, extract_response};
use reqwest::Client;
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct ScanResult {
    pub template_id: String,
    pub template_name: String,
    pub severity: String,
    pub url: String,
    pub matched: bool,
    pub extracts: Vec<String>,
    pub status: u16,
}

pub struct Engine {
    client: Client,
    templates: Vec<Template>,
}

impl Engine {
    pub fn new(templates: Vec<Template>, timeout: u64) -> Self {
        let client = Client::builder()
            .danger_accept_invalid_certs(true)
            .timeout(Duration::from_secs(timeout))
            .user_agent("nuclei-rust/0.1")
            .build()
            .unwrap();
        
        Self {
            client,
            templates,
        }
    }
    
    pub async fn scan(&self, target: &str) -> Vec<ScanResult> {
        let mut results = Vec::new();
        
        for template in &self.templates {
            for request in &template.http {
                let result = self.execute_request(target, template, request).await;
                results.push(result);
            }
        }
        
        results
    }
    
    async fn execute_request(
        &self,
        target: &str,
        template: &Template,
        request: &HttpRequest,
    ) -> ScanResult {
        let base_url = if target.starts_with("http") {
            target.trim_end_matches('/').to_string()
        } else {
            format!("http://{}", target.trim_end_matches('/'))
        };
        
        let path = request.path.as_ref().unwrap_or(&String::new()).clone();
        let url = if path.starts_with('/') {
            format!("{}{}", base_url, path)
        } else {
            format!("{}/{}", base_url, path)
        };
        
        let method = request.method.as_ref().unwrap_or(&String::from("GET")).to_uppercase();
        
        use reqwest::Method;
        let m = Method::from_bytes(method.as_bytes()).unwrap_or(Method::GET);
        let mut req = self.client.request(m, &url);
        
        if let Some(headers) = &request.headers {
            for (k, v) in headers {
                req = req.header(k, v);
            }
        }
        
        if let Some(body) = &request.body {
            req = req.body(body.clone());
        }
        
        let response = match req.send().await {
            Ok(r) => r,
            Err(_) => {
                return ScanResult {
                    template_id: template.id.clone(),
                    template_name: template.name.clone().unwrap_or_default(),
                    severity: template.severity.clone().unwrap_or_default(),
                    url,
                    matched: false,
                    extracts: Vec::new(),
                    status: 0,
                };
            }
        };
        
        let status = response.status().as_u16();
        
        let headers_map: HashMap<String, String> = response
            .headers()
            .iter()
            .filter_map(|(k, v)| {
                v.to_str().ok().map(|s| (k.to_string(), s.to_string()))
            })
            .collect();
        
        let body = response.text().await.unwrap_or_default();
        
        let empty_matchers: Vec<crate::template::Matcher> = Vec::new();
        let matchers = request.matchers.as_ref().unwrap_or(&empty_matchers);
        let matched = match_response(status, &body, &headers_map, matchers);
        
        let empty_extractors: Vec<crate::template::Extractor> = Vec::new();
        let extractors = request.extractors.as_ref().unwrap_or(&empty_extractors);
        let extracts = extract_response(&body, &headers_map, extractors);
        
        ScanResult {
            template_id: template.id.clone(),
            template_name: template.name.clone().unwrap_or_default(),
            severity: template.severity.clone().unwrap_or_default(),
            url,
            matched,
            extracts,
            status,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_engine_creation() {
        let engine = Engine::new(Vec::new(), 10);
        assert!(engine.templates.is_empty());
    }
}
