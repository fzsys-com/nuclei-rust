# nuclei-rust

Fast, template-based vulnerability scanner written in Rust — inspired by [nuclei](https://github.com/projectdiscovery/nuclei).

## Features

- **Template Engine**: YAML-based templates for vulnerability detection
- **HTTP Scanning**: GET/POST/PUT/DELETE/HEAD/PATCH/OPTIONS
- **Matchers**: status-code, word, regex
- **Extractors**: regex, word
- **Severity Filter**: critical, high, medium, low, info
- **Tags Filter**: Filter by template tags
- **Concurrent**: Parallel template execution
- **JSON Output**: Structured output for pipelines
- **Template Listing**: Browse available templates
- **Output File**: Save results to file

## Installation

```bash
cargo install nuclei-rust
```

## Usage

```bash
# Scan a target with a template
nuclei-rust -u http://example.com -t template.yaml

# Multiple templates
nuclei-rust -u http://example.com -t template1.yaml -t template2.yaml

# Template directory
nuclei-rust -u http://example.com -td ./templates

# Filter by severity
nuclei-rust -u http://example.com -t template.yaml -s high,critical

# Filter by tags
nuclei-rust -u http://example.com -t template.yaml -tag cve,misconfiguration

# JSON output
nuclei-rust -u http://example.com -t template.yaml --json

# List templates
nuclei-rust -t template.yaml --list

# Output to file
nuclei-rust -u http://example.com -t template.yaml -o results.txt

# Verbose
nuclei-rust -u http://example.com -t template.yaml -v
```

## Template Format

```yaml
id: test-template
name: Test Template
description: A test vulnerability check
severity: medium
tags: test,cve
requests:
  - method: GET
    path: /
    headers:
      User-Agent: test
    matchers:
      - type: status
        status-code:
          - 200
      - type: word
        words:
          - "vulnerable"
    extractors:
      - type: regex
        regex:
          - '<title>(.+?)</title>'
```

## Output

### Plain
```
[medium] test-template http://example.com [200] [Test Template]
```

### JSON
```json
{
  "template_id": "test-template",
  "template_name": "Test Template",
  "severity": "medium",
  "url": "http://example.com",
  "matched": true,
  "extracts": ["<title>Test</title>"],
  "status": 200
}
```

## CLI Reference

| Flag | Description | Default |
|------|-------------|---------|
| `-u, --targets` | Target URL(s) | required |
| `-t, --templates` | Template file(s) | required |
| `-td, --template-dir` | Template directory | - |
| `-s, --severities` | Severity filter | - |
| `-tag, --tags` | Tags filter | - |
| `-c, --concurrency` | Concurrency | 25 |
| `--rate` | Rate limit (rps) | 0 (unlimited) |
| `--timeout` | Timeout (s) | 10 |
| `--json` | JSON output | false |
| `-o, --output` | Output file | stdout |
| `-v, --verbose` | Verbose | false |
| `--list` | List templates | false |

## Architecture

```
nuclei-rust/
├── src/
│   ├── main.rs        # CLI entry point
│   ├── lib.rs         # Library exports
│   ├── cli.rs         # CLI arguments (clap)
│   ├── template.rs    # YAML template parsing
│   ├── engine.rs      # Scan execution engine
│   ├── matcher.rs     # Response matching
│   └── output.rs      # Output formatting
├── .github/workflows/ # CI
├── Cargo.toml
└── README.md
```

## Testing

```bash
cargo test
```

## License

MIT
