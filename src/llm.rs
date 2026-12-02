use futures_util::StreamExt;
use reqwest::Client;
use serde::Deserialize;
use std::io::Write;

use crate::session::{Message, Session};

#[derive(serde::Serialize)]
struct ChatRequest {
    model: String,
    stream: bool,
    messages: Vec<Message>,
}

#[derive(Deserialize)]
struct ChatStreamChunk {
    choices: Option<Vec<Choice>>,
}

#[derive(Deserialize)]
struct Choice {
    delta: Option<Delta>,
}

#[derive(Deserialize)]
struct Delta {
    content: Option<String>,
}

/// Отправляет чат-запрос с `stream: true`, парсит SSE-ответ и печатает
/// токены по мере поступления. Возвращает полный текст ответа.
pub async fn complete_stream(
    client: &Client,
    server_url: &str,
    model: &str,
    session: &Session,
) -> Result<String, Box<dyn std::error::Error>> {
    let url = format!("{server_url}/v1/chat/completions");
    let body = ChatRequest {
        model: model.to_string(),
        stream: true,
        messages: session.messages(),
    };

    let resp = client.post(&url).json(&body).send().await?;
    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await?;
        return Err(format!("llama.cpp returned {status}: {text}").into());
    }

    let mut stream = resp.bytes_stream();
    let mut buf: Vec<u8> = Vec::new();
    let mut full = String::new();

    while let Some(result) = stream.next().await {
        match result {
            Ok(chunk) => {
                buf.extend_from_slice(&chunk);
                drain_events(&mut buf, &mut full);
            }
            Err(e) => return Err(e.into()),
        }
    }

    Ok(full)
}

/// Извлекает из буфера завершённые SSE-события (разделители — `\n\n`)
/// и обрабатывает каждое.
fn drain_events(buf: &mut Vec<u8>, full: &mut String) {
    while let Some(idx) = buf.windows(2).position(|w| w == b"\n\n") {
        let event = String::from_utf8_lossy(&buf[..idx]).into_owned();
        buf.drain(..idx + 2);
        process_event(&event, full);
    }
}

fn process_event(event: &str, full: &mut String) {
    let Some(data) = event.strip_prefix("data:") else {
        return;
    };
    let data = data.trim();
    if data.is_empty() || data == "[DONE]" {
        return;
    }
    let Ok(chunk) = serde_json::from_str::<ChatStreamChunk>(data) else {
        return;
    };
    let Some(content) = chunk
        .choices
        .as_ref()
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.delta.as_ref())
        .and_then(|delta| delta.content.as_deref())
    else {
        return;
    };
    if content.is_empty() {
        return;
    }
    print!("{content}");
    let _ = std::io::stdout().flush();
    full.push_str(content);
}
