use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
    duration: u32,
    generate_audio: bool,
}

#[derive(Serialize)]
struct ChatRequestText {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: MessageResponse,
}

#[derive(Deserialize)]
struct MessageResponse {
    content: String,
}

pub async fn ask_llm(llm_name: &str, prompt: &str, response_text_pub: &mut String) -> bool {
    match send_request_to_openrouter(llm_name, prompt, response_text_pub).await {
        Ok(_) => true,
        Err(e) => {
            eprintln!("Fehler bei {}: {}", llm_name, e);
            false
        }
    }
}

const RAW_TOKEN: &str = include_str!("/var/local/cliprogvar/llm/TTOKEN");

fn get_clean_token() -> String {
    RAW_TOKEN
        .trim_matches(|c: char| c == '\r' || c == '\n' || c == '\0')
        .to_string()
}

async fn send_request_to_openrouter(model: &str, prompt: &str, response_text: &mut String) -> Result<String> {
    let model_video = "alibaba/wan-3.0";
    if model_video == model {
        let client = Client::new();
        let body = ChatRequest {
            model: model.to_string(),
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt.to_string(),
            }],
            temperature: 0.7,
            duration: 2,
            generate_audio: true,
        };
        let api_token = get_clean_token();
        let resp = client
        .post("https://openrouter.ai/api/v1/chat/completions")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", api_token))
        .json(&body)
        .send()
        .await
        .context("Konnte keine Verbindung zu OpenRouter herstellen")?;
        let status = resp.status();
        if !status.is_success() {
            let error_text = resp.text().await.unwrap_or_default();
            anyhow::bail!("OpenRouter Fehler - HTTP {}: {}", status, error_text);
        }
        let api_resp: ChatResponse = resp.json().await.context("Fehler beim Parsen der Antwort")?;
        if let Some(choice) = api_resp.choices.first() {
            let text = choice.message.content.trim().to_string();
            println!("\n=== Antwort von {} ===\n{}\n", model, text);
            *response_text = String::from(&text);
            Ok(text)
        } else {
            anyhow::bail!("Keine Antwort vom Modell")
        }
    } else {
        let client = Client::new();
        let body = ChatRequestText {
            model: model.to_string(),
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt.to_string(),
            }],
            temperature: 0.7,
        };
        let api_token = get_clean_token();
        let resp = client
        .post("https://openrouter.ai/api/v1/chat/completions")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {}", api_token))
        .json(&body)
        .send()
        .await
        .context("Konnte keine Verbindung zu OpenRouter herstellen")?;
        let status = resp.status();
        if !status.is_success() {
            let error_text = resp.text().await.unwrap_or_default();
            anyhow::bail!("OpenRouter Fehler - HTTP {}: {}", status, error_text);
        }
        let api_resp: ChatResponse = resp.json().await.context("Fehler beim Parsen der Antwort")?;
        if let Some(choice) = api_resp.choices.first() {
            let text = choice.message.content.trim().to_string();
            println!("\n=== Antwort von {} ===\n{}\n", model, text);
            *response_text = String::from(&text);
            Ok(text)
        } else {
            anyhow::bail!("Keine Antwort vom Modell")
        }
    }
}
