use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::{Value, json};
use std::{env, process};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY")
        .unwrap_or_else(|_| {
            eprintln!("OPENROUTER_API_KEY is not set");
            process::exit(1);
    });

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let client = Client::with_config(config);

    #[allow(unused_variables)]
    let response: Value = client
        .chat()
        .create_byot(json!({
            "messages": [
                {
                    "role": "user",
                    "content": args.prompt
                }
            ],
            "model": "arcee-ai/trinity-large-preview:free",
            "tools": [
                        {
                            "type": "function",
                            "function": {
                                "name": "Read",
                                "description": "Read and return the contents of a file",
                                "parameters": {
                                    "type": "object",
                                        "properties": {
                                                "file_path": {
                                                "type": "string",
                                                "description": "The path to the file to read"
                                                }
                                        },
                                "required": ["file_path"]
                                }
                            }
                        }
                    ]
        }))
        .await?;

    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    if let Some(content) = response["choices"][0]["message"]["content"].as_str() {
        println!("{}", content);
    }

    // let choice = response["choices"][0].as_str();
    // let id = response["choices"][0]["message"]["tool_calls"]["id"].as_str();
    // let tool_call_type = response["choices"][0]["message"]["tool_calls"]["type"].as_str();
    // let function = response["choices"][0]["message"]["tool_calls"]["function"].as_str();
    // let function_name = response["choices"][0]["messsage"]["tool_calls"]["function"]["name"].as_str();
    if let Some(function_args) = response["choices"][0]["message"]["tool_calls"]["function"]["arguments"].as_str() {
        println!("{}", function_args);
    }

    // let filename = &function_args[]
    // let file_as_string = std::fs::read_to_string(path);

    Ok(())
}
