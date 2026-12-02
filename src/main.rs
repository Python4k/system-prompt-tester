mod config;
mod llm;
mod session;

use config::Config;
use reqwest::Client;
use session::Session;
use std::io::BufRead;
use std::sync::atomic::{AtomicBool, Ordering};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ctrlc::set_handler(|| {
        INTERRUPTED.store(true, Ordering::SeqCst);
    })
    .map_err(|e| format!("failed to set up Ctrl+C handler: {e}"))?;

    let cfg = Config::load()?;
    let prompt = std::fs::read_to_string(&cfg.system_prompt_path)?;
    let mut session = Session::new(&prompt);
    let client = Client::new();

    println!("Ассистент готов. /quit — выход.\n> ");

    loop {
        // Ctrl+C: выход с сохранением после чтения строки.
        if INTERRUPTED.load(Ordering::SeqCst) {
            break;
        }

        let mut line = String::new();
        let n = std::io::stdin().lock().read_line(&mut line)?;
        if n == 0 {
            // stdin закрыт (например, piped-ввод закончился)
            break;
        }
        let line = line.trim_end();
        if line == "/quit" || line == "/exit" {
            break;
        }
        if line.is_empty() {
            continue;
        }

        session.push_user(line);
        println!();
        // Печатает токены по мере поступления.
        let reply = llm::complete_stream(&client, &cfg.server_url, &cfg.model, &session).await?;
        println!();
        session.push_assistant(&reply);
        println!("> ");
    }

    let path = session.save(&cfg.sessions_dir)?;
    println!("\nСохранено: {}", path.display());
    Ok(())
}
