use clap::{Parser, Subcommand};
use reqwest::blocking::Client;
use serde_json::json;
use std::{env, error::Error, fs, time::Duration};
use dotenv::dotenv;
use walkdir::WalkDir;

#[derive(Parser)]
#[command(name = "AI Dev Tool")]
#[command(about = "Analyze projects using AI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Analyze {
        #[arg(short, long)]
        path: String,
    },
    Summary {
        #[arg(short, long)]
        path: String,
    },
}

fn main() -> Result<(), Box<dyn Error>> {
    dotenv().ok();

    let cli = Cli::parse();

    let api_key = env::var("GEMINI_API_KEY")
        .expect("API key not found in .env");

    match cli.command {
        Commands::Analyze { path } => {
            run_analysis(&path, &api_key, "full")?;
        }
        Commands::Summary { path } => {
            run_analysis(&path, &api_key, "summary")?;
        }
    }

    Ok(())
}

fn run_analysis(path: &str, api_key: &str, mode: &str) -> Result<(), Box<dyn Error>> {
    println!("🧠 Running {} analysis...", mode);

    let mut combined_code = String::new();

    let allowed_extensions = ["rs", "py", "js", "ts", "java", "cpp", "c", "html", "css"];

    for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
        let file_path = entry.path();

        if file_path.to_string_lossy().contains("target")
            || file_path.to_string_lossy().contains(".git")
        {
            continue;
        }

        if file_path.is_file() {
            if let Some(ext) = file_path.extension().and_then(|e| e.to_str()) {
                if allowed_extensions.contains(&ext) {
                    if let Ok(content) = fs::read_to_string(file_path) {
                        combined_code.push_str(&format!(
                            "\n// FILE: {}\n{}\n",
                            file_path.display(),
                            content
                        ));
                    }
                }
            }
        }
    }

    if combined_code.is_empty() {
        println!("❌ No valid files found.");
        return Ok(());
    }

    // 🔥 Trim large input
    let max_chars = 15000;
    let trimmed_code = if combined_code.len() > max_chars {
        &combined_code[..max_chars]
    } else {
        &combined_code
    };

    let prompt = if mode == "summary" {
        format!("Summarize this project:\n\n{}", trimmed_code)
    } else {
        format!(
            "Analyze this project and provide:\n1. Summary\n2. Issues\n3. Improvements\n\n{}",
            trimmed_code
        )
    };

    let client = Client::builder()
        .timeout(Duration::from_secs(60))
        .build()?;

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-3-flash-preview:generateContent?key={}",
        api_key
    );

    let body = json!({
        "contents": [{
            "parts": [{
                "text": prompt
            }]
        }]
    });

    let response = client.post(&url).json(&body).send();

    let response = match response {
        Ok(res) => res,
        Err(e) => {
            println!("❌ Request failed: {}", e);
            return Ok(());
        }
    };

    let json: serde_json::Value = response.json()?;

    let reply = json["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or("No response");

    println!("\n🧠 Result:\n{}", reply);

    Ok(())
}