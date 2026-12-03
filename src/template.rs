//! Template parsing: load YAML templates and extract matchers/extractors.

use serde::Deserialize;
use serde_yaml::Value;
use std::fs;

#[derive(Debug, Clone, Deserialize)]
pub struct Template {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub severity: Option<String>,
    pub tags: Option<Vec<String>>,
    pub http: Vec<HttpRequest>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HttpRequest {
    pub path: Option<String>,
    pub method: Option<String>,
    pub headers: Option<std::collections::HashMap<String, String>>,
    pub body: Option<String>,
    pub matchers: Option<Vec<Matcher>>,
    pub extractors: Option<Vec<Extractor>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Matcher {
    #[serde(rename = "type")]
    pub kind: String,
    pub status_code: Option<Vec<String>>,
    pub words: Option<Vec<String>>,
    pub regex: Option<Vec<String>>,
    pub word: Option<String>,
    pub part: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Extractor {
    #[serde(rename = "type")]
    pub kind: String,
    pub regex: Option<Vec<String>>,
    pub word: Option<String>,
    pub part: Option<String>,
    #[serde(rename = "groups")]
    pub groups: Option<Vec<String>>,
}

impl Template {
    pub fn from_yaml(content: &str) -> anyhow::Result<Self> {
        let v: Value = serde_yaml::from_str(content)?;
        
        let id = v.get("id")
            .and_then(|x| x.as_str())
            .ok_or_else(|| anyhow::anyhow!("Template missing 'id'"))?
            .to_string();
        
        let name = v.get("name").and_then(|x| x.as_str()).map(|s| s.to_string());
        let description = v.get("description").and_then(|x| x.as_str()).map(|s| s.to_string());
        let severity = v.get("severity").and_then(|x| x.as_str()).map(|s| s.to_string());
        let tags = v.get("tags")
            .and_then(|x| x.as_sequence())
            .map(|seq| seq.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect::<Vec<_>>());
        
        let http = v.get("requests")
            .and_then(|x| x.as_sequence())
            .map(|seq| {
                seq.iter().filter_map(|req| {
                    let r = req.as_mapping()?;
                    let path = r.get("path").and_then(|x| x.as_str()).map(|s| s.to_string());
                    let method = r.get("method").and_then(|x| x.as_str()).map(|s| s.to_string());
                    let headers = r.get("headers")
                        .and_then(|x| x.as_mapping())
                        .map(|m| {
                            let mut h = std::collections::HashMap::new();
                            for (k, v) in m.iter() {
                                if let (Some(k), Some(v)) = (k.as_str(), v.as_str()) {
                                    h.insert(k.to_string(), v.to_string());
                                }
                            }
                            h
                        });
                    let body = r.get("body").and_then(|x| x.as_str()).map(|s| s.to_string());
                    let matchers = r.get("matchers")
                        .and_then(|x| x.as_sequence())
                        .map(|seq| {
                            seq.iter().filter_map(|m| {
                                let mm = m.as_mapping()?;
                                let kind = mm.get("type").and_then(|x| x.as_str()).unwrap_or("word").to_string();
                                let status_code = mm.get("status-code")
                                    .and_then(|x| x.as_sequence())
                                    .map(|seq| seq.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect::<Vec<_>>());
                                let words = mm.get("words")
                                    .and_then(|x| x.as_sequence())
                                    .map(|seq| seq.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect::<Vec<_>>());
                                let regex = mm.get("regex")
                                    .and_then(|x| x.as_sequence())
                                    .map(|seq| seq.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect::<Vec<_>>());
                                let word = mm.get("word").and_then(|x| x.as_str()).map(|s| s.to_string());
                                let part = mm.get("part").and_then(|x| x.as_str()).map(|s| s.to_string());
                                Some(Matcher { kind, status_code, words, regex, word, part })
                            }).collect::<Vec<_>>()
                        });
                    let extractors = r.get("extractors")
                        .and_then(|x| x.as_sequence())
                        .map(|seq| {
                            seq.iter().filter_map(|e| {
                                let em = e.as_mapping()?;
                                let kind = em.get("type").and_then(|x| x.as_str()).unwrap_or("regex").to_string();
                                let regex = em.get("regex")
                                    .and_then(|x| x.as_sequence())
                                    .map(|seq| seq.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect::<Vec<_>>());
                                let word = em.get("word").and_then(|x| x.as_str()).map(|s| s.to_string());
                                let part = em.get("part").and_then(|x| x.as_str()).map(|s| s.to_string());
                                let groups = em.get("groups")
                                    .and_then(|x| x.as_sequence())
                                    .map(|seq| seq.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect::<Vec<_>>());
                                Some(Extractor { kind, regex, word, part, groups })
                            }).collect::<Vec<_>>()
                        });
                    Some(HttpRequest { path, method, headers, body, matchers, extractors })
                }).collect::<Vec<_>>()
            })
            .unwrap_or_default();
        
        Ok(Self { id, name, description, severity, tags, http })
    }
    
    pub fn load_from_file(path: &str) -> anyhow::Result<Self> {
        let content = fs::read_to_string(path)?;
        Self::from_yaml(&content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_template_parse() {
        let yaml = r#"
id: test-template
name: Test Template
description: A test template
severity: medium
tags: test
requests:
  - method: GET
    path: /
    matchers:
      - type: status
        status-code:
          - 200
    extractors:
      - type: regex
        regex:
          - "&lt;title&gt;(.+?)&lt;/title&gt;"
"#;
        let t = Template::from_yaml(yaml).unwrap();
        assert_eq!(t.id, "test-template");
        assert_eq!(t.severity, Some("medium".to_string()));
        assert_eq!(t.http.len(), 1);
        assert_eq!(t.http[0].matchers.as_ref().unwrap().len(), 1);
    }
}
