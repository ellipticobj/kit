mod consts;

use crate::consts::*;
use ollama_rs::{
    Ollama,
    error::OllamaError,
    generation::chat::{ChatMessage, request::ChatMessageRequest},
};
use std::env;

#[tokio::main]
async fn main() -> () {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage: {} <prompt>", args[0]);
        std::process::exit(1);
    }

    let prompt = args[1..].join(" ");

    println!("got prompt: {}", prompt);

    match ollama(SYSTEM_PROMPT, &prompt, Some(DEFAULT_MODEL)).await {
        Ok(o) => println!("{}", o),
        Err(e) => {
            println!("error {}", e);
            std::process::exit(1)
        }
    };
}

async fn ollama(system: &str, user: &str, model: Option<&str>) -> Result<String, OllamaError> {
    let ollama = Ollama::default();

    let messages = vec![
        ChatMessage::system(system.to_string()),
        ChatMessage::user(user.to_string()),
    ];

    let request = ChatMessageRequest::new(model.unwrap_or(DEFAULT_MODEL).to_string(), messages);
    println!("querying ollama model");
    let response = ollama.send_chat_messages(request).await?;

    Ok(response.message.content)
}
