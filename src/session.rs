use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// "system" | "user" | "assistant"
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Session {
    /// Таймстамп-идентификатор, например "2026-12-03T12-00-00"
    pub id: String,
    /// ISO-8601
    pub created: String,
    /// Вся переписка (включая system)
    pub messages: Vec<Message>,
}

impl Session {
    /// Инициализация новой сессии с system-сообщением.
    pub fn new(system_prompt: &str) -> Self {
        let now = Utc::now();
        Self {
            id: now.format("%Y-%m-%dT%H-%M-%S").to_string(),
            created: now.format("%Y-%m-%dT%H:%M:%S").to_string(),
            messages: vec![Message {
                role: "system".into(),
                content: system_prompt.to_string(),
            }],
        }
    }

    pub fn push_user(&mut self, content: &str) {
        self.messages.push(Message {
            role: "user".into(),
            content: content.to_string(),
        });
    }

    pub fn push_assistant(&mut self, content: &str) {
        self.messages.push(Message {
            role: "assistant".into(),
            content: content.to_string(),
        });
    }

    /// Все сообщения для запроса к LLM (включая system).
    pub fn messages(&self) -> Vec<Message> {
        self.messages.clone()
    }

    /// Записывает сессию в `dir/<id>.json` (pretty-printed). Возвращает путь к файлу.
    pub fn save(&self, dir: &Path) -> std::io::Result<PathBuf> {
        fs::create_dir_all(dir)?;
        let path = dir.join(format!("{}.json", self.id));
        fs::write(&path, serde_json::to_string_pretty(self)?)?;
        Ok(path)
    }
}
