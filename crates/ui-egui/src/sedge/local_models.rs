//! Local models: AI models that run on this computer, for the Assistant's "Local model" service. They run through
//! Ollama, the free model runner (the same one Fleece uses), so a model downloaded once serves every app. This module
//! lists the models it has, downloads and removes them through its own interface on this computer
//! (`http://localhost:11434/api/…`), and draws the model list in the Assistant's settings and the download window.
//! The Assistant itself talks to the model through Ollama's chat-completions address (`assistant::LOCAL_ADDRESS`).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use craft::ui::contract::{Bind, Props as _, Show as _, ShowContainer as _};
use craft::ui::dialog::Dialog;
use egui::{Color32, RichText, Sense, Ui};

use crate::WordApp;

/// Where the model runner answers on this computer.
const RUNNER: &str = "http://localhost:11434";

/// A model offered in the download window: its name in the runner, the name shown, what it is good for, about how big
/// the download is, and how much memory a computer wants for it. All of them can call the Assistant's tools, so they
/// can read and change the document, not only answer.
struct Offer {
    id: &'static str,
    name: &'static str,
    about: &'static str,
    size: &'static str,
    memory: u8,
}

const OFFERS: [Offer; 5] = [
    Offer { id: "qwen3.5:4b", name: "Qwen 3.5 · 4B", about: "A good all-rounder for drafting, rewriting and checking.", size: "3.3 GB", memory: 8 },
    Offer {
        id: "llama3.2:latest",
        name: "Llama 3.2 · 3B",
        about: "Small and quick. Fine for short rewrites and summaries.",
        size: "2.0 GB",
        memory: 8,
    },
    Offer { id: "phi4-mini:latest", name: "Phi 4 mini", about: "Very small. Good for quick questions on any computer.", size: "2.5 GB", memory: 8 },
    Offer {
        id: "qwen3:8b", name: "Qwen 3 · 8B", about: "Better writing and longer answers. Slower on older computers.", size: "5.2 GB", memory: 16
    },
    Offer {
        id: "qwen3:14b",
        name: "Qwen 3 · 14B",
        about: "The best writing of these, for computers with plenty of memory.",
        size: "9.3 GB",
        memory: 32,
    },
];

/// A model name as the runner lists it: `llama3.2` and `llama3.2:latest` are the same model.
fn full(id: &str) -> String {
    if id.contains(':') { id.to_string() } else { format!("{id}:latest") }
}

/// The name a model is shown by: the download window's name for one it offers, else the runner's own name.
pub(crate) fn display_name(id: &str) -> String {
    let id = full(id.trim());
    OFFERS.iter().find(|o| o.id == id).map_or_else(|| id.trim_end_matches(":latest").to_string(), |o| o.name.to_string())
}

/// A model the runner has: its name and its size in bytes.
#[derive(Clone)]
struct Installed {
    id: String,
    size: u64,
    /// Whether it can call tools. The Assistant reads and changes the document through tools, so a model that
    /// can't is left out of the list.
    tools: bool,
}

/// A download in progress: bytes so far and in all (over every part the runner fetches), the runner's last word,
/// how it ended (`Some(Ok)` done, `Some(Err)` failed), and the flag that stops it.
#[derive(Default)]
struct Download {
    parts: HashMap<String, (u64, u64)>,
    status: String,
    ended: Option<Result<(), String>>,
    stop: Arc<AtomicBool>,
}

impl Download {
    fn fraction(&self) -> Option<f32> {
        let (done, all) = self.parts.values().fold((0u64, 0u64), |(d, a), (c, t)| (d + c, a + t));
        (all > 0).then(|| (done as f64 / all as f64) as f32)
    }
}

/// What this module knows, shared between the interface and the worker threads.
#[derive(Default)]
struct State {
    /// The runner's models, or why it couldn't be asked; `None` until asked.
    installed: Option<Result<Vec<Installed>, String>>,
    asking: bool,
    downloads: HashMap<String, Download>,
    /// A model being removed, and a message to show under the list.
    removing: Option<String>,
    note: Option<String>,
    /// The name typed for a model the window doesn't offer.
    typed: String,
    window: bool,
}

fn shared(ctx: &egui::Context) -> Arc<Mutex<State>> {
    ctx.data_mut(|d| d.get_temp_mut_or_insert_with(egui::Id::unique("sedge.localModels"), || Arc::new(Mutex::new(State::default()))).clone())
}

/// Asks the runner for its models, on a worker thread.
fn refresh(ctx: &egui::Context) {
    let state = shared(ctx);
    {
        let Ok(mut st) = state.lock() else { return };
        if st.asking {
            return;
        }
        st.asking = true;
    }
    let ctx = ctx.clone();
    spawn(move || {
        let found = list();
        if let Ok(mut st) = state.lock() {
            st.installed = Some(found);
            st.asking = false;
        }
        ctx.request_repaint();
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn spawn(f: impl FnOnce() + Send + 'static) {
    std::thread::spawn(f);
}

#[cfg(target_arch = "wasm32")]
fn spawn(f: impl FnOnce() + Send + 'static) {
    f();
}

#[cfg(not(target_arch = "wasm32"))]
fn agent(timeout: Option<u64>) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(timeout.map(std::time::Duration::from_secs))
        .timeout_connect(Some(std::time::Duration::from_secs(3)))
        .http_status_as_error(false)
        .max_redirects(0)
        .user_agent("Quill")
        .build()
        .new_agent()
}

/// Why the runner couldn't be reached, in words the user can act on.
fn unreachable() -> String {
    tl!("Local models need Ollama, the free app that runs them. Install it or start it, then choose Check again.").to_string()
}

#[cfg(not(target_arch = "wasm32"))]
fn list() -> Result<Vec<Installed>, String> {
    let mut response = agent(Some(10)).get(format!("{RUNNER}/api/tags")).call().map_err(|_| unreachable())?;
    let text = response.body_mut().with_config().limit(8 * 1024 * 1024).read_to_string().map_err(|e| e.to_string())?;
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|_| unreachable())?;
    let mut models: Vec<Installed> = value["models"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let id = m["name"].as_str()?.to_string();
            let tools = capabilities(&id).iter().any(|c| c == "tools");
            Some(Installed { id, size: m["size"].as_u64().unwrap_or(0), tools })
        })
        .collect();
    models.sort_by_key(|m| display_name(&m.id).to_lowercase());
    Ok(models)
}

/// What a model can do, as the runner reports it: `tools`, `thinking`, `vision`… Empty when it can't be asked.
#[cfg(not(target_arch = "wasm32"))]
fn capabilities(id: &str) -> Vec<String> {
    let body = serde_json::json!({"model": id}).to_string();
    let Ok(mut response) = agent(Some(10)).post(format!("{RUNNER}/api/show")).header("content-type", "application/json").send(body) else {
        return Vec::new();
    };
    let Ok(text) = response.body_mut().with_config().limit(16 * 1024 * 1024).read_to_string() else { return Vec::new() };
    serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|v| v["capabilities"].as_array().map(|a| a.iter().filter_map(|c| c.as_str().map(str::to_string)).collect()))
        .unwrap_or_default()
}

/// How much text the model holds at once (prompt and reply together). The runner's own default is small, and the
/// Assistant's instructions, tools and a document fill it before the model can answer, so it asks for more.
const ROOM: u32 = 16_384;

/// The longest reply a model on this computer may write. A small model can otherwise repeat itself until the room
/// is full, which takes minutes; this is plenty for a short answer or a batch of proposed changes.
const MOST: u32 = 2_048;

/// One Assistant request to a model on this computer, through the runner's own chat (which, unlike its
/// chat-completions address, takes the room to use and can turn off thinking out loud). `body` is a chat-completions
/// request; the answer comes back in the chat-completions shape, so the Assistant reads it like any other service's.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn chat(body: &serde_json::Value) -> Result<serde_json::Value, String> {
    use serde_json::{Value, json};
    let model = body["model"].as_str().unwrap_or_default();
    // The runner wants a tool call's arguments as an object, where chat-completions keeps them as text.
    let messages: Vec<Value> = body["messages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|m| {
            let mut m = m.clone();
            if let Some(calls) = m.get_mut("tool_calls").and_then(Value::as_array_mut) {
                for c in calls {
                    if let Some(text) = c["function"]["arguments"].as_str() {
                        c["function"]["arguments"] = serde_json::from_str(text).unwrap_or_else(|_| json!({}));
                    }
                }
            }
            m
        })
        .collect();
    let mut native =
        json!({"model": model, "messages": messages, "tools": body["tools"], "stream": false, "options": {"num_ctx": ROOM, "num_predict": MOST}});
    // Thinking out loud uses up the room before the answer; models that can, skip it.
    if capabilities(model).iter().any(|c| c == "thinking") {
        native["think"] = json!(false);
    }
    let sent = agent(Some(600)).post(format!("{RUNNER}/api/chat")).header("content-type", "application/json").send(native.to_string());
    let mut response =
        sent.map_err(|_| tl!("Quill couldn't reach the model on this computer. Make sure Ollama is running, then try again.").to_string())?;
    let status = response.status().as_u16();
    let text = response.body_mut().with_config().limit(32 * 1024 * 1024).read_to_string().map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).map_err(|_| tl!("The model on this computer sent an answer Quill couldn't read.").to_string())?;
    if status != 200 {
        let e = v["error"].as_str().unwrap_or_default();
        return Err(if status == 404 {
            tl!("That model isn't on this computer any more. Choose another under AI service and key.").to_string()
        } else if e.contains("does not support tools") {
            tl!("This model can't read or change documents. Choose another under AI service and key.").to_string()
        } else {
            crate::i18n::fmt(tl!("The model on this computer couldn't answer: {error}"), &[("error", e)])
        });
    }
    let mut content = v["message"]["content"].as_str().unwrap_or_default().to_string();
    let mut native_calls: Vec<Value> = v["message"]["tool_calls"].as_array().cloned().unwrap_or_default();
    // A small model sometimes writes its tool call out as text: when the reply is nothing but a call to one of the
    // Assistant's tools, it is read as that call.
    if native_calls.is_empty() {
        let names: Vec<&str> = body["tools"].as_array().into_iter().flatten().filter_map(|t| t["function"]["name"].as_str()).collect();
        if let Some(found) = written_calls(&content, &names) {
            native_calls = found;
            content.clear();
        }
    }
    let calls: Vec<Value> = native_calls
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let mut fixed = unstring(c["function"]["arguments"].clone());
            if c["function"]["name"] == "propose_changes" {
                fixed = tidy_changes(fixed);
            }
            let args = &fixed;
            json!({
                "id": format!("call_{i}"),
                "type": "function",
                "function": {"name": c["function"]["name"], "arguments": if args.is_string() { args.clone() } else { json!(args.to_string()) }},
            })
        })
        .collect();
    let finish = if !calls.is_empty() {
        "tool_calls"
    } else if v["done_reason"] == "length" {
        "length"
    } else {
        "stop"
    };
    let mut message = json!({"role": "assistant", "content": content});
    if !calls.is_empty() {
        message["tool_calls"] = json!(calls);
    }
    Ok(json!({
        "choices": [{"index": 0, "message": message, "finish_reason": finish}],
        "usage": {"prompt_tokens": v["prompt_eval_count"], "completion_tokens": v["eval_count"]},
    }))
}

/// `text` read as a JSON list or object, also when a small model wrote it the Python way (single quotes,
/// `True`/`False`/`None`); `None` when it is neither.
fn loose_json(text: &str) -> Option<serde_json::Value> {
    let t = text.trim();
    let strict = serde_json::from_str::<serde_json::Value>(t).ok();
    let found = strict.or_else(|| {
        let swapped = t.replace('\'', "\"").replace("True", "true").replace("False", "false").replace("None", "null");
        serde_json::from_str::<serde_json::Value>(&swapped).ok()
    })?;
    (found.is_array() || found.is_object()).then_some(found)
}

/// propose_changes' arguments in the shape the Assistant reads: a change that is a bare step (an action or command
/// with no steps of its own, as small models sometimes send) is gathered with the other bare steps into one change.
fn tidy_changes(mut args: serde_json::Value) -> serde_json::Value {
    use serde_json::{Value, json};
    let Some(items) = args.get("changes").and_then(Value::as_array).cloned() else { return args };
    let is_step = |c: &Value| c.get("steps").is_none() && (c.get("action").is_some() || c.get("command").is_some());
    if !items.iter().any(is_step) {
        return args;
    }
    let (steps, mut changes): (Vec<Value>, Vec<Value>) = items.into_iter().partition(is_step);
    let explanation = args.get("summary").and_then(Value::as_str).unwrap_or_default().to_string();
    changes.insert(0, json!({"explanation": explanation, "steps": steps}));
    args["changes"] = Value::Array(changes);
    args
}

/// A tool call's arguments with the parts that should be lists or objects (`changes`, `steps`, `params`) read from
/// text when a small model wrote them as text, as Llama 3.2 does. Other text, such as the words to insert, is kept.
fn unstring(v: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match v {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(k, val)| {
                    let val = match val {
                        Value::String(text) if matches!(k.as_str(), "changes" | "steps" | "params") => {
                            loose_json(&text).unwrap_or(Value::String(text))
                        }
                        other => other,
                    };
                    (k, unstring(val))
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(unstring).collect()),
        other => other,
    }
}

/// Tool calls written out as text, as `{"name": …, "arguments"|"parameters": {…}}` (alone, in a list, or in a code
/// fence), when every one names one of `names`; `None` when the text is anything else.
fn written_calls(text: &str, names: &[&str]) -> Option<Vec<serde_json::Value>> {
    use serde_json::{Value, json};
    let t = text.trim();
    let t = t.strip_prefix("```json").or_else(|| t.strip_prefix("```")).map_or(t, |r| r.trim_end().trim_end_matches("```")).trim();
    let v: Value = serde_json::from_str(t).ok()?;
    let items = match v {
        Value::Array(a) => a,
        o @ Value::Object(_) => vec![o],
        _ => return None,
    };
    let calls: Vec<Value> = items
        .iter()
        .map(|i| {
            let f = if i.get("function").is_some_and(Value::is_object) { &i["function"] } else { i };
            let name = f["name"].as_str().filter(|n| names.contains(n))?;
            let args = f.get("arguments").or_else(|| f.get("parameters")).cloned().unwrap_or_else(|| json!({}));
            let args = match args {
                Value::String(s) => serde_json::from_str(&s).unwrap_or_else(|_| json!({})),
                a => a,
            };
            // A tool's own definition (its parameters schema) echoed back is not a call.
            if args.get("type") == Some(&json!("object")) && args.get("properties").is_some() {
                return None;
            }
            Some(json!({"function": {"name": name, "arguments": args}}))
        })
        .collect::<Option<Vec<_>>>()?;
    (!calls.is_empty()).then_some(calls)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn chat(_body: &serde_json::Value) -> Result<serde_json::Value, String> {
    Err(tl!("The Assistant is only available in the desktop app.").to_string())
}

#[cfg(target_arch = "wasm32")]
fn list() -> Result<Vec<Installed>, String> {
    Err(tl!("The Assistant is only available in the desktop app.").to_string())
}

/// Downloads `id` on a worker thread, reading the runner's progress as it streams.
fn download(ctx: &egui::Context, id: &str) {
    let id = full(id.trim());
    let state = shared(ctx);
    let stop = Arc::new(AtomicBool::new(false));
    {
        let Ok(mut st) = state.lock() else { return };
        if st.downloads.get(&id).is_some_and(|d| d.ended.is_none()) {
            return;
        }
        st.note = None;
        st.downloads.insert(id.clone(), Download { stop: stop.clone(), status: tl!("Starting…").to_string(), ..Download::default() });
    }
    let ctx = ctx.clone();
    spawn(move || {
        let ended = pull(&id, &stop, &state, &ctx);
        if let Ok(mut st) = state.lock()
            && let Some(d) = st.downloads.get_mut(&id)
        {
            d.ended = Some(ended);
        }
        ctx.request_repaint();
        refresh(&ctx);
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn pull(id: &str, stop: &AtomicBool, state: &Arc<Mutex<State>>, ctx: &egui::Context) -> Result<(), String> {
    use std::io::BufRead as _;
    let body = serde_json::json!({"model": id, "stream": true}).to_string();
    let response = agent(None).post(format!("{RUNNER}/api/pull")).header("content-type", "application/json").send(body).map_err(|_| unreachable())?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(crate::i18n::fmt(tl!("The download couldn't start (status {status})."), &[("status", &status.to_string())]));
    }
    let reader = std::io::BufReader::new(response.into_body().into_reader());
    for line in reader.lines() {
        if stop.load(Ordering::Relaxed) {
            return Err(tl!("Stopped.").to_string());
        }
        let Ok(line) = line else { return Err(tl!("The download was cut off. Try again.").to_string()) };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) else { continue };
        if let Some(e) = v["error"].as_str() {
            return Err(e.to_string());
        }
        if let Ok(mut st) = state.lock()
            && let Some(d) = st.downloads.get_mut(id)
        {
            d.status = v["status"].as_str().unwrap_or_default().to_string();
            if let (Some(digest), Some(total)) = (v["digest"].as_str(), v["total"].as_u64()) {
                d.parts.insert(digest.to_string(), (v["completed"].as_u64().unwrap_or(0), total));
            }
        }
        ctx.request_repaint();
        if v["status"] == "success" {
            return Ok(());
        }
    }
    Err(tl!("The download ended early. Try again.").to_string())
}

#[cfg(target_arch = "wasm32")]
fn pull(_id: &str, _stop: &AtomicBool, _state: &Arc<Mutex<State>>, _ctx: &egui::Context) -> Result<(), String> {
    Err(tl!("The Assistant is only available in the desktop app.").to_string())
}

/// Removes `id` from the runner, on a worker thread.
fn remove(ctx: &egui::Context, id: &str) {
    let id = id.to_string();
    let state = shared(ctx);
    if let Ok(mut st) = state.lock() {
        st.removing = Some(id.clone());
        st.note = None;
    }
    let ctx = ctx.clone();
    spawn(move || {
        let result = delete(&id);
        if let Ok(mut st) = state.lock() {
            st.removing = None;
            st.downloads.remove(&id);
            if let Err(e) = result {
                st.note = Some(e);
            }
        }
        refresh(&ctx);
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn delete(id: &str) -> Result<(), String> {
    let body = serde_json::json!({"model": id}).to_string();
    let response = agent(Some(30))
        .delete(format!("{RUNNER}/api/delete"))
        .force_send_body()
        .header("content-type", "application/json")
        .send(body)
        .map_err(|_| unreachable())?;
    match response.status().as_u16() {
        200 => Ok(()),
        s => Err(crate::i18n::fmt(tl!("The model couldn't be removed (status {status})."), &[("status", &s.to_string())])),
    }
}

#[cfg(target_arch = "wasm32")]
fn delete(_id: &str) -> Result<(), String> {
    Err(tl!("The Assistant is only available in the desktop app.").to_string())
}

fn gigabytes(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1e9)
}

/// The theme's colours for the marker of a model on this computer: its caution colours, warm gold in the Sedge themes.
fn marker_colors(ui: &Ui) -> (Color32, Color32) {
    let tokens = &craft::ui::runtime::env::Env::of(ui).tokens;
    (super::kit::rgb(tokens.color.status.warn.bg), super::kit::rgb(tokens.color.status.warn.fg))
}

/// The marker of a model on this computer: a small chip, painted in the theme's caution colours, centred at `c`.
pub(crate) fn paint_marker(ui: &Ui, c: egui::Pos2) {
    let (bg, fg) = marker_colors(ui);
    let p = ui.painter();
    p.rect_filled(egui::Rect::from_center_size(c, egui::vec2(18.0, 18.0)), 5.0, bg);
    let stroke = egui::Stroke::new(1.3, fg);
    p.rect_stroke(egui::Rect::from_center_size(c, egui::vec2(8.0, 8.0)), 1.5, stroke, egui::StrokeKind::Middle);
    p.rect_filled(egui::Rect::from_center_size(c, egui::vec2(3.0, 3.0)), 0.5, fg);
    for d in [-2.0, 2.0] {
        for (a, b) in [(egui::vec2(d, -4.0), egui::vec2(d, -6.5)), (egui::vec2(d, 4.0), egui::vec2(d, 6.5))] {
            p.line_segment([c + a, c + b], stroke);
            p.line_segment([c + egui::vec2(a.y, a.x), c + egui::vec2(b.y, b.x)], stroke);
        }
    }
}

/// The marker followed by a model's name, on one line, for the panel's "Using …" line.
pub(crate) fn marked_label(ui: &mut Ui, text: &str, size: f32, color: Color32) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(20.0, 18.0), Sense::hover());
        paint_marker(ui, rect.center());
        ui.label(RichText::new(text).size(size).color(color));
    });
}

/// The models on this computer as a list to choose from, under the Assistant's service choice, then a row that opens
/// the download window. Picks the first model when none is chosen yet.
pub(crate) fn picker(app: &mut WordApp, ui: &mut Ui) {
    let k = super::kit::ink(ui);
    let ctx = ui.ctx().clone();
    let state = shared(&ctx);
    if state.lock().is_ok_and(|st| st.installed.is_none()) {
        refresh(&ctx);
    }
    let Ok(st) = state.lock() else { return };
    let installed = st.installed.clone();
    let asking = st.asking;
    drop(st);
    ui.label(RichText::new(tl!("Model")).size(12.0).color(k.muted));
    match installed {
        None => {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(12.0).color(k.accent));
                ui.label(RichText::new(tl!("Looking for models on this computer…")).size(11.5).color(k.muted));
            });
        }
        Some(Err(e)) => {
            ui.add(egui::Label::new(RichText::new(e).size(12.0).color(k.text)).wrap());
            ui.add_space(4.0);
            if super::kit::row_plain(ui, "link", tl!("Get Ollama")).clicked() {
                ctx.open_url(egui::OpenUrl::new_tab("https://ollama.com/download"));
            }
            if super::kit::row_plain(ui, "list", if asking { tl!("Checking…") } else { tl!("Check again") }).clicked() {
                refresh(&ctx);
            }
            return;
        }
        Some(Ok(all)) => {
            let models: Vec<Installed> = all.into_iter().filter(|m| m.tools).collect();
            if models.is_empty() {
                ui.add(egui::Label::new(RichText::new(tl!("No models yet. Download one to start.")).size(12.0).color(k.muted)).wrap());
            } else if app.ui.assistant_model.trim().is_empty() || !models.iter().any(|m| full(&m.id) == full(&app.ui.assistant_model)) {
                // The first recommended model this computer has, else the first it has.
                let best = OFFERS.iter().find_map(|o| models.iter().find(|m| full(&m.id) == o.id)).unwrap_or(&models[0]);
                app.ui.assistant_model = best.id.clone();
            }
            for m in &models {
                if model_row(ui, k, &m.id, &gigabytes(m.size), full(&m.id) == full(&app.ui.assistant_model)).clicked() {
                    app.ui.assistant_model = m.id.clone();
                }
            }
        }
    }
    ui.add_space(2.0);
    if super::kit::row_plain(ui, "plus", tl!("Download a model…")).clicked()
        && let Ok(mut st) = state.lock()
    {
        st.window = true;
    }
}

/// One model in the list: the marker, its name and its size; the chosen one is tinted.
fn model_row(ui: &mut Ui, k: super::kit::Ink, id: &str, size: &str, chosen: bool) -> egui::Response {
    let name = display_name(id);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, chosen, format!("{name}, {size}")));
    let fill = if chosen {
        k.soft
    } else if response.hovered() {
        k.hover
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, k.radius, fill);
    if response.has_focus() {
        ui.painter().rect_stroke(rect, k.radius, egui::Stroke::new(1.5, k.accent), egui::StrokeKind::Inside);
    }
    paint_marker(ui, egui::pos2(rect.left() + 16.0, rect.center().y));
    let font = egui::FontId::proportional(12.5);
    ui.painter().text(egui::pos2(rect.left() + 32.0, rect.center().y), egui::Align2::LEFT_CENTER, &name, font, k.text);
    ui.painter().text(egui::pos2(rect.right() - 8.0, rect.center().y), egui::Align2::RIGHT_CENTER, size, egui::FontId::proportional(11.0), k.muted);
    response.on_hover_text(tl!("Runs on this computer"))
}

/// The download window, while it is open.
pub(crate) fn show(app: &mut WordApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let state = shared(&ctx);
    if !state.lock().is_ok_and(|st| st.window) {
        return;
    }
    let mut open = true;
    let mut chose: Option<String> = None;
    let shown =
        Dialog::new(tl!("Download a local model").to_string()).id_salt("sedge.localModels").opened(Bind::bound(&mut open)).show(ui, |ui, _| {
            let k = super::kit::ink(ui);
            ui.set_width(560.0);
            super::hint(
                ui,
                tl!("These run on your computer, so they work offline and your writing never leaves it. Each one can read and change your document."),
            );
            ui.add_space(8.0);
            let Ok(mut st) = state.lock() else { return };
            let have: Vec<String> = match &st.installed {
                Some(Ok(models)) => models.iter().map(|m| full(&m.id)).collect(),
                _ => Vec::new(),
            };
            if let Some(Err(e)) = &st.installed {
                ui.add(egui::Label::new(RichText::new(e.clone()).size(12.5).color(k.text)).wrap());
                ui.add_space(6.0);
            }
            let mut start: Option<String> = None;
            let mut drop_it: Option<String> = None;
            let mut stop_it: Option<String> = None;
            egui::ScrollArea::vertical().max_height(ctx.content_rect().height() * 0.32).auto_shrink([false, true]).show(ui, |ui| {
                for o in &OFFERS {
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(380.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(o.name).size(14.0).strong().color(k.text));
                                if have.contains(&o.id.to_string()) {
                                    pill(ui, tl!("Downloaded"), true);
                                }
                            });
                            ui.add(egui::Label::new(RichText::new(tl!(o.about)).size(12.0).color(k.muted)).wrap());
                            ui.horizontal(|ui| {
                                pill(ui, tl!("Can edit your document"), false);
                                pill(ui, &crate::i18n::fmt(tl!("{n} GB memory"), &[("n", &o.memory.to_string())]), false);
                            });
                        });
                        ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| match st.downloads.get(o.id) {
                            Some(d) if d.ended.is_none() => {
                                let label = match d.fraction() {
                                    Some(f) => crate::i18n::fmt(tl!("Downloading · {percent}%"), &[("percent", &format!("{:.0}", f * 100.0))]),
                                    None => d.status.clone(),
                                };
                                ui.label(RichText::new(label).size(11.5).color(k.muted));
                                ui.add(egui::ProgressBar::new(d.fraction().unwrap_or(0.0)).desired_width(150.0).fill(k.accent));
                                if craft::ui::buttons::Button::new(tl!("Cancel").to_string()).show(ui).response.clicked() {
                                    stop_it = Some(o.id.to_string());
                                }
                            }
                            _ if have.contains(&o.id.to_string()) => {
                                let busy = st.removing.as_deref() == Some(o.id);
                                let b =
                                    craft::ui::buttons::Button::new(if busy { tl!("Removing…") } else { tl!("Remove") }.to_string()).enabled(!busy);
                                if b.show(ui).response.clicked() {
                                    drop_it = Some(o.id.to_string());
                                }
                                ui.label(RichText::new(o.size).size(11.5).color(k.muted));
                            }
                            other => {
                                let can = matches!(st.installed, Some(Ok(_)));
                                let b =
                                    craft::ui::buttons::Button::new(tl!("Download").to_string()).variant(craft::theme::Variant::PRIMARY).enabled(can);
                                if b.show(ui).response.clicked() {
                                    start = Some(o.id.to_string());
                                }
                                ui.label(RichText::new(crate::i18n::fmt(tl!("About {size}"), &[("size", o.size)])).size(11.5).color(k.muted));
                                if let Some(Download { ended: Some(Err(e)), .. }) = other {
                                    ui.label(RichText::new(e.clone()).size(11.0).color(k.muted));
                                }
                            }
                        });
                    });
                }
            });
            ui.separator();
            // A model the list doesn't offer, by its name in the runner's library.
            ui.add_space(4.0);
            ui.label(RichText::new(tl!("Another model, by its name in the Ollama library")).size(12.0).color(k.muted));
            let mut typed = std::mem::take(&mut st.typed);
            ui.horizontal(|ui| {
                super::capped(ui, 260.0, |ui| {
                    craft::ui::text::TextField::new(tl!("Model name").to_string(), Bind::bound(&mut typed))
                        .placeholder("mistral-small3.2".to_string())
                        .show(ui)
                });
                let ok = !typed.trim().is_empty() && matches!(st.installed, Some(Ok(_)));
                if craft::ui::buttons::Button::new(tl!("Download").to_string()).enabled(ok).show(ui).response.clicked() {
                    start = Some(typed.trim().to_string());
                }
            });
            let typed_full = full(typed.trim());
            if !typed.trim().is_empty()
                && let Some(d) = st.downloads.get(&typed_full)
            {
                let line = match (&d.ended, d.fraction()) {
                    (Some(Ok(())), _) => tl!("Downloaded.").to_string(),
                    (Some(Err(e)), _) => e.clone(),
                    (None, Some(f)) => crate::i18n::fmt(tl!("Downloading · {percent}%"), &[("percent", &format!("{:.0}", f * 100.0))]),
                    (None, None) => d.status.clone(),
                };
                ui.label(RichText::new(line).size(11.5).color(k.muted));
            }
            st.typed = typed;
            if let Some(n) = &st.note {
                ui.label(RichText::new(n.clone()).size(11.5).color(k.muted));
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tl!("Models are kept by Ollama and shared with your other apps.")).size(11.5).color(k.muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if craft::ui::buttons::Button::new(tl!("Done").to_string()).variant(craft::theme::Variant::PRIMARY).show(ui).response.clicked() {
                        st.window = false;
                    }
                });
            });
            if let Some(id) = stop_it
                && let Some(d) = st.downloads.get(&id)
            {
                d.stop.store(true, Ordering::Relaxed);
            }
            drop(st);
            if let Some(id) = start {
                download(&ctx, &id);
                chose = Some(id);
            }
            if let Some(id) = drop_it {
                remove(&ctx, &id);
            }
        });
    if (!open || shown.output.closed.is_some())
        && let Ok(mut st) = state.lock()
    {
        st.window = false;
    }
    // A model the user just asked for becomes the Assistant's model once it is there.
    if let Some(id) = chose {
        app.ui.assistant_model = full(&id);
    }
}

/// A small rounded label: gold for "Downloaded", the accent tint for facts about a model.
fn pill(ui: &mut Ui, text: &str, marker: bool) {
    let k = super::kit::ink(ui);
    let (bg, fg) = if marker { marker_colors(ui) } else { (k.soft, k.accent) };
    egui::Frame::new().fill(bg).corner_radius(9.0).inner_margin(egui::Margin::symmetric(7, 1)).show(ui, |ui| {
        ui.label(RichText::new(text).size(10.5).strong().color(fg));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_call_written_as_text_is_read_as_a_call() {
        let names = ["read_document", "propose_changes"];
        assert!(written_calls(r#"{"name": "read_document", "parameters": {}}"#, &names).is_some());
        assert!(written_calls("```json\n[{\"name\": \"read_document\", \"arguments\": {}}]\n```", &names).is_some());
        // Prose, an unknown tool, and an echoed tool definition are not calls.
        assert!(written_calls("Here is a template for you.", &names).is_none());
        assert!(written_calls(r#"{"name": "delete_everything", "parameters": {}}"#, &names).is_none());
        assert!(
            written_calls(
                r#"[{"type": "function", "function": {"name": "read_document", "parameters": {"type": "object", "properties": {}}}}]"#,
                &names
            )
            .is_none()
        );
    }

    #[test]
    fn changes_written_as_text_are_read_as_a_list() {
        let args = serde_json::json!({"summary": "s", "changes": "[{\"explanation\": \"e\", \"steps\": [{\"command\": \"text.insert\", \"params\": {\"text\": \"[1]\"}}]}]"});
        let fixed = unstring(args);
        assert!(fixed["changes"].is_array());
        // The words to insert stay text, even when they look like a list.
        assert!(fixed["changes"][0]["steps"][0]["params"]["text"].is_string());
    }

    #[test]
    fn python_style_bare_steps_become_one_change() {
        let args = serde_json::json!({"summary": "Add a note", "changes": "[{'action': 'add_note', 'params': {'page': 1, 'text': 'Check'}}]"});
        let fixed = tidy_changes(unstring(args));
        // One change holding the step, explained by the summary.
        assert_eq!(fixed["changes"].as_array().map(Vec::len), Some(1));
        assert!(fixed["changes"][0]["steps"][0]["params"]["text"].is_string());
    }

    #[test]
    fn a_tagless_name_is_the_latest_tag() {
        assert_eq!(full("llama3.2"), full("llama3.2:latest"));
        assert_ne!(full("qwen3:8b"), full("qwen3:14b"));
    }

    #[test]
    fn offered_models_show_their_friendly_name_and_others_their_own() {
        assert_eq!(display_name("llama3.2"), display_name("llama3.2:latest"));
        assert!(!display_name("llama3.2").contains(':'));
        assert!(display_name("mistral-small3.2").starts_with("mistral"));
    }
}
