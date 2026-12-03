use clap::Parser;
use std::fs;

#[derive(Debug, Clone, Parser)]
#[command(
    name = "nuclei-rust",
    version,
    about = "Fast, template-based vulnerability scanner in Rust"
)]
pub struct CliArgs {
    /// Target URL(s)
    #[arg(long, short = 'u', value_delimiter = ',')]
    pub targets: Vec<String>,

    /// Template file(s) or directory
    #[arg(long, short = 't')]
    pub templates: Vec<String>,

    /// Template directory
    #[arg(long = "td")]
    pub template_dir: Option<String>,

    /// Severity filter
    #[arg(long, short = 's', value_delimiter = ',')]
    pub severities: Vec<String>,

    /// Tags filter
    #[arg(long = "tag", value_delimiter = ',')]
    pub tags: Vec<String>,

    /// Concurrency
    #[arg(long, short = 'c', default_value_t = 25)]
    pub concurrency: usize,

    /// Rate limit (requests per second)
    #[arg(long, default_value_t = 0)]
    pub rate: u32,

    /// Timeout in seconds
    #[arg(long, default_value_t = 10)]
    pub timeout: u64,

    /// JSON output
    #[arg(long)]
    pub json: bool,

    /// Output file
    #[arg(long, short = 'o')]
    pub output: Option<String>,

    /// Verbose
    #[arg(long, short = 'v')]
    pub verbose: bool,

    /// List templates
    #[arg(long)]
    pub list: bool,
}

impl CliArgs {
    pub fn load_templates(&self) -> anyhow::Result<Vec<crate::template::Template>> {
        let mut templates = Vec::new();
        
        for path in &self.templates {
            if path.ends_with('/') || fs::metadata(path).map(|m| m.is_dir()).unwrap_or(false) {
                // Load from directory
                let entries = fs::read_dir(path)?;
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.extension().map(|e| e == "yaml" || e == "yml").unwrap_or(false) {
                        if let Ok(t) = crate::template::Template::load_from_file(p.to_str().unwrap()) {
                            templates.push(t);
                        }
                    }
                }
            } else {
                // Load from file
                if let Ok(t) = crate::template::Template::load_from_file(path) {
                    templates.push(t);
                }
            }
        }
        
        if let Some(dir) = &self.template_dir {
            let entries = fs::read_dir(dir)?;
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().map(|e| e == "yaml" || e == "yml").unwrap_or(false) {
                    if let Ok(t) = crate::template::Template::load_from_file(p.to_str().unwrap()) {
                        templates.push(t);
                    }
                }
            }
        }
        
        // Apply filters
        if !self.severities.is_empty() {
            templates.retain(|t| {
                t.severity.as_ref().map(|s| self.severities.iter().any(|f| f == s)).unwrap_or(false)
            });
        }
        
        if !self.tags.is_empty() {
            templates.retain(|t| {
                t.tags.as_ref().map(|tags| self.tags.iter().any(|f| tags.iter().any(|t| t == f))).unwrap_or(false)
            });
        }
        
        Ok(templates)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_cli_parse() {
        let args = CliArgs::parse_from([
            "nuclei-rust",
            "-u", "http://example.com",
            "-t", "template.yaml",
            "-c", "10",
        ]);
        assert_eq!(args.targets, vec!["http://example.com"]);
        assert_eq!(args.concurrency, 10);
    }
}
