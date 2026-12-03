use clap::Parser;
use nuclei_rust::cli::CliArgs;
use nuclei_rust::engine::Engine;
use nuclei_rust::output::{format_json, format_plain};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = CliArgs::parse();
    
    // List templates
    if args.list {
        let templates = args.load_templates()?;
        for t in &templates {
            println!("{} | {} | {} | {}", 
                t.id, 
                t.severity.as_deref().unwrap_or("?"),
                t.name.as_deref().unwrap_or(""),
                t.tags.as_ref().map(|tags| tags.join(",")).unwrap_or_default()
            );
        }
        return Ok(());
    }
    
    // Check targets
    if args.targets.is_empty() {
        println!("nuclei-rust: fast, template-based vulnerability scanner");
        println!("Usage: nuclei-rust -u <target> -t <template> [options]");
        println!("Run with --help for full options.");
        return Ok(());
    }
    
    // Load templates
    let templates = args.load_templates()?;
    if templates.is_empty() {
        eprintln!("No templates loaded");
        return Ok(());
    }
    
    if args.verbose {
        eprintln!("Loaded {} templates", templates.len());
    }
    
    // Create engine
    let engine = Engine::new(templates, args.timeout);
    
    // Scan targets
    let mut found = 0usize;
    for target in &args.targets {
        let results = engine.scan(target).await;
        
        for result in &results {
            if result.matched {
                found += 1;
                if args.json {
                    println!("{}", format_json(result));
                } else {
                    println!("{}", format_plain(result));
                }
                
                if let Some(ref file) = args.output {
                    use std::io::Write;
                    let line = if args.json {
                        format_json(result)
                    } else {
                        format_plain(result)
                    };
                    let mut f = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(file)?;
                    writeln!(f, "{}", line).ok();
                }
            }
        }
    }
    
    if args.verbose {
        eprintln!("Total findings: {}", found);
    }
    
    Ok(())
}
