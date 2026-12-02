use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub server_url: String,
    pub model: String,
    pub system_prompt_path: PathBuf,
    pub sessions_dir: PathBuf,
}

fn env_or(key: &str, default: Option<&str>) -> Result<String, String> {
    match std::env::var(key) {
        Ok(v) if !v.is_empty() => Ok(v),
        Ok(_) => Err(format!("{key} is empty in .env")),
        Err(_) => match default {
            Some(d) => Ok(d.to_string()),
            None => Err(format!("{key} is not set in .env")),
        },
    }
}

impl Config {
    /// Загружает конфигурацию из переменных окружения (`.env` через dotenv).
    pub fn load() -> Result<Self, String> {
        dotenv::dotenv().ok();

        let server_url = env_or("LLAMA_SERVER_URL", None)?;
        let model = env_or("LLAMA_MODEL", None)?;
        let system_prompt_path = env_or("SYSTEM_PROMPT", None)?;
        let sessions_dir = env_or("SESSIONS_DIR", Some("sessions"))?;

        Ok(Self {
            server_url,
            model,
            system_prompt_path: PathBuf::from(system_prompt_path),
            sessions_dir: PathBuf::from(sessions_dir),
        })
    }
}
