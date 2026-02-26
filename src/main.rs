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
    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);
    let client = Client::with_config(config);

    let mut messages = json!([
        {
            "role": "user",
            "content": args.prompt
        }
    ]);

    loop {
        let response: Value = client
            .chat()
            .create_byot(json!({
                "messages": messages,
                "model": "anthropic/claude-haiku-4.5",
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
                    },
                    {
                        "type": "function",
                        "function": {
                            "name": "Write",
                            "description": "Write content to a file",
                            "parameters": {
                                "type": "object",
                                "required": ["file_path", "content"],
                                "properties": {
                                    "file_path": {
                                        "type": "string",
                                        "description": "The path of the file to write to"
                                    },
                                    "content": {
                                        "type": "string",
                                        "description": "The content to write to the file"
                                    }
                            }
                            }
                        }
                    },
                    {
                        "type": "function",
                        "function": {
                            "name": "Bash",
                            "description": "Execute a shell command",
                            "parameters": {
                                "type": "object",
                                "required": ["command"],
                                "properties": {
                                    "command": {
                                        "type": "string",
                                        "description": "The command to execute"
                                    }
                                }
                            }
                        }
                    }
                ]
            }))
            .await?;

        eprintln!("Logs from your program will appear here!");

        let message = &response["choices"][0]["message"];

        // Append the assistant's response to messages
        messages.as_array_mut().unwrap().push(message.clone());

        if let Some(tool_calls) = message["tool_calls"].as_array() {
            // Execute each tool call and append results
            for tool_call in tool_calls {
                let tool_call_id = tool_call["id"].as_str().unwrap();
                let name = tool_call["function"]["name"].as_str().unwrap();
                let arguments: Value =
                    serde_json::from_str(tool_call["function"]["arguments"].as_str().unwrap())?;

                let result = if name == "Read" {
                    let file_path = arguments["file_path"].as_str().unwrap();
                    match std::fs::read_to_string(file_path) {
                        Ok(contents) => contents,
                        Err(e) => format!("Error reading file: {}", e),
                    }
                } else if name == "Write" {
                    let file_path = arguments["file_path"].as_str().unwrap();
                    let content = arguments["content"].as_str().unwrap();
                    match std::fs::write(file_path, content) {
                        Ok(_) => format!("Successfully wrote to {}", file_path),
                        Err(e) => format!("Error writing file: {}", e),
                    }
                } else if name == "Bash" {
                    let command = arguments["command"].as_str().unwrap();
                    match std::process::Command::new("sh")
                        .arg("-c")
                        .arg(command)
                        .output()
                    {
                        Ok(output) => {
                            if output.status.success() {
                                String::from_utf8_lossy(&output.stdout).to_string()
                            } else {
                                format!(
                                    "Command failed with error: {}",
                                    String::from_utf8_lossy(&output.stderr)
                                )
                            }
                        }
                        Err(e) => format!("Error executing command: {}", e),
                    }

                } else {
                    format!("Unknown tool: {}", name)
                };

                messages.as_array_mut().unwrap().push(json!({
                    "role": "tool",
                    "tool_call_id": tool_call_id,
                    "content": result
                }));
            }
            // Continue the loop to send tool results back to the model
        } else if let Some(content) = message["content"].as_str() {
            // No tool calls — print final response and exit
            println!("{}", content);
            break;
        }
    }

    Ok(())
}