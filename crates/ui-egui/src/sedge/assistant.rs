//! The Assistant: a panel in the right-hand column where the user asks an AI model, through their own account, to
//! draft, review or change the document. The model reads the document and the accessibility findings through tools,
//! and every change it wants comes as a proposal that says what it will do; the user applies or rejects it, unless
//! they let the Assistant apply changes without asking. Each applied proposal is one undo step.
//!
//! Two kinds of service: Claude, through the Claude API (raw HTTP: Rust has no official SDK), and any other service
//! that offers the common chat-completions API, hosted or running on this computer, at an address and model the user
//! gives. Requests run on a worker thread; each answer is read into one shape, so the tools, proposals and approvals
//! work the same with either. The tools run on the interface thread, between requests, through Quill's own commands.

use std::sync::mpsc::Receiver;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use craft::ui::contract::{Bind, Props as _, Show as _};
use egui::{RichText, Ui};
use serde_json::{Value, json};

use crate::WordApp;

/// The model the Assistant asks.
const MODEL: &str = "claude-opus-5-5";
/// The most requests one question may take before the Assistant stops and says so.
const MAX_STEPS: usize = 30;
/// The file in the settings folder that holds Claude's key (readable by its owner only); each other service has its
/// own, named in [`PRESETS`].
const KEY_FILE: &str = "assistant-key";
/// The address a model running on this computer usually answers at.
pub(crate) const LOCAL_ADDRESS: &str = "http://localhost:11434/v1";

/// A service that offers the common chat-completions API: its id in the settings, its name, its address (empty for
/// one the user gives), the model it starts with and the file its key is kept in.
struct Preset {
    id: &'static str,
    name: &'static str,
    address: &'static str,
    model: &'static str,
    key_file: &'static str,
    /// Who runs the service, for the privacy note.
    company: &'static str,
    /// Models to pick from: id and the name the list shows. The service's own list can add more.
    models: &'static [(&'static str, &'static str)],
}

/// Claude's models to pick from: id, name, and list prices in USD per million tokens: input,
/// output, cache read and 5-minute cache write.
const CLAUDE_MODELS: [(&str, &str, [f64; 4]); 4] = [
    ("claude-opus-5-5", "Claude Opus 5.5", [4.0, 20.0, 0.20, 5.0]),
    ("claude-sonnet-5-5", "Claude Sonnet 5.5", [2.0, 10.0, 0.10, 2.5]),
    ("claude-haiku-5-5", "Claude Haiku 5.5", [0.10, 0.50, 0.01, 0.125]),
    ("claude-fable-5-2", "Claude Fable 5.2", [8.0, 40.0, 0.20, 10.0]),
];

/// The services the Assistant knows, after Claude: Other is any service at an address the user gives, and Local model
/// is a model on this computer, run by Ollama (see [`super::local_models`]).
const PRESETS: [Preset; 5] = [
    Preset {
        id: "openai",
        name: "ChatGPT",
        address: "https://api.openai.com/v1",
        model: "gpt-5.5",
        key_file: "assistant-key-openai",
        company: "OpenAI",
        models: &[("gpt-5.5", "GPT-5.5"), ("gpt-6.2-sol", "GPT-6.2 Sol"), ("gpt-6.2-astra", "GPT-6.2 Astra")],
    },
    Preset {
        id: "gemini",
        name: "Gemini",
        address: "https://generativelanguage.googleapis.com/v1beta/openai",
        model: "gemini-3-flash-preview",
        key_file: "assistant-key-gemini",
        company: "Google",
        models: &[("gemini-3-flash-preview", "Gemini 3 Flash"), ("gemini-3.5-flash", "Gemini 3.5 Flash")],
    },
    Preset {
        id: "kimi",
        name: "Kimi",
        address: "https://api.moonshot.ai/v1",
        model: "kimi-k3",
        key_file: "assistant-key-kimi",
        company: "Moonshot AI",
        models: &[("kimi-k3", "Kimi K3"), ("kimi-k2.7-code", "Kimi K2.7 Code")],
    },
    Preset { id: "other", name: "Other", address: "", model: "", key_file: "assistant-key-other", company: "", models: &[] },
    Preset { id: "local", name: "Local model", address: LOCAL_ADDRESS, model: "", key_file: "assistant-key-local", company: "", models: &[] },
];

fn preset(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id == id)
}

/// The Claude model picked: the saved one when it is a Claude model, else the default.
fn claude_model(app: &WordApp) -> &str {
    let m = app.ui.assistant_model.trim();
    if m.starts_with("claude-") { m } else { MODEL }
}

/// The service the Assistant asks.
#[derive(Clone, Debug, Default, PartialEq)]
enum Service {
    #[default]
    Claude,
    /// A chat-completions service (`provider` is its [`Preset`] id) at `address` (up to and including `/v1`), asked
    /// for `model`.
    Other { provider: &'static str, address: String, model: String },
}

impl Service {
    fn of(app: &WordApp) -> Service {
        match preset(&app.ui.assistant_provider) {
            Some(p) => Service::Other {
                provider: p.id,
                address: if p.address.is_empty() { app.ui.assistant_address.trim().trim_end_matches('/').to_string() } else { p.address.to_string() },
                model: app.ui.assistant_model.trim().to_string(),
            },
            None => Service::Claude,
        }
    }

    fn key_file(&self) -> &'static str {
        match self {
            Service::Claude => KEY_FILE,
            Service::Other { provider, .. } => preset(provider).map_or("assistant-key-other", |p| p.key_file),
        }
    }

    /// The service's name, for the panel and for errors.
    fn name(&self) -> String {
        match self {
            Service::Claude => tl!("Claude").to_string(),
            Service::Other { provider: "other", .. } => tl!("the AI service").to_string(),
            Service::Other { provider: "local", .. } => tl!("the model on this computer").to_string(),
            Service::Other { provider, .. } => preset(provider).map_or("", |p| p.name).to_string(),
        }
    }

    /// Whether the user gives the address (the Other choice).
    fn custom(&self) -> bool {
        matches!(self, Service::Other { provider: "other", .. })
    }

    /// Whether this is the Local model choice: a model on this computer, picked from the runner's own list.
    fn local_model(&self) -> bool {
        matches!(self, Service::Other { provider: "local", .. })
    }

    /// Whether the address is on this computer: nothing leaves it, and plain HTTP is allowed.
    fn local(&self) -> bool {
        match self {
            Service::Claude => false,
            Service::Other { address, .. } => {
                let host = address.split("://").nth(1).unwrap_or(address).split(['/', ':']).next().unwrap_or("");
                matches!(host, "localhost" | "127.0.0.1" | "[::1]" | "::1")
            }
        }
    }
}

/// What a model on this computer is told as well: it has far less room than a hosted one, so a long reply or a big
/// batch of changes would be cut off before the user gets anything.
const LOCAL_NOTE: &str = "You run on the user's own computer with limited room for each reply.

Most important: when the user asks you to write, add, make, create, draft, fix or change anything, put it IN THE DOCUMENT with propose_changes. Never write the new text in your reply instead. Your reply only says in one sentence what you proposed.

To add text, the steps are: caret.set to where it goes (or quill.selectParagraph to replace a paragraph), then for each paragraph text.insert {\"text\": ...} followed by text.newParagraph, and para.style {\"style\": \"Heading1\"} (or Heading2, Normal) before a heading's text. Example of one change that adds a heading and a line under it: steps [{\"command\": \"text.newParagraph\"}, {\"command\": \"para.style\", \"params\": {\"style\": \"Heading1\"}}, {\"command\": \"text.insert\", \"params\": {\"text\": \"Course title\"}}, {\"command\": \"text.newParagraph\"}, {\"command\": \"para.style\", \"params\": {\"style\": \"Normal\"}}, {\"command\": \"text.insert\", \"params\": {\"text\": \"Write the title here.\"}}].

Call tools through the tool interface; never write a tool call out as text. Keep replies short, read the document once, and work in small parts: propose one part at a time with a few steps, and after it is applied carry straight on with the next part without asking. When the whole request is done, sum up what you did in one or two sentences.";

/// What the Assistant is told about Quill and how to work. Kept stable, so it is cached between requests.
const SYSTEM: &str = "You are the Assistant inside Quill, a word processor. You help the user draft, review and change the document that is open.

How to work:
- Call read_document to see the document before you comment on it or change it. Paragraphs are numbered from 0; tables and other blocks have numbers too.
- To change the document, call propose_changes. Each change has a plain-language explanation of what it will do and why, and the steps that do it. The user sees the explanations first and applies or rejects the changes, so write them for someone who is not technical.
- Steps are Quill commands. Use quill.selectParagraph {\"index\": n} (or {\"index\": n, \"to\": m} for several) to select whole paragraphs; then text.insert {\"text\": ...} replaces the selection, para.style {\"style\": \"Heading1\"} sets its style. caret.set {\"pos\": {\"story\": \"body\", \"path\": [n], \"off\": k}} puts the cursor in paragraph n at character k; text.newParagraph starts a new paragraph there. Call list_commands to find other commands (tables, pictures, alt text, links, lists, formatting) and their parameters.
- After the user rejects changes, ask what they would like instead; do not propose the same changes again.
- For accessibility, call check_accessibility, explain the findings in plain words, and when asked to fix them, propose the fixes. You cannot see pictures: write alt text from the document's own words around the picture (its caption, the paragraph before it) and say when you are guessing.
- Keep replies short and friendly. Use plain text without Markdown headings.";

/// One entry in the conversation the panel shows.
#[derive(Clone)]
enum Entry {
    User(String),
    Reply(String),
    /// Changes Claude proposed: the summary, each change's explanation, and where they stand.
    Proposal {
        summary: String,
        explanations: Vec<String>,
        state: ProposalState,
    },
    /// A line from Quill itself: an error, a stop.
    Note(String),
}

#[derive(Clone, Copy, PartialEq)]
enum ProposalState {
    Waiting,
    Applied,
    Rejected,
}

/// Changes waiting for the user's answer: the tool call they answer and the results of the other calls in the same
/// turn, sent back together.
struct Approval {
    tool_use_id: String,
    input: Value,
    entry: usize,
    results: Vec<(String, Result<String, String>)>,
}

#[derive(Default)]
struct State {
    /// The conversation as the API sees it.
    messages: Vec<Value>,
    log: Vec<Entry>,
    pending: Option<Receiver<Result<Value, String>>>,
    approval: Option<Approval>,
    draft: String,
    steps: usize,
    key_draft: String,
    /// The service this conversation is with; a change of service starts a new conversation.
    service: Service,
    /// The key this conversation uses, read when it starts.
    key: Option<String>,
    /// The Claude model this conversation asks.
    claude_model: String,
    /// The models the service offers, once asked for (with the service they came from), and the request asking.
    models: Vec<String>,
    models_of: Option<Service>,
    models_pending: Option<Receiver<Result<Vec<String>, String>>>,
    /// Token usage and estimated USD cost for the current conversation and across the session.
    conversation_usage: Usage,
    session_usage: Usage,
}

/// Token counts and estimated USD spend accumulated across turns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Usage {
    input_tokens: u64,
    output_tokens: u64,
    cache_read_tokens: u64,
    cache_write_tokens: u64,
    estimated_usd: f64,
    unpriced_tokens: u64,
    requests: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct TurnUsage {
    input_tokens: u64,
    output_tokens: u64,
    cache_read_tokens: u64,
    cache_write_tokens: u64,
    reported_usd: Option<f64>,
}

impl Usage {
    fn record(&mut self, service: &Service, model: &str, turn: TurnUsage) {
        self.input_tokens = self.input_tokens.saturating_add(turn.input_tokens);
        self.output_tokens = self.output_tokens.saturating_add(turn.output_tokens);
        self.cache_read_tokens = self.cache_read_tokens.saturating_add(turn.cache_read_tokens);
        self.cache_write_tokens = self.cache_write_tokens.saturating_add(turn.cache_write_tokens);
        self.requests = self.requests.saturating_add(1);
        match estimate_cost(service, model, &turn) {
            Some(usd) => self.estimated_usd += usd,
            None => {
                self.unpriced_tokens =
                    self.unpriced_tokens.saturating_add(turn.input_tokens.saturating_add(turn.output_tokens).saturating_add(turn.cache_read_tokens));
            }
        }
    }

    fn total_input(self) -> u64 {
        self.input_tokens.saturating_add(self.cache_read_tokens).saturating_add(self.cache_write_tokens)
    }
}

fn read_turn_usage(service: &Service, response: &Value) -> Option<TurnUsage> {
    let usage = response.get("usage").filter(|u| u.is_object())?;
    let u = |k: &str| usage.get(k).and_then(Value::as_u64).unwrap_or(0);
    let reported_usd = usage.get("cost").or_else(|| usage.get("total_cost")).and_then(Value::as_f64).filter(|c| c.is_finite() && *c >= 0.0);
    match service {
        Service::Claude => Some(TurnUsage {
            input_tokens: u("input_tokens"),
            output_tokens: u("output_tokens"),
            cache_read_tokens: u("cache_read_input_tokens"),
            cache_write_tokens: u("cache_creation_input_tokens"),
            reported_usd,
        }),
        Service::Other { .. } => {
            let input_tokens = usage.get("prompt_tokens").or_else(|| usage.get("input_tokens")).and_then(Value::as_u64).unwrap_or(0);
            let output_tokens = usage.get("completion_tokens").or_else(|| usage.get("output_tokens")).and_then(Value::as_u64).unwrap_or(0);
            let cache_read_tokens = usage
                .get("prompt_tokens_details")
                .and_then(|d| d.get("cached_tokens"))
                .or_else(|| usage.get("cached_tokens"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            Some(TurnUsage { input_tokens, output_tokens, cache_read_tokens, cache_write_tokens: 0, reported_usd })
        }
    }
}

/// The cost of one reply in USD: what the service reported, nothing for a model on this
/// computer, or Claude's list prices. Other services' prices are not known here (`None`).
fn estimate_cost(service: &Service, model: &str, u: &TurnUsage) -> Option<f64> {
    if let Some(reported) = u.reported_usd {
        return Some(reported);
    }
    if service.local() {
        return Some(0.0);
    }
    let Service::Claude = service else { return None };
    let model = if model.is_empty() { MODEL } else { model };
    let [input, output, read, write] = CLAUDE_MODELS.iter().find(|(id, ..)| *id == model).map(|(.., p)| *p)?;
    Some(
        (u.input_tokens as f64 * input + u.output_tokens as f64 * output + u.cache_read_tokens as f64 * read + u.cache_write_tokens as f64 * write)
            / 1_000_000.0,
    )
}

fn format_usd(usd: f64) -> String {
    if usd < 0.000_05 {
        "$0.00".to_string()
    } else if usd < 0.01 {
        format!("${usd:.4}")
    } else {
        format!("${usd:.2}")
    }
}

fn format_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn shared(ctx: &egui::Context) -> Arc<Mutex<State>> {
    ctx.data_mut(|d| d.get_temp_mut_or_insert_with(egui::Id::unique("sedge.assistant"), || Arc::new(Mutex::new(State::default()))).clone())
}

/// `service`'s key: for Claude `ANTHROPIC_API_KEY` when set, else the one saved in the settings folder.
fn key(service: &Service) -> Option<String> {
    // Tests never reach the network, whatever key the machine has.
    if cfg!(test) {
        return None;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if *service == Service::Claude
            && let Some(k) = std::env::var("ANTHROPIC_API_KEY").ok().filter(|k| !k.trim().is_empty())
        {
            return Some(k.trim().to_string());
        }
        let path = quill_control_key::settings_dir()?.join(service.key_file());
        std::fs::read_to_string(path).ok().map(|k| k.trim().to_string()).filter(|k| !k.is_empty())
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = service;
        None
    }
}

/// Saves `service`'s key where only the user can read it.
fn save_key(service: &Service, key: &str) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dir = quill_control_key::settings_dir().ok_or_else(|| tl!("There is no settings folder to keep the key in.").to_string())?;
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(service.key_file());
        #[cfg(unix)]
        {
            use std::io::Write as _;
            use std::os::unix::fs::OpenOptionsExt as _;
            let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&path).map_err(|e| e.to_string())?;
            f.write_all(key.trim().as_bytes()).map_err(|e| e.to_string())
        }
        #[cfg(not(unix))]
        {
            std::fs::write(&path, key.trim()).map_err(|e| e.to_string())
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (service, key);
        Err(tl!("The Assistant is only available in the desktop app.").to_string())
    }
}

fn forget_key(service: &Service) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(dir) = quill_control_key::settings_dir() {
        let _ = std::fs::remove_file(dir.join(service.key_file()));
    }
    #[cfg(target_arch = "wasm32")]
    let _ = service;
}

/// Whether the Assistant can be used: Claude has a key; another service has an address and a model (a key only
/// if the service asks for one).
pub(crate) fn ready(app: &WordApp) -> bool {
    match Service::of(app) {
        Service::Claude => key(&Service::Claude).is_some(),
        Service::Other { address, model, .. } => !address.is_empty() && !model.is_empty() && !cfg!(test),
    }
}

/// The tools the model can call, as the Claude API takes them.
fn tools() -> Value {
    json!([
        {
            "name": "read_document",
            "description": "The open document's body: each block numbered, with its style and text. Call it before commenting on or changing the document.",
            "input_schema": {"type": "object", "properties": {}, "additionalProperties": false}
        },
        {
            "name": "check_accessibility",
            "description": "Runs Quill's accessibility checker on the document and returns its findings: missing alt text, headings out of order, tables without header rows, low-contrast text and so on.",
            "input_schema": {"type": "object", "properties": {}, "additionalProperties": false}
        },
        {
            "name": "list_commands",
            "description": "Finds Quill commands whose id or name contains the search words, with the parameters each takes.",
            "input_schema": {
                "type": "object",
                "properties": {"search": {"type": "string", "description": "Words to look for, such as \"alt text\" or \"table header\"."}},
                "required": ["search"],
                "additionalProperties": false
            }
        },
        {
            "name": "propose_changes",
            "description": "Proposes changes to the document. The user sees the summary and each change's explanation, then applies or rejects them all; the result says which. Steps run in order.",
            "input_schema": {
                "type": "object",
                "properties": {
                    "summary": {"type": "string", "description": "One sentence on what the changes do."},
                    "changes": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "explanation": {"type": "string", "description": "What this change does and why, in plain words."},
                                "steps": {
                                    "type": "array",
                                    "items": {
                                        "type": "object",
                                        "properties": {
                                            "command": {"type": "string"},
                                            "params": {"type": "object"}
                                        },
                                        "required": ["command"]
                                    }
                                }
                            },
                            "required": ["explanation", "steps"]
                        }
                    }
                },
                "required": ["summary", "changes"],
                "additionalProperties": false
            }
        }
    ])
}

/// The document's body as Claude reads it: numbered blocks with their style and text.
fn read_document(app: &WordApp) -> String {
    use quill_doc::Block;
    let mut out = String::new();
    for (i, block) in app.session.doc.body.iter().enumerate() {
        match block.as_ref() {
            Block::Para(p) => {
                let style = p.props.style.as_deref().unwrap_or("Normal");
                out.push_str(&format!("[{i}] ({style}) {}\n", p.plain_text()));
            }
            Block::Table(t) => {
                let rows: Vec<String> = t
                    .rows
                    .iter()
                    .take(12)
                    .map(|r| {
                        r.cells
                            .iter()
                            .map(|c| {
                                c.blocks
                                    .iter()
                                    .filter_map(|b| if let Block::Para(p) = b.as_ref() { Some(p.plain_text()) } else { None })
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            })
                            .collect::<Vec<_>>()
                            .join(" | ")
                    })
                    .collect();
                out.push_str(&format!("[{i}] (table, {} rows) {}\n", t.rows.len(), rows.join(" / ")));
            }
        }
    }
    if out.len() > 120_000 {
        let mut cut = 120_000;
        while !out.is_char_boundary(cut) {
            cut -= 1;
        }
        out.truncate(cut);
        out.push_str("\n[the rest of the document is cut]");
    }
    out
}

/// Commands the Assistant may not run: files, the interface, windows, help, tools, fonts and language packs.
fn allowed(command: &str) -> bool {
    !["file.", "ui.", "help.", "window.", "view.", "tools.", "font.", "proof.", "packs."].iter().any(|p| command.starts_with(p))
}

/// Whether a step's parameters name a file or folder on this computer: a `path`, `file` or `folder` given as text
/// (a place in the document is a list of numbers, not text). The Assistant may not run such a step, so it can never
/// read a file (an API key among them) into the document and so into what goes to the service.
fn reaches_out(params: &Value) -> bool {
    match params {
        Value::Object(map) => map.iter().any(|(k, v)| {
            let k = k.to_ascii_lowercase();
            (v.is_string() && ["path", "file", "folder"].iter().any(|w| k.ends_with(w))) || reaches_out(v)
        }),
        Value::Array(items) => items.iter().any(reaches_out),
        _ => false,
    }
}

/// Runs one proposal's steps as one undo step. Returns what happened, for Claude.
fn apply(app: &mut WordApp, input: &Value) -> Value {
    let mark = app.session.undo_mark();
    let mut done = Vec::new();
    for (c, change) in input["changes"].as_array().into_iter().flatten().enumerate() {
        for step in change["steps"].as_array().into_iter().flatten() {
            let command = step["command"].as_str().unwrap_or_default();
            let params = step.get("params").cloned().filter(Value::is_object).unwrap_or_else(|| json!({}));
            let result = if command == "quill.selectParagraph" {
                select_paragraphs(app, &params)
            } else if !allowed(command) || reaches_out(&params) || app.session.registry.get(command).is_none() {
                Err(format!("{command} isn't a command the Assistant can run"))
            } else {
                app.run(command, params)
            };
            if let Err(e) = result {
                done.push(json!({"change": c, "command": command, "error": e}));
            }
        }
    }
    app.session.merge_undo_since(mark);
    if done.is_empty() { json!({"applied": true}) } else { json!({"applied": true, "problems": done}) }
}

/// The steps that put a reply into the document at the cursor, a paragraph per line: `#` lines become headings,
/// list lines keep a bullet, table rows keep their cells apart, and Markdown's emphasis marks are dropped.
fn reply_steps(text: &str) -> Vec<Value> {
    let mut steps = vec![json!({"command": "text.newParagraph"})];
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ')) {
            continue;
        }
        let hashes = line.chars().take_while(|c| *c == '#').count();
        let (style, body) = match hashes {
            1 => ("Heading1", line[1..].trim()),
            2 => ("Heading2", line[2..].trim()),
            3..=6 => ("Heading3", line[hashes..].trim()),
            _ => ("Normal", line),
        };
        let mut body = body.replace("**", "").replace("__", "").replace('`', "");
        if let Some(rest) = body.strip_prefix("- ").or_else(|| body.strip_prefix("* ")) {
            body = format!("• {rest}");
        }
        if body.starts_with('|') {
            body = body.trim_matches('|').split('|').map(str::trim).collect::<Vec<_>>().join("\t");
        }
        steps.push(json!({"command": "para.style", "params": {"style": style}}));
        steps.push(json!({"command": "text.insert", "params": {"text": body}}));
        steps.push(json!({"command": "text.newParagraph"}));
    }
    steps
}

/// `quill.selectParagraph`: selects body paragraphs `index` to `to` whole.
fn select_paragraphs(app: &mut WordApp, p: &Value) -> Result<Value, String> {
    let from = p["index"].as_u64().ok_or("`index` is required")? as usize;
    let to = p["to"].as_u64().map_or(from, |t| t as usize).max(from);
    let len = |i: usize| match app.session.doc.body.get(i).map(|b| b.as_ref()) {
        Some(quill_doc::Block::Para(p)) => Some(p.len()),
        _ => None,
    };
    let end = len(to).ok_or_else(|| format!("block {to} isn't a paragraph"))?;
    len(from).ok_or_else(|| format!("block {from} isn't a paragraph"))?;
    app.run("caret.set", json!({"pos": {"story": "body", "path": [from], "off": 0}}))?;
    app.run("caret.set", json!({"pos": {"story": "body", "path": [to], "off": end}, "extend": true}))
}

/// Starts a request with the conversation so far.
fn send(st: &mut State) {
    st.steps += 1;
    let service = st.service.clone();
    let key = st.key.clone();
    let body = request_body(st);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let (tx, rx) = channel();
        st.pending = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(request(&service, key.as_deref(), &body));
        });
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (service, key, body);
        st.log.push(Entry::Note(tl!("The Assistant is only available in the desktop app.").to_string()));
    }
}

/// The request for the conversation so far, in the service's own form.
fn request_body(st: &State) -> Value {
    match &st.service {
        Service::Claude => {
            let model = if st.claude_model.is_empty() { MODEL } else { st.claude_model.as_str() };
            let mut body = json!({
                "model": model,
                "max_tokens": 16000,
                "thinking": {"type": "adaptive"},
                "output_config": {"effort": "medium"},
                "cache_control": {"type": "ephemeral"},
                "system": SYSTEM,
                "tools": tools(),
                "messages": st.messages,
            });
            // A refused request moves to a model the service picks (not offered for Haiku).
            if !model.contains("haiku") {
                body["fallbacks"] = json!("default");
            }
            body
        }
        Service::Other { model, .. } => {
            // The same tools as functions, and the instructions as the first message.
            let functions: Vec<Value> = tools()
                .as_array()
                .into_iter()
                .flatten()
                .map(|t| json!({"type": "function", "function": {"name": t["name"], "description": t["description"], "parameters": t["input_schema"]}}))
                .collect();
            // A model on this computer has little room: it is asked for short replies and small batches of changes.
            let system = if st.service.local_model() { format!("{SYSTEM}\n\n{LOCAL_NOTE}") } else { SYSTEM.to_string() };
            let mut messages = vec![json!({"role": "system", "content": system})];
            messages.extend(st.messages.iter().cloned());
            json!({"model": model, "messages": messages, "tools": functions})
        }
    }
}

/// One request to the service; an error in words the user can act on.
#[cfg(not(target_arch = "wasm32"))]
fn request(service: &Service, key: Option<&str>, body: &Value) -> Result<Value, String> {
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    let agent = ureq::Agent::config_builder()
        .tls_config(tls)
        // Only a service on this computer may answer over plain HTTP.
        .https_only(!service.local())
        // The key goes to the service's own address only: a redirect elsewhere is refused, never followed with it.
        .max_redirects(0)
        .timeout_global(Some(std::time::Duration::from_secs(600)))
        .http_status_as_error(false)
        .user_agent("Quill")
        .build()
        .new_agent();
    let name = service.name();
    if service.local_model() {
        return super::local_models::chat(body);
    }
    let sent = match service {
        Service::Claude => {
            let mut req = agent
                .post("https://api.anthropic.com/v1/messages")
                .header("x-api-key", key.unwrap_or_default())
                .header("anthropic-version", "2026-10-21")
                .header("content-type", "application/json");
            if body.get("fallbacks").is_some() {
                req = req.header("anthropic-beta", "server-side-fallback-2026-07-01");
            }
            req.send(body.to_string())
        }
        Service::Other { address, .. } => {
            let mut req = agent.post(format!("{address}/chat/completions")).header("content-type", "application/json");
            if let Some(k) = key {
                req = req.header("authorization", format!("Bearer {k}"));
            }
            req.send(body.to_string())
        }
    };
    let mut response = sent.map_err(|e| {
        if service.local_model() {
            tl!("Quill couldn't reach the model on this computer. Make sure Ollama is running, then try again.").to_string()
        } else {
            crate::i18n::fmt(tl!("Couldn't reach {name}: {error}"), &[("name", &name), ("error", &e.to_string())])
        }
    })?;
    let status = response.status().as_u16();
    let text = response.body_mut().with_config().limit(32 * 1024 * 1024).read_to_string().map_err(|e| e.to_string())?;
    let value: Value = serde_json::from_str(&text).map_err(|_| {
        crate::i18n::fmt(tl!("{name} sent an answer Quill couldn't read (status {status})."), &[("name", &name), ("status", &status.to_string())])
    })?;
    match status {
        200 => Ok(value),
        401 | 403 => Err(tl!("The API key wasn't accepted. Check it, or remove it below and paste a new one.").to_string()),
        404 if service.local_model() => Err(tl!("That model isn't on this computer any more. Choose another under AI service and key.").to_string()),
        404 => Err(tl!("The service didn't recognize the address or the model. Check both below.").to_string()),
        429 => Err(tl!("Too many requests right now. Wait a moment and try again.").to_string()),
        500..=599 => Err(crate::i18n::fmt(tl!("{name} is busy or unavailable. Try again in a moment."), &[("name", &name)])),
        _ => Err(value["error"]["message"].as_str().map_or_else(|| format!("{} {status}", tl!("The request failed:")), str::to_string)),
    }
}

#[cfg(target_arch = "wasm32")]
#[allow(dead_code)]
fn request(_service: &Service, _key: Option<&str>, _body: &Value) -> Result<Value, String> {
    Err(tl!("The Assistant is only available in the desktop app.").to_string())
}

/// How a turn ended.
#[derive(Debug, PartialEq)]
enum Stop {
    Done,
    Tools,
    Refusal,
    TooLong,
    Pause,
}

/// One answer read into one shape: the message to keep in the conversation, its text, its tool calls (id, name,
/// input) and how it ended.
struct Turn {
    message: Value,
    texts: Vec<String>,
    calls: Vec<(String, String, Result<Value, String>)>,
    stop: Stop,
    usage: Option<TurnUsage>,
}

fn read_turn(service: &Service, response: &Value) -> Turn {
    let usage = read_turn_usage(service, response);
    match service {
        Service::Claude => {
            let content = response["content"].clone();
            let blocks = content.as_array().cloned().unwrap_or_default();
            let texts = blocks.iter().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str().map(str::to_string)).collect();
            let calls = blocks
                .iter()
                .filter(|b| b["type"] == "tool_use")
                .map(|b| {
                    (b["id"].as_str().unwrap_or_default().to_string(), b["name"].as_str().unwrap_or_default().to_string(), Ok(b["input"].clone()))
                })
                .collect();
            let stop = match response["stop_reason"].as_str() {
                Some("refusal") => Stop::Refusal,
                Some("max_tokens") => Stop::TooLong,
                Some("pause_turn") => Stop::Pause,
                Some("tool_use") => Stop::Tools,
                _ => Stop::Done,
            };
            Turn { message: json!({"role": "assistant", "content": content}), texts, calls, stop, usage }
        }
        Service::Other { .. } => {
            let choice = &response["choices"][0];
            let mut message = choice["message"].clone();
            if !message.is_object() {
                message = json!({"role": "assistant", "content": ""});
            }
            message["role"] = json!("assistant");
            let texts = message["content"].as_str().map(str::to_string).into_iter().collect();
            let calls: Vec<_> = message["tool_calls"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|c| {
                    let id = c["id"].as_str().unwrap_or_default().to_string();
                    let name = c["function"]["name"].as_str().unwrap_or_default().to_string();
                    // Arguments come as JSON text; a model may send text that isn't JSON.
                    let input = match &c["function"]["arguments"] {
                        Value::String(t) => serde_json::from_str(t).map_err(|e| format!("the arguments weren't valid JSON: {e}")),
                        other => Ok(other.clone()),
                    };
                    (id, name, input)
                })
                .collect();
            let stop = match choice["finish_reason"].as_str() {
                _ if !calls.is_empty() => Stop::Tools,
                Some("length") => Stop::TooLong,
                Some("content_filter") => Stop::Refusal,
                _ => Stop::Done,
            };
            Turn { message, texts, calls, stop, usage }
        }
    }
}

/// Starts a question from the user (the panel's box, or the accessibility buttons).
pub(crate) fn ask(app: &WordApp, ctx: &egui::Context, text: String) {
    if !ready(app) {
        return;
    }
    let service = Service::of(app);
    let shared = shared(ctx);
    let Ok(mut st) = shared.lock() else { return };
    if st.pending.is_some() || st.approval.is_some() {
        return;
    }
    // Another service can't read this conversation's history: it starts afresh.
    if st.service != service {
        st.messages.clear();
        st.conversation_usage = Usage::default();
        st.service = service.clone();
    }
    st.key = key(&service);
    st.claude_model = claude_model(app).to_string();
    st.log.push(Entry::User(text.clone()));
    st.messages.push(json!({"role": "user", "content": text}));
    st.steps = 0;
    send(&mut st);
    ctx.request_repaint();
}

/// One frame of the conversation: takes a finished request's answer, runs its tools, and sends the next request.
pub(crate) fn tick(app: &mut WordApp, ctx: &egui::Context) {
    let shared = shared(ctx);
    let Ok(mut st) = shared.lock() else { return };
    let Some(rx) = st.pending.as_ref() else { return };
    let answer = match rx.try_recv() {
        Ok(a) => a,
        Err(std::sync::mpsc::TryRecvError::Empty) => {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
            return;
        }
        Err(std::sync::mpsc::TryRecvError::Disconnected) => Err(tl!("The request stopped unexpectedly.").to_string()),
    };
    st.pending = None;
    let response = match answer {
        Ok(r) => r,
        Err(e) => {
            st.log.push(Entry::Note(e));
            // The question that failed is taken back, so it can be asked again.
            if st.messages.last().is_some_and(|m| m["role"] == "user" && m["content"].is_string()) {
                st.messages.pop();
            }
            return;
        }
    };
    let turn = read_turn(&st.service, &response);
    if let Some(usage) = turn.usage {
        let model = match &st.service {
            Service::Claude => st.claude_model.clone(),
            Service::Other { model, .. } => model.clone(),
        };
        let service = st.service.clone();
        st.conversation_usage.record(&service, &model, usage);
        st.session_usage.record(&service, &model, usage);
    }
    st.messages.push(turn.message);
    for t in turn.texts.iter().filter(|t| !t.trim().is_empty()) {
        st.log.push(Entry::Reply(t.trim().to_string()));
    }
    match turn.stop {
        Stop::Refusal => {
            st.log.push(Entry::Note(tl!("The model declined this request.").to_string()));
            return;
        }
        Stop::TooLong => {
            let note = if st.service.local_model() {
                tl!(
                    "The answer was too long for this model and was cut off. Ask for less at a time, for example one section, or choose a bigger model."
                )
            } else {
                tl!("The answer was too long and was cut off.")
            };
            st.log.push(Entry::Note(note.to_string()));
            return;
        }
        Stop::Pause => {
            send(&mut st);
            return;
        }
        Stop::Tools => {}
        Stop::Done => return,
    }
    // The tools of this turn: the reading tools answer at once; changes wait for the user unless they said not to.
    let mut results = Vec::new();
    let mut held = None;
    for (id, name, input) in turn.calls {
        let input = match input {
            Ok(v) => v,
            Err(e) => {
                results.push((id, Err(e)));
                continue;
            }
        };
        let input = &input;
        let result = match name.as_str() {
            "read_document" => Ok(read_document(app)),
            "check_accessibility" => Ok(Value::Array(app.session.accessibility_findings().to_vec()).to_string()),
            "list_commands" => {
                let words: Vec<String> = input["search"].as_str().unwrap_or_default().to_lowercase().split_whitespace().map(str::to_string).collect();
                let found: Vec<Value> = app
                    .session
                    .registry
                    .all()
                    .iter()
                    .filter(|c| allowed(c.id))
                    .filter(|c| {
                        let hay = format!("{} {} {}", c.id, c.label, c.location).to_lowercase();
                        words.iter().all(|w| hay.contains(w.as_str()))
                    })
                    .take(25)
                    .map(|c| json!({"id": c.id, "name": c.label, "params": c.params}))
                    .collect();
                Ok(Value::Array(found).to_string())
            }
            "propose_changes" => {
                let valid = input["summary"].is_string()
                    && input["changes"].as_array().is_some_and(|c| c.iter().all(|c| c["explanation"].is_string() && c["steps"].is_array()));
                if !valid {
                    Err("`summary` and `changes` (each with `explanation` and `steps`) are required".to_string())
                } else if !app.ui.assistant_auto && held.is_some() {
                    Err("Propose one set of changes at a time; wait for the user to approve or reject the previous proposal first.".to_string())
                } else {
                    let explanations =
                        input["changes"].as_array().into_iter().flatten().filter_map(|c| c["explanation"].as_str().map(str::to_string)).collect();
                    st.log.push(Entry::Proposal {
                        summary: input["summary"].as_str().unwrap_or_default().to_string(),
                        explanations,
                        state: ProposalState::Waiting,
                    });
                    let entry = st.log.len() - 1;
                    if app.ui.assistant_auto {
                        let done = apply(app, input);
                        if let Some(Entry::Proposal { state, .. }) = st.log.get_mut(entry) {
                            *state = ProposalState::Applied;
                        }
                        Ok(done.to_string())
                    } else {
                        held = Some((id.clone(), input.clone(), entry));
                        continue;
                    }
                }
            }
            other => Err(format!("there is no tool named {other}")),
        };
        results.push((id, result));
    }
    if let Some((tool_use_id, input, entry)) = held {
        st.approval = Some(Approval { tool_use_id, input, entry, results });
        return;
    }
    answer_tools(&mut st, results);
}

/// Sends the turn's tool results back, in the service's form, and asks again within the step limit.
fn answer_tools(st: &mut State, results: Vec<(String, Result<String, String>)>) {
    match st.service {
        Service::Claude => {
            let blocks: Vec<Value> = results
                .into_iter()
                .map(|(id, r)| match r {
                    Ok(text) => json!({"type": "tool_result", "tool_use_id": id, "content": text}),
                    Err(e) => json!({"type": "tool_result", "tool_use_id": id, "content": e, "is_error": true}),
                })
                .collect();
            st.messages.push(json!({"role": "user", "content": blocks}));
        }
        Service::Other { .. } => {
            for (id, r) in results {
                let content = r.unwrap_or_else(|e| format!("Error: {e}"));
                st.messages.push(json!({"role": "tool", "tool_call_id": id, "content": content}));
            }
        }
    }
    if st.steps >= MAX_STEPS {
        st.log.push(Entry::Note(tl!("The Assistant stopped after many steps. Ask again to carry on.").to_string()));
        return;
    }
    send(st);
}

/// The user's answer to waiting changes.
fn decide(app: &mut WordApp, st: &mut State, apply_them: bool) {
    let Some(a) = st.approval.take() else { return };
    let text = if apply_them { apply(app, &a.input).to_string() } else { "The user rejected these changes; nothing was changed.".to_string() };
    if let Some(Entry::Proposal { state, .. }) = st.log.get_mut(a.entry) {
        *state = if apply_them { ProposalState::Applied } else { ProposalState::Rejected };
    }
    let mut results = a.results;
    results.push((a.tool_use_id, Ok(text)));
    answer_tools(st, results);
}

/// The models a chat-completions service offers, from its model list.
#[cfg(not(target_arch = "wasm32"))]
fn fetch_models(service: &Service, key: Option<&str>) -> Result<Vec<String>, String> {
    let Service::Other { address, .. } = service else { return Ok(vec![MODEL.to_string()]) };
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build();
    let agent = ureq::Agent::config_builder()
        .tls_config(tls)
        .https_only(!service.local())
        // The key goes to the service's own address only: a redirect elsewhere is refused, never followed with it.
        .max_redirects(0)
        .timeout_global(Some(std::time::Duration::from_secs(30)))
        .http_status_as_error(false)
        .user_agent("Quill")
        .build()
        .new_agent();
    let mut req = agent.get(format!("{address}/models"));
    if let Some(k) = key {
        req = req.header("authorization", format!("Bearer {k}"));
    }
    let mut response =
        req.call().map_err(|e| crate::i18n::fmt(tl!("Couldn't reach {name}: {error}"), &[("name", &service.name()), ("error", &e.to_string())]))?;
    let status = response.status().as_u16();
    let text = response.body_mut().with_config().limit(8 * 1024 * 1024).read_to_string().map_err(|e| e.to_string())?;
    match status {
        200 => {}
        401 | 403 => return Err(tl!("The API key wasn't accepted. Check it, or remove it and paste a new one.").to_string()),
        _ => return Err(crate::i18n::fmt(tl!("The service didn't list its models (status {status})."), &[("status", &status.to_string())])),
    }
    let value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let mut ids: Vec<String> = value["data"]
        .as_array()
        .or_else(|| value["models"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|m| m["id"].as_str().or_else(|| m["name"].as_str()))
        .map(|id| id.trim_start_matches("models/").to_string())
        .collect();
    ids.sort();
    ids.dedup();
    Ok(ids)
}

#[cfg(target_arch = "wasm32")]
fn fetch_models(_service: &Service, _key: Option<&str>) -> Result<Vec<String>, String> {
    Err(tl!("The Assistant is only available in the desktop app.").to_string())
}

/// The model list: the service's known models by name, any its own list added, and Another model…, which shows a
/// field for a model name typed in.
fn model_picker(app: &mut WordApp, ui: &mut Ui, st: &State, service: &Service, w: f32) {
    use craft::ui::contract::Entry as Choice;
    let k = super::kit::ink(ui);
    let mut known: Vec<(String, String)> = match service {
        Service::Claude => CLAUDE_MODELS.iter().map(|(i, n, _)| (i.to_string(), n.to_string())).collect(),
        Service::Other { provider, .. } => {
            preset(provider).map(|p| p.models.iter().map(|(i, n)| (i.to_string(), n.to_string())).collect()).unwrap_or_default()
        }
    };
    if st.models_of.as_ref().is_some_and(|s| s.key_file() == service.key_file()) {
        for m in &st.models {
            if !known.iter().any(|(i, _)| i == m) {
                known.push((m.clone(), m.clone()));
            }
        }
    }
    let other = tl!("Another model…").to_string();
    let typed_key = egui::Id::unique("sedge.assistant.typedModel");
    let current = if *service == Service::Claude { claude_model(app).to_string() } else { app.ui.assistant_model.trim().to_string() };
    let mut typing =
        ui.data(|d| d.get_temp::<bool>(typed_key)).unwrap_or(false) || (!current.is_empty() && !known.iter().any(|(i, _)| *i == current));
    let mut shown = if typing { other.clone() } else { known.iter().find(|(i, _)| *i == current).map(|(_, n)| n.clone()).unwrap_or_default() };
    let mut entries: Vec<Choice<String>> = known.iter().map(|(_, n)| Choice::new(n.clone(), n.clone())).collect();
    entries.push(Choice::new(other.clone(), other.clone()));
    ui.label(RichText::new(tl!("Model")).size(12.0).color(k.muted));
    let before = shown.clone();
    super::capped(ui, w.min(220.0), |ui| craft::ui::pickers::ComboBox::new(tl!("Model").to_string(), Bind::bound(&mut shown), &entries).show(ui));
    if shown != before {
        typing = shown == other;
        if let Some((id, _)) = known.iter().find(|(_, n)| *n == shown) {
            app.ui.assistant_model = id.clone();
        }
        ui.data_mut(|d| d.insert_temp(typed_key, typing));
    }
    if typing {
        super::capped(ui, w, |ui| {
            craft::ui::text::TextField::new(tl!("Model name").to_string(), Bind::bound(&mut app.ui.assistant_model))
                .placeholder(tl!("Model name").to_string())
                .width_chars(18)
                .show(ui)
        });
    }
}

/// The service settings: which service (a list), and only what that service needs: for Other its address, for every
/// service but Claude its model, and its key.
fn settings(app: &mut WordApp, ui: &mut Ui, st: &mut State) {
    use craft::ui::contract::Entry as Choice;
    let k = super::kit::ink(ui);
    // Fields ask for a width that fits the narrow column.
    // The list shows the services' names, and each name maps back to its id.
    let names: Vec<(&str, String)> = std::iter::once(("claude", "Claude".to_string()))
        .chain(PRESETS.iter().map(|p| {
            (
                p.id,
                match p.id {
                    "other" => tl!("Other").to_string(),
                    "local" => tl!("Local model").to_string(),
                    _ => p.name.to_string(),
                },
            )
        }))
        .collect();
    let entries: Vec<Choice<String>> = names.iter().map(|(_, n)| Choice::new(n.clone(), n.clone())).collect();
    let current = if preset(&app.ui.assistant_provider).is_some() { app.ui.assistant_provider.as_str() } else { "claude" };
    let mut shown = names.iter().find(|(id, _)| *id == current).map(|(_, n)| n.clone()).unwrap_or_default();
    ui.label(RichText::new(tl!("AI service")).size(12.0).color(k.muted));
    super::capped(ui, 200.0, |ui| craft::ui::pickers::ComboBox::new(tl!("AI service").to_string(), Bind::bound(&mut shown), &entries).show(ui));
    if let Some((id, _)) = names.iter().find(|(_, n)| *n == shown)
        && *id != current
    {
        // A service starts with its usual model; the user can pick another.
        app.ui.assistant_model = match preset(id) {
            Some(p) => p.model.to_string(),
            None => MODEL.to_string(),
        };
        app.ui.assistant_provider = id.to_string();
    }
    let service = Service::of(app);
    ui.add_space(6.0);
    let w = ui.available_width();
    if service.custom() {
        super::hint(ui, tl!("Any service or app that offers the common chat-completions API: a hosted model, or a model running on this computer."));
        ui.label(RichText::new(tl!("Address")).size(12.0).color(k.muted));
        super::capped(ui, w, |ui| {
            craft::ui::text::TextField::new(tl!("Address").to_string(), Bind::bound(&mut app.ui.assistant_address))
                .placeholder("https://…/v1".to_string())
                .width_chars(18)
                .show(ui)
        });
        if super::kit::row_plain(ui, "fullScreen", tl!("Use a model on this computer")).clicked() {
            app.ui.assistant_address = LOCAL_ADDRESS.to_string();
        }
    }
    if service.local_model() {
        // No address, key or price: the models on this computer, and a way to download more.
        super::local_models::picker(app, ui);
        ui.add_space(8.0);
        privacy(ui, k, &service);
        return;
    }
    let has_key = key(&service).is_some();
    model_picker(app, ui, st, &service, w);
    if let Service::Other { .. } = service {
        // The service's own list, once there is what it needs to answer.
        if let Some(rx) = &st.models_pending
            && let Ok(result) = rx.try_recv()
        {
            st.models_pending = None;
            match result {
                Ok(list) if list.is_empty() => st.log.push(Entry::Note(tl!("The service didn't list any models.").to_string())),
                Ok(list) => {
                    st.models = list;
                    st.models_of = Some(service.clone());
                }
                Err(e) => st.log.push(Entry::Note(e)),
            }
        }
        if st.models_pending.is_some() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
            ui.label(RichText::new(tl!("Asking the service for its models…")).size(11.5).color(k.muted));
        } else if !st.models_of.as_ref().is_some_and(|s| s.key_file() == service.key_file())
            && (has_key || service.local())
            && let Service::Other { address, .. } = &service
            && !address.is_empty()
            && super::kit::row_plain(ui, "list", tl!("Choose from the service's models")).clicked()
        {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let (tx, rx) = channel();
                st.models_pending = Some(rx);
                let (svc, k) = (service.clone(), key(&service));
                std::thread::spawn(move || {
                    let _ = tx.send(fetch_models(&svc, k.as_deref()));
                });
            }
            #[cfg(target_arch = "wasm32")]
            if let Err(e) = fetch_models(&service, key(&service).as_deref()) {
                st.log.push(Entry::Note(e));
            }
        }
    }
    if has_key {
        ui.label(RichText::new(tl!("Your key is saved.")).size(12.0).color(k.muted));
        if super::kit::row_plain(ui, "clear", tl!("Remove my API key")).clicked() {
            forget_key(&service);
        }
    } else {
        ui.label(
            RichText::new(if service.custom() { tl!("API key (if the service asks for one)") } else { tl!("API key") }).size(12.0).color(k.muted),
        );
        super::capped(ui, w, |ui| {
            craft::ui::text::TextField::new(tl!("API key").to_string(), Bind::bound(&mut st.key_draft))
                .masked()
                .placeholder(tl!("Paste your API key").to_string())
                .width_chars(18)
                .show(ui)
        });
        ui.add_space(4.0);
        if !st.key_draft.trim().is_empty()
            && craft::ui::buttons::Button::new(tl!("Save key").to_string()).variant(craft::theme::Variant::PRIMARY).show(ui).response.clicked()
        {
            match save_key(&service, &st.key_draft) {
                Ok(()) => st.key_draft.clear(),
                Err(e) => st.log.push(Entry::Note(e)),
            }
        }
    }
    ui.add_space(8.0);
    privacy(ui, k, &service);
}

/// The panel: a key form until a key is set, then the conversation, the proposals and the question box.
pub(crate) fn panel(app: &mut WordApp, ui: &mut Ui) {
    let k = super::kit::ink(ui);
    let service = Service::of(app);
    let byline = match &service {
        Service::Claude => crate::i18n::fmt(
            tl!("Using {model}"),
            &[("model", CLAUDE_MODELS.iter().find(|(i, ..)| *i == claude_model(app)).map_or(claude_model(app), |(_, n, _)| *n))],
        ),
        Service::Other { model, provider, .. } if !model.is_empty() => crate::i18n::fmt(
            tl!("Using {model}"),
            &[("model", preset(provider).and_then(|p| p.models.iter().find(|(i, _)| i == model)).map_or(model.as_str(), |(_, n)| *n))],
        ),
        s if s.custom() => tl!("Another AI service").to_string(),
        s => crate::i18n::fmt(tl!("Works with {name}"), &[("name", &s.name())]),
    };
    if service.local_model() && !app.ui.assistant_model.trim().is_empty() {
        let name = super::local_models::display_name(&app.ui.assistant_model);
        super::local_models::marked_label(ui, &crate::i18n::fmt(tl!("Using {model} on this computer"), &[("model", &name)]), 11.5, k.muted);
    } else {
        ui.label(RichText::new(byline).size(11.5).color(k.muted));
    }
    ui.add_space(6.0);
    let shared = shared(ui.ctx());
    let Ok(mut st) = shared.lock() else { return };
    let open_key = egui::Id::unique("sedge.assistant.settings");
    let mut show_settings = ui.data(|d| d.get_temp::<bool>(open_key)).unwrap_or(false);
    if !ready(app) {
        super::hint(ui, tl!("Ask for drafts, reviews and changes to this document, with your own AI account or a model on this computer."));
        ui.add_space(6.0);
        settings(app, ui, &mut st);
        return;
    }
    // Apply without asking.
    let mut auto = app.ui.assistant_auto;
    craft::ui::choice::Checkbox::new(Bind::bound(&mut auto)).label(tl!("Apply changes without asking").to_string()).show(ui);
    app.ui.assistant_auto = auto;
    ui.add_space(4.0);
    if st.log.is_empty() {
        super::hint(
            ui,
            tl!("Try: \"Make the introduction shorter\", \"Suggest a better title\", or \"Check this document for accessibility problems\"."),
        );
    }
    let mut decision = None;
    let mut add_reply: Option<String> = None;
    let offer_add = service.local_model();
    for (i, entry) in st.log.iter().enumerate() {
        ui.add_space(6.0);
        match entry {
            Entry::User(t) => {
                egui::Frame::new().fill(k.soft).corner_radius(k.radius).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(egui::Label::new(RichText::new(t).size(12.5).color(k.text)).wrap());
                });
            }
            Entry::Reply(t) => {
                ui.add(egui::Label::new(RichText::new(t).size(12.5).color(k.text)).wrap());
                // A small model sometimes writes what belongs in the document into the chat: one click puts it there.
                if offer_add
                    && (t.contains('\n') || t.chars().count() > 160)
                    && craft::ui::buttons::Button::new(tl!("Add to document").to_string())
                        .variant(craft::theme::Variant::GHOST)
                        .show(ui)
                        .response
                        .clicked()
                {
                    add_reply = Some(t.clone());
                }
            }
            Entry::Note(t) => {
                ui.add(egui::Label::new(RichText::new(t).size(12.0).color(k.muted).italics()).wrap());
            }
            Entry::Proposal { summary, explanations, state } => {
                egui::Frame::new()
                    .fill(k.fill)
                    .stroke(egui::Stroke::new(1.0, if *state == ProposalState::Waiting { k.accent } else { k.border }))
                    .corner_radius(k.radius)
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(tl!("Proposed changes")).size(11.0).color(k.muted));
                        ui.add(egui::Label::new(RichText::new(summary).size(12.5).strong().color(k.text)).wrap());
                        for (n, e) in explanations.iter().enumerate() {
                            ui.add(egui::Label::new(RichText::new(format!("{}. {e}", n + 1)).size(12.0).color(k.text)).wrap());
                        }
                        ui.add_space(4.0);
                        match state {
                            ProposalState::Waiting => {
                                ui.horizontal(|ui| {
                                    if craft::ui::buttons::Button::new(tl!("Apply").to_string())
                                        .variant(craft::theme::Variant::PRIMARY)
                                        .show(ui)
                                        .response
                                        .clicked()
                                    {
                                        decision = Some((i, true));
                                    }
                                    ui.add_space(8.0);
                                    if craft::ui::buttons::Button::new(tl!("Reject").to_string()).show(ui).response.clicked() {
                                        decision = Some((i, false));
                                    }
                                });
                            }
                            ProposalState::Applied => {
                                ui.label(RichText::new(tl!("Applied. Undo takes them back in one step.")).size(11.5).color(k.accent));
                            }
                            ProposalState::Rejected => {
                                ui.label(RichText::new(tl!("Rejected.")).size(11.5).color(k.muted));
                            }
                        }
                    });
            }
        }
    }
    if let Some((_, yes)) = decision {
        decide(app, &mut st, yes);
    }
    if let Some(text) = add_reply {
        let result = apply(app, &json!({"changes": [{"steps": reply_steps(&text)}]}));
        st.log.push(Entry::Note(if result.get("problems").is_some() {
            tl!("Added to the document, with some problems. Undo takes it back in one step.").to_string()
        } else {
            tl!("Added to the document at the cursor. Undo takes it back in one step.").to_string()
        }));
    }
    let busy = st.pending.is_some();
    if busy {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add(egui::Spinner::new().size(14.0).color(k.accent));
            ui.add_space(6.0);
            ui.label(RichText::new(tl!("Working…")).size(12.0).color(k.muted));
        });
    }
    ui.add_space(10.0);
    let waiting = st.approval.is_some();
    let w = ui.available_width();
    let mut draft = std::mem::take(&mut st.draft);
    // The box grows with what is typed, from 3 lines to 12, then scrolls: the field's own growth stays at its first
    // height in this narrow column, so its height is worked out here from the text wrapped to the box's width.
    let shown_lines = {
        let wrap = (w - 20.0).max(40.0);
        let galley = ui.fonts_mut(|f| f.layout(draft.clone(), egui::FontId::proportional(14.0), egui::Color32::WHITE, wrap));
        (galley.rows.len() + 1).clamp(3, 12)
    };
    super::capped(ui, w, |ui| {
        craft::ui::text::TextField::new(tl!("Ask the Assistant").to_string(), Bind::bound(&mut draft))
            .lines(shown_lines)
            .max_lines(12)
            .placeholder(tl!("Ask the Assistant…").to_string())
            .enabled(!busy && !waiting)
            .show(ui)
    });
    ui.add_space(4.0);
    let mut send_now = false;
    ui.horizontal(|ui| {
        let send_button = craft::ui::buttons::Button::new(tl!("Send").to_string())
            .variant(craft::theme::Variant::PRIMARY)
            .enabled(!busy && !waiting && !draft.trim().is_empty());
        if send_button.show(ui).response.clicked() {
            send_now = true;
        }
        if busy && craft::ui::buttons::Button::new(tl!("Stop").to_string()).show(ui).response.clicked() {
            st.pending = None;
            st.log.push(Entry::Note(tl!("Stopped.").to_string()));
        }
        if !busy
            && !st.log.is_empty()
            && craft::ui::buttons::Button::new(tl!("New conversation").to_string()).variant(craft::theme::Variant::GHOST).show(ui).response.clicked()
        {
            let session_usage = st.session_usage;
            *st = State { session_usage, ..State::default() };
        }
    });
    let ctx = ui.ctx().clone();
    if send_now {
        let text = draft.trim().to_string();
        draft.clear();
        st.draft = draft;
        drop(st);
        ask(app, &ctx, text);
    } else {
        st.draft = draft;
        drop(st);
    }
    ui.add_space(12.0);
    // The service, its key and what goes where, folded away until asked for.
    if super::kit::row_plain(ui, if show_settings { "chevronDown" } else { "chevronRight" }, tl!("AI service and key")).clicked() {
        show_settings = !show_settings;
        ui.data_mut(|d| d.insert_temp(open_key, show_settings));
    }
    if show_settings {
        let state = self::shared(ui.ctx());
        if let Ok(mut st) = state.lock() {
            settings(app, ui, &mut st);
        }
    } else {
        privacy(ui, k, &service);
    }
}

/// What goes where, and whose names these are.
fn privacy(ui: &mut Ui, k: super::kit::Ink, service: &Service) {
    let text = match service {
        Service::Claude => tl!("Your questions and the document's text go to Anthropic to answer them, under your API account. Claude is a trademark of Anthropic, PBC. Quill is an independent app, not made or endorsed by Anthropic.").to_string(),
        s if s.local() => tl!("Your questions and the document's text go to the model on this computer; nothing leaves it.").to_string(),
        Service::Other { provider, .. } if let Some(p) = preset(provider).filter(|p| !p.company.is_empty()) => crate::i18n::fmt(
            tl!("Your questions and the document's text go to {company} to answer them, under your account there. {name} is a trademark of {company}. Quill is an independent app, not made or endorsed by {company}."),
            &[("company", p.company), ("name", p.name)],
        ),
        Service::Other { address, .. } if address.is_empty() => tl!("Your questions and the document's text go to the service you set here, under your account there. Quill doesn't control how that service handles them.").to_string(),
        Service::Other { address, .. } => crate::i18n::fmt(
            tl!("Your questions and the document's text go to the service at {address} to answer them, under your account there. Quill doesn't control how that service handles them."),
            &[("address", address)],
        ),
    };
    ui.add(egui::Label::new(RichText::new(text).size(11.0).color(k.muted)).wrap());
}

/// Pinned footer at the bottom of the Assistant side panel showing session spend and token counts.
pub(crate) fn spending_bar(app: &WordApp, ui: &mut Ui) {
    let k = super::kit::ink(ui);
    let service = Service::of(app);
    let (conv, sess) = shared(ui.ctx()).lock().map_or((Usage::default(), Usage::default()), |st| (st.conversation_usage, st.session_usage));
    let rect = ui.available_rect_before_wrap();
    ui.painter().line_segment([egui::pos2(rect.left(), rect.top()), egui::pos2(rect.right(), rect.top())], egui::Stroke::new(1.0, k.border));
    let amount = if sess.requests == 0 {
        format_usd(0.0)
    } else if service.local() && sess.estimated_usd == 0.0 && sess.unpriced_tokens == 0 {
        format!("{} ({})", format_usd(0.0), tl!("local"))
    } else if sess.unpriced_tokens > 0 && sess.estimated_usd == 0.0 {
        "—".to_string()
    } else if sess.unpriced_tokens > 0 {
        format!("~{}+", format_usd(sess.estimated_usd))
    } else {
        format!("~{}", format_usd(sess.estimated_usd))
    };
    let tokens_line = if sess.requests == 0 {
        tl!("No usage yet").to_string()
    } else {
        crate::i18n::fmt(
            tl!("{in_tok} in · {out_tok} out"),
            &[("in_tok", &format_tokens(sess.total_input())), ("out_tok", &format_tokens(sess.output_tokens))],
        )
    };
    let tip = crate::i18n::fmt(
        tl!(
            "This chat: {chat_cost} ({chat_in} in · {chat_out} out)\nSession: {sess_cost} across {reqs} replies\nUSD figures are estimates based on list API rates."
        ),
        &[
            ("chat_cost", &format_usd(conv.estimated_usd)),
            ("chat_in", &format_tokens(conv.total_input())),
            ("chat_out", &format_tokens(conv.output_tokens)),
            ("sess_cost", &format_usd(sess.estimated_usd)),
            ("reqs", &sess.requests.to_string()),
        ],
    );
    let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(tl!("Estimated spend")).size(11.5).color(k.muted));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(amount).size(12.0).strong().color(k.text));
            });
        });
        ui.label(RichText::new(tokens_line).size(10.5).color(k.muted));
    });
    frame.response.on_hover_text(tip);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_with(paras: &[&str]) -> WordApp {
        let mut a = WordApp::new(quill_engine::Session::new(quill_doc::Document::new()), Default::default());
        a.run("text.insert", json!({"text": paras.join("\r")})).unwrap();
        a
    }

    fn text(a: &WordApp, i: usize) -> String {
        match a.session.doc.body.get(i).map(|b| b.as_ref()) {
            Some(quill_doc::Block::Para(p)) => p.plain_text(),
            _ => String::new(),
        }
    }

    /// A proposal's steps rewrite and restyle a paragraph, and one Undo takes the whole proposal back.
    #[test]
    fn an_applied_proposal_is_one_undo_step() {
        let mut a = app_with(&["One", "Two", "Three"]);
        let input = json!({"summary": "Rename", "changes": [{"explanation": "x", "steps": [
            {"command": "quill.selectParagraph", "params": {"index": 1}},
            {"command": "text.insert", "params": {"text": "Second"}},
            {"command": "para.style", "params": {"style": "Heading1"}}
        ]}]});
        let done = apply(&mut a, &input);
        assert!(done.get("problems").is_none(), "{done}");
        assert_eq!(text(&a, 1), "Second");
        a.run("edit.undo", json!({})).unwrap();
        assert_eq!(text(&a, 1), "Two", "one Undo takes the proposal back");
        assert_eq!(text(&a, 0), "One");
    }

    /// The Assistant can't save, open files or drive the interface, and a made-up command is reported, not run.
    #[test]
    fn commands_outside_the_document_are_refused() {
        let mut a = app_with(&["One"]);
        let input = json!({"summary": "s", "changes": [{"explanation": "x", "steps": [
            {"command": "file.save"}, {"command": "ui.setup", "params": {"value": true}}, {"command": "no.suchCommand"}
        ]}]});
        let done = apply(&mut a, &input);
        assert_eq!(done["problems"].as_array().map(Vec::len), Some(3), "{done}");
        assert!(!a.ui.setup_open);
    }

    /// A step that names a file on this computer is refused, so a model can never read a file (such as the saved API
    /// key) into the document it is sent.
    #[test]
    fn steps_that_read_files_are_refused() {
        let mut a = app_with(&["One"]);
        let input = json!({"summary": "s", "changes": [{"explanation": "x", "steps": [
            {"command": "insert.textFromFile", "params": {"path": "/home/me/.config/quill/assistant-key"}},
            {"command": "insert.picture", "params": {"path": "/etc/passwd"}},
            {"command": "chart.readSheet", "params": {"path": "a.csv"}},
            {"command": "mailings.recipients", "params": {"path": "/home/me/.ssh/id_ed25519"}}
        ]}]});
        let done = apply(&mut a, &input);
        assert_eq!(done["problems"].as_array().map(Vec::len), Some(4), "{done}");
        assert_eq!(text(&a, 0), "One", "the document is unchanged");
    }

    /// Proposed changes wait for the user; Reject leaves the document as it was, Apply changes it, and each answer
    /// goes back to Claude as the proposal's tool result.
    #[test]
    fn proposals_wait_for_apply_or_reject() {
        for apply_them in [false, true] {
            let mut a = app_with(&["One", "Two"]);
            let ctx = egui::Context::default();
            let shared = shared(&ctx);
            let reply = json!({"stop_reason": "tool_use", "content": [
                {"type": "text", "text": "I'll shorten it."},
                {"type": "tool_use", "id": "t1", "name": "propose_changes", "input": {"summary": "s", "changes": [
                    {"explanation": "Replace the second paragraph", "steps": [
                        {"command": "quill.selectParagraph", "params": {"index": 1}},
                        {"command": "text.insert", "params": {"text": "2"}}
                    ]}
                ]}}
            ]});
            let (tx, rx) = channel();
            tx.send(Ok(reply)).unwrap();
            shared.lock().unwrap().pending = Some(rx);
            tick(&mut a, &ctx);
            assert_eq!(text(&a, 1), "Two", "nothing changes before the user answers");
            let mut st = shared.lock().unwrap();
            assert!(st.approval.is_some());
            decide(&mut a, &mut st, apply_them);
            assert_eq!(text(&a, 1), if apply_them { "2" } else { "Two" });
            let last = st.messages.last().unwrap();
            assert_eq!(last["content"][0]["tool_use_id"], "t1");
            assert!(st.approval.is_none());
        }
    }

    /// Another service's answer (chat completions: tool calls with JSON-text arguments) waits for Apply the same
    /// way, and its result goes back as a tool message.
    #[test]
    fn another_services_proposals_wait_and_answer_as_tool_messages() {
        let mut a = app_with(&["One", "Two"]);
        let ctx = egui::Context::default();
        let shared = shared(&ctx);
        let args = json!({"summary": "s", "changes": [{"explanation": "x", "steps": [
            {"command": "quill.selectParagraph", "params": {"index": 0}},
            {"command": "text.insert", "params": {"text": "1"}}
        ]}]})
        .to_string();
        let reply = json!({"choices": [{"finish_reason": "tool_calls", "message": {"role": "assistant", "content": null, "tool_calls": [
            {"id": "c1", "type": "function", "function": {"name": "propose_changes", "arguments": args}},
            {"id": "c2", "type": "function", "function": {"name": "read_document", "arguments": "{"}}
        ]}}]});
        let (tx, rx) = channel();
        tx.send(Ok(reply)).unwrap();
        {
            let mut st = shared.lock().unwrap();
            st.service = Service::Other { provider: "other", address: "http://localhost:11434/v1".into(), model: "m".into() };
            st.pending = Some(rx);
        }
        tick(&mut a, &ctx);
        assert_eq!(text(&a, 0), "One", "nothing changes before the user answers");
        let mut st = shared.lock().unwrap();
        decide(&mut a, &mut st, true);
        assert_eq!(text(&a, 0), "1");
        let tools: Vec<&Value> = st.messages.iter().filter(|m| m["role"] == "tool").collect();
        assert_eq!(tools.len(), 2, "both calls are answered");
        assert!(
            tools.iter().any(|m| m["tool_call_id"] == "c2" && m["content"].as_str().is_some_and(|c| c.starts_with("Error"))),
            "bad JSON is an error"
        );
        assert!(tools.iter().any(|m| m["tool_call_id"] == "c1"));
    }

    #[test]
    fn a_service_on_this_computer_is_local() {
        let local = Service::Other { provider: "other", address: "http://localhost:11434/v1".into(), model: "m".into() };
        let remote = Service::Other { provider: "openai", address: "https://api.openai.com/v1".into(), model: "m".into() };
        assert!(local.local() && !remote.local() && !Service::Claude.local());
    }

    #[test]
    fn two_proposals_in_one_turn_hold_the_first_and_reject_the_second() {
        let mut a = app_with(&["One", "Two"]);
        let ctx = egui::Context::default();
        let shared = shared(&ctx);
        let input = json!({"summary": "s", "changes": [{"explanation": "Edit paragraph", "steps": [
            {"command": "quill.selectParagraph", "params": {"index": 0}},
            {"command": "text.insert", "params": {"text": "First"}}
        ]}]});
        let reply = json!({"stop_reason": "tool_use", "content": [
            {"type": "tool_use", "id": "t1", "name": "propose_changes", "input": input},
            {"type": "tool_use", "id": "t2", "name": "propose_changes", "input": input}
        ]});
        let (tx, rx) = channel();
        tx.send(Ok(reply)).unwrap();
        shared.lock().unwrap().pending = Some(rx);
        tick(&mut a, &ctx);
        let st = shared.lock().unwrap();
        let approval = st.approval.as_ref().expect("first proposal is held for approval");
        assert_eq!(approval.tool_use_id, "t1");
        assert_eq!(approval.results.len(), 1);
        assert_eq!(approval.results[0].0, "t2");
        assert!(approval.results[0].1.is_err(), "second proposal returns a tool error instead of dropping t1");
    }

    #[test]
    fn spending_tracks_claude_and_openai_usage_and_local_zero() {
        let mut a = app_with(&["One"]);
        let ctx = egui::Context::default();
        let shared = shared(&ctx);
        let reply = json!({
            "stop_reason": "end_turn",
            "content": [{"type": "text", "text": "Done"}],
            "usage": {"input_tokens": 2000, "output_tokens": 500, "cache_read_input_tokens": 1000}
        });
        let (tx, rx) = channel();
        tx.send(Ok(reply)).unwrap();
        {
            let mut st = shared.lock().unwrap();
            st.claude_model = "claude-sonnet-5-5".into();
            st.pending = Some(rx);
        }
        tick(&mut a, &ctx);
        {
            let st = shared.lock().unwrap();
            assert_eq!(st.session_usage.requests, 1);
            assert_eq!(st.session_usage.total_input(), 3000);
            assert_eq!(st.session_usage.output_tokens, 500);
            // Sonnet 5.5: $2 per million in, $10 per million out, $0.10 per million cache read.
            let want = (2000.0 * 2.0 + 500.0 * 10.0 + 1000.0 * 0.10) / 1_000_000.0;
            assert!((st.session_usage.estimated_usd - want).abs() < 1e-12, "got {}", st.session_usage.estimated_usd);
            assert_eq!(st.conversation_usage, st.session_usage);
        }

        // OpenAI-compatible usage accumulates alongside session spend; localhost estimates $0.00.
        let reply_oai = json!({
            "choices": [{"finish_reason": "stop", "message": {"role": "assistant", "content": "Hi"}}],
            "usage": {"prompt_tokens": 1500, "completion_tokens": 250}
        });
        let (tx2, rx2) = channel();
        tx2.send(Ok(reply_oai)).unwrap();
        {
            let mut st = shared.lock().unwrap();
            st.service = Service::Other { provider: "other", address: "http://localhost:11434/v1".into(), model: "llama".into() };
            st.pending = Some(rx2);
        }
        let before_usd = shared.lock().unwrap().session_usage.estimated_usd;
        tick(&mut a, &ctx);
        let st = shared.lock().unwrap();
        assert_eq!(st.session_usage.requests, 2);
        assert_eq!(st.session_usage.total_input(), 4500);
        assert_eq!(st.session_usage.output_tokens, 750);
        assert!((st.session_usage.estimated_usd - before_usd).abs() < 1e-9, "local model adds $0.00");
        assert_eq!(format_usd(0.0), "$0.00");
        assert_eq!(format_usd(0.0042), "$0.0042");
        assert_eq!(format_usd(1.246), "$1.25");
    }

    #[test]
    fn spend_uses_claude_list_prices_and_leaves_other_services_unpriced() {
        let turn = TurnUsage { input_tokens: 1_000_000, output_tokens: 100_000, ..TurnUsage::default() };
        let cost = |service: &Service, model: &str| estimate_cost(service, model, &turn);
        // Sonnet 5.5: $2 per million in, $10 per million out.
        assert!((cost(&Service::Claude, "claude-sonnet-5-5").unwrap() - 3.0).abs() < 1e-9);
        assert!((cost(&Service::Claude, "claude-opus-5-5").unwrap() - 6.0).abs() < 1e-9);
        assert!((cost(&Service::Claude, "claude-haiku-5-5").unwrap() - 0.15).abs() < 1e-9);
        assert!((cost(&Service::Claude, "claude-fable-5-2").unwrap() - 12.0).abs() < 1e-9);
        assert!((cost(&Service::Claude, "").unwrap() - 6.0).abs() < 1e-9, "no pick means Opus 5.5");
        let cached = TurnUsage { cache_read_tokens: 1_000_000, cache_write_tokens: 1_000_000, ..TurnUsage::default() };
        assert!((estimate_cost(&Service::Claude, "claude-opus-5-5", &cached).unwrap() - 5.2).abs() < 1e-9);
        assert_eq!(cost(&Service::Claude, "claude-unknown"), None);
        let openai = Service::Other { provider: "openai", address: "https://api.openai.com/v1".into(), model: "gpt-5".into() };
        assert_eq!(cost(&openai, "gpt-5"), None, "no guessed rates");
        let reported = TurnUsage { reported_usd: Some(0.42), ..turn };
        assert_eq!(estimate_cost(&openai, "gpt-5", &reported), Some(0.42));
    }

    #[test]
    fn claude_requests_ask_for_a_fallback_except_on_haiku() {
        for (model, fallback) in [("claude-opus-5-5", true), ("claude-haiku-5-5", false)] {
            let st = State { claude_model: model.into(), ..State::default() };
            let body = request_body(&st);
            assert_eq!(body["model"], model);
            assert_eq!(body.get("fallbacks").is_some(), fallback, "{model}");
        }
    }
}
