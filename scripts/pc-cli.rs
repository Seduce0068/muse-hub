#!/usr/bin/env rust-script
//! Zero-dependency CLI wrapper for pc-bridge-gw (/cli/*).
//!
//! Rust port of `muse-hub/scripts/pc-cli` with the same subcommands, output
//! and exit codes. HTTP goes through `curl` so no TLS crate is needed, and the
//! bearer token is passed in a 0600 curl config file (never argv).
//!
//! ```cargo
//! [package]
//! edition = "2024"
//! [dependencies]
//! serde_json = "1"
//! ```

#![forbid(unsafe_code)]
#![deny(warnings)]

use serde_json::{Value, json};
use std::env;
use std::fs;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const DEFAULT_BASE_URL: &str = "https://pc-gw.serpent.pp.ua";
const USER_AGENT: &str = "pc-cli/1.0";

fn home() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

fn env_file() -> PathBuf {
    home().join(".config/cloudflare/pc-bridge-cli.env")
}

fn resolve_token() -> Result<String, String> {
    if let Ok(token) = env::var("PC_CLI_TOKEN") {
        let token = token.trim();
        if !token.is_empty() {
            return Ok(token.to_string());
        }
    }
    if let Ok(text) = fs::read_to_string(env_file()) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(value) = line.strip_prefix("CLI_TOKEN=") {
                let value = value.trim().trim_matches(|c| c == '\'' || c == '"');
                if !value.is_empty() {
                    return Ok(value.to_string());
                }
            }
        }
    }
    Err(format!(
        "error: CLI token not configured (set PC_CLI_TOKEN or {})",
        env_file().display()
    ))
}

struct Response {
    code: u16,
    body: Value,
}

fn curl_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

fn http_json(
    method: &str,
    url: &str,
    token: &str,
    payload: Option<&Value>,
) -> Result<Response, String> {
    let dir = env::temp_dir();
    let unique = format!("pc-cli-{}-{}", std::process::id(), monotonic_nanos());
    let cfg_path = dir.join(format!("{unique}.curl"));
    let body_path = dir.join(format!("{unique}.body"));

    let mut config = format!("url = \"{}\"\n", curl_escape(url));
    config.push_str(&format!(
        "header = \"Authorization: Bearer {}\"\n",
        curl_escape(token)
    ));
    config.push_str(&format!("header = \"User-Agent: {USER_AGENT}\"\n"));
    config.push_str("header = \"Accept: application/json\"\n");
    if payload.is_some() {
        config.push_str("header = \"Content-Type: application/json\"\n");
    }

    let write_cfg = || -> std::io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&cfg_path)?;
        file.write_all(config.as_bytes())
    };
    if let Err(err) = write_cfg() {
        return Err(format!("error: cannot write curl config: {err}"));
    }

    let mut cmd = Command::new("curl");
    cmd.args(["-q", "-sS", "--max-time", "110", "-K"])
        .arg(&cfg_path)
        .arg("-o")
        .arg(&body_path)
        .arg("-w")
        .arg("%{http_code}");
    if payload.is_some() {
        cmd.args(["-X", method, "--data-binary", "@-"]);
    }

    let mut child = cmd
        .stdin(if payload.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("error: cannot run curl: {err}"))?;
    if let Some(payload) = payload {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(payload.to_string().as_bytes());
        }
    }
    let output = child
        .wait_with_output()
        .map_err(|err| format!("error: curl failed: {err}"))?;
    let _ = fs::remove_file(&cfg_path);

    if !output.status.success() {
        let _ = fs::remove_file(&body_path);
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "error: request failed: {}",
            stderr.lines().next().unwrap_or("curl error")
        ));
    }
    let code: u16 = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .unwrap_or(0);
    let raw = fs::read(&body_path).unwrap_or_default();
    let _ = fs::remove_file(&body_path);
    let body = if raw.is_empty() {
        json!({})
    } else {
        serde_json::from_slice(&raw).unwrap_or_else(|_| {
            json!({"error": String::from_utf8_lossy(&raw).to_string()})
        })
    };
    Ok(Response { code, body })
}

fn monotonic_nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn percent_encode(tool: &str) -> String {
    let mut out = String::new();
    for byte in tool.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

enum Cmd {
    Tools,
    Tool(String, Value),
    Call(String, Value),
}

fn parse_args(args: &[String]) -> Result<Cmd, String> {
    let Some(command) = args.first().map(String::as_str) else {
        return Err("error: a subcommand is required".to_string());
    };
    let rest = &args[1..];
    let need = |n: usize| -> Result<(), String> {
        if rest.len() < n {
            Err(format!("error: `{command}` requires {n} argument(s)"))
        } else {
            Ok(())
        }
    };
    match command {
        "tools" => Ok(Cmd::Tools),
        "status" => Ok(Cmd::Tool("pc.system_status".to_string(), json!({}))),
        "phone-status" => Ok(Cmd::Tool("phone.status".to_string(), json!({}))),
        "phone-files" => {
            let mut payload = json!({});
            if let Some(dir) = rest.first() {
                if dir != "Download" && dir != "Documents" {
                    return Err(format!("error: invalid dir `{dir}` (expected Download or Documents)"));
                }
                payload["dir"] = json!(dir);
            }
            Ok(Cmd::Tool("phone.list_files".to_string(), payload))
        }
        "phone-notify" | "notify" => {
            need(2)?;
            let tool = if command == "notify" { "pc.notify" } else { "phone.notify" };
            Ok(Cmd::Tool(
                tool.to_string(),
                json!({"title": rest[0], "body": rest[1]}),
            ))
        }
        "ls" => {
            let mut payload = json!({});
            if let Some(path) = rest.first() {
                payload["path"] = json!(path);
            }
            Ok(Cmd::Tool("pc.list_dir".to_string(), payload))
        }
        "read" => {
            need(1)?;
            Ok(Cmd::Tool("pc.read_file".to_string(), json!({"path": rest[0]})))
        }
        "git-status" => {
            need(1)?;
            Ok(Cmd::Tool("pc.git_status".to_string(), json!({"repo_path": rest[0]})))
        }
        "git-diff" => {
            need(1)?;
            Ok(Cmd::Tool("pc.git_diff".to_string(), json!({"repo_path": rest[0]})))
        }
        "ask" => {
            need(1)?;
            Ok(Cmd::Tool("pc.dsh_ask".to_string(), json!({"prompt": rest[0]})))
        }
        "hub-state" => {
            let mut payload = json!({});
            if let Some(raw_limit) = rest.first() {
                let limit: u64 = raw_limit
                    .parse()
                    .ok()
                    .filter(|n| (1..=100).contains(n))
                    .ok_or_else(|| {
                        format!("error: invalid limit `{raw_limit}` (expected integer 1..=100)")
                    })?;
                payload["limit"] = json!(limit);
            }
            Ok(Cmd::Tool("hub.get_state".to_string(), payload))
        }
        "hub-search" => {
            need(1)?;
            let mut payload = json!({"query": rest[0]});
            if let Some(raw_limit) = rest.get(1) {
                let limit: u64 = raw_limit
                    .parse()
                    .ok()
                    .filter(|n| (1..=20).contains(n))
                    .ok_or_else(|| {
                        format!("error: invalid limit `{raw_limit}` (expected integer 1..=20)")
                    })?;
                payload["limit"] = json!(limit);
            }
            Ok(Cmd::Tool("hub.memory_search".to_string(), payload))
        }
        "call" => {
            need(1)?;
            let raw = rest.get(1).map(String::as_str).unwrap_or("{}");
            let parsed: Value = serde_json::from_str(raw)
                .map_err(|err| format!("error: invalid json_args: {err}"))?;
            if !parsed.is_object() {
                return Err("error: json_args must be a JSON object".to_string());
            }
            Ok(Cmd::Call(rest[0].clone(), parsed))
        }
        other => Err(format!("error: unknown command {other}")),
    }
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}

fn main() -> std::process::ExitCode {
    let mut as_json = false;
    let mut args: Vec<String> = Vec::new();
    for token in env::args().skip(1) {
        if token == "--json" {
            as_json = true;
        } else {
            args.push(token);
        }
    }
    let cmd = match parse_args(&args) {
        Ok(cmd) => cmd,
        Err(err) => {
            eprintln!("{err}");
            return std::process::ExitCode::from(2);
        }
    };
    let base_url = env::var("PC_CLI_URL")
        .unwrap_or_else(|_| DEFAULT_BASE_URL.to_string())
        .trim_end_matches('/')
        .to_string();
    let token = match resolve_token() {
        Ok(token) => token,
        Err(err) => {
            eprintln!("{err}");
            return std::process::ExitCode::from(2);
        }
    };

    if let Cmd::Tools = cmd {
        return match http_json("GET", &format!("{base_url}/cli/tools"), &token, None) {
            Ok(response) if response.code == 200 => {
                if as_json {
                    println!("{}", pretty(&response.body));
                } else {
                    for tool in response.body["tools"].as_array().into_iter().flatten() {
                        println!(
                            "{}\t{}",
                            tool["name"].as_str().unwrap_or("-"),
                            tool["description"].as_str().unwrap_or("")
                        );
                    }
                }
                std::process::ExitCode::SUCCESS
            }
            Ok(response) => {
                if as_json {
                    println!("{}", pretty(&response.body));
                } else {
                    let message = response.body.get("error").unwrap_or(&response.body);
                    eprintln!("error ({}): {message}", response.code);
                }
                std::process::ExitCode::FAILURE
            }
            Err(err) => {
                eprintln!("{err}");
                std::process::ExitCode::FAILURE
            }
        };
    }

    let (url, payload) = match &cmd {
        Cmd::Tool(name, payload) => (
            format!("{base_url}/cli/{}", percent_encode(name)),
            payload.clone(),
        ),
        Cmd::Call(name, arguments) => (
            format!("{base_url}/cli/call"),
            json!({"name": name, "arguments": arguments}),
        ),
        Cmd::Tools => unreachable!(),
    };
    let response = match http_json("POST", &url, &token, Some(&payload)) {
        Ok(response) => response,
        Err(err) => {
            eprintln!("{err}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let ok = response.code == 200 && response.body["ok"].as_bool() == Some(true);
    if as_json {
        println!("{}", pretty(&response.body));
    } else if ok {
        let text = response.body["text"].as_str().unwrap_or("");
        if !text.is_empty() {
            println!("{text}");
        } else {
            println!("{}", pretty(&response.body["result"]));
        }
    } else {
        let message = response.body.get("text")
            .or_else(|| response.body.get("error"))
            .unwrap_or(&response.body);
        eprintln!("error ({}): {message}", response.code);
    }
    if ok {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
