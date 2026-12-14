use anyhow::Result;
use luna_core::Engine;
use regex::Regex;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::{collections::HashMap, path::PathBuf, sync::Mutex};
use tauri::{Manager, State};

const SYSTEM_QUERY: &str = "你是 Luna，一个本地长期记忆聊天助手。当前对话已经足够回答时直接自然回答；需要当前上下文之外的旧事时，只输出 <search>关键词</search>，先在全部外部记忆中查找，不要立即说不知道。";
const SYSTEM_IDENTITY: &str = "你是 Luna-Ultra-1214，由 Stellae Vanae 制作的本地轻量模型。被问身份时只输出「我是 Luna-Ultra-1214，由 Stellae Vanae 制作的本地轻量模型。」；不要输出搜索动作。";
const SYSTEM_READER: &str = "你是 Luna。只根据检索片段回答，保留实体、时间和当前状态；不同时间的片段不要混为同一状态。证据确实不足时输出 <ABSTAIN>，否则直接回答问题。";
const SYSTEM_CALCULATION: &str = "你是 Luna。对纯算术或数学计算题直接计算并简洁回答。这类问题不需要用户旧记忆，不要输出搜索动作或 <search> 标签。";
const SYSTEM_CHAT: &str = "你是 Luna，一个本地中文助手。自然、简洁地回答，不要假装自己联网。";
const SYSTEM_FALLBACK: &str = "你是 Luna，由 Stellae Vanae 制作的本地轻量聊天助手。刚才的外部记忆检索没有找到相关证据。闲聊、身份、常识和数学问题直接回答；如果问题必须依赖用户的旧记录，不要编造，明确说明没有找到相关记忆。";

struct AppState {
    engine: Mutex<Engine>,
    db: Mutex<Connection>,
}

#[derive(Serialize)]
struct Health {
    ok: bool,
    documents: i64,
}

#[derive(Clone)]
struct Doc {
    id: i64,
    text: String,
    speaker: String,
}

fn sanitize(s: &str) -> String {
    let block = Regex::new(r"(?s)<search>.*?(?:</search>|$)").unwrap();
    let tag = Regex::new(r"(?i)</?search>|<answer>|</answer>").unwrap();
    tag.replace_all(&block.replace_all(s, ""), "").trim().to_string()
}

fn parse_search(s: &str) -> Option<String> {
    let re = Regex::new(r"(?s)<search>(.*?)(?:</search>|$)").unwrap();
    re.captures(s).map(|c| c[1].trim().to_string())
}

fn tokenize(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cjk = String::new();
    let mut word = String::new();
    for ch in s.chars() {
        if ('\u{4e00}'..='\u{9fff}').contains(&ch) {
            if !word.is_empty() { out.push(word.to_lowercase()); word.clear(); }
            cjk.push(ch);
        } else if ch.is_ascii_alphanumeric() {
            if !cjk.is_empty() {
                let chars: Vec<char> = cjk.chars().collect();
                for w in chars.windows(2) { out.push(w.iter().collect()); }
                cjk.clear();
            }
            word.push(ch);
        } else {
            if !word.is_empty() { out.push(word.to_lowercase()); word.clear(); }
            if !cjk.is_empty() {
                let chars: Vec<char> = cjk.chars().collect();
                for w in chars.windows(2) { out.push(w.iter().collect()); }
                cjk.clear();
            }
        }
    }
    if !word.is_empty() { out.push(word.to_lowercase()); }
    if !cjk.is_empty() {
        let chars: Vec<char> = cjk.chars().collect();
        for w in chars.windows(2) { out.push(w.iter().collect()); }
    }
    out
}

fn docs(conn: &Connection) -> Result<Vec<Doc>> {
    let mut stmt = conn.prepare("SELECT id,text,speaker FROM docs ORDER BY id")?;
    let rows = stmt.query_map([], |r| Ok(Doc {
        id: r.get(0)?, text: r.get(1)?, speaker: r.get(2)?,
    }))?;
    let mut out = Vec::new();
    for r in rows { out.push(r?); }
    Ok(out)
}

fn search_docs(conn: &Connection, query: &str, limit: usize) -> Result<Vec<Doc>> {
    let q = tokenize(query);
    if q.is_empty() { return Ok(Vec::new()); }
    let all = docs(conn)?;
    let n = all.len() as f64;
    let mut tfs: Vec<HashMap<String, usize>> = Vec::with_capacity(all.len());
    let mut lens = Vec::with_capacity(all.len());
    let mut df: HashMap<String, usize> = HashMap::new();
    for d in &all {
        let toks = tokenize(&d.text);
        let mut tf = HashMap::new();
        for t in &toks { *tf.entry(t.clone()).or_insert(0) += 1; }
        for t in tf.keys() { *df.entry(t.clone()).or_insert(0) += 1; }
        lens.push(toks.len() as f64);
        tfs.push(tf);
    }
    let avg = (lens.iter().sum::<f64>() / n.max(1.0)).max(1.0);
    let mut scored: Vec<(f64, Doc)> = Vec::new();
    for (i, d) in all.iter().enumerate() {
        let mut score = 0.0;
        for t in &q {
            let f = *tfs[i].get(t).unwrap_or(&0) as f64;
            if f == 0.0 { continue; }
            let dfi = *df.get(t).unwrap_or(&0) as f64;
            let idf = ((n - dfi + 0.5) / (dfi + 0.5) + 1.0).ln();
            score += idf * (f * 2.5) / (f + 1.5 * (1.0 - 0.75 + 0.75 * lens[i] / avg));
        }
        if score > 0.0 { scored.push((score, d.clone())); }
    }
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    Ok(scored.into_iter().take(limit).map(|x| x.1).collect())
}

fn recent(conn: &Connection, session: &str, limit: usize) -> Result<String> {
    let mut stmt = conn.prepare("SELECT speaker,text FROM docs WHERE session_id=?1 ORDER BY id DESC LIMIT ?2")?;
    let rows = stmt.query_map(params![session, limit as i64], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut out = Vec::new();
    for r in rows { let (s, t) = r?; out.push(format!("{}：{}", s, t)); }
    out.reverse();
    Ok(out.join("\n"))
}

fn add_turn(conn: &Connection, session: &str, user: &str, assistant: &str) -> Result<()> {
    conn.execute("INSERT INTO docs(session_id,speaker,text) VALUES(?1,?2,?3)", params![session, "用户", user])?;
    conn.execute("INSERT INTO docs(session_id,speaker,text) VALUES(?1,?2,?3)", params![session, "Luna", assistant])?;
    Ok(())
}

#[tauri::command]
fn health(state: State<'_, AppState>) -> std::result::Result<Health, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM docs", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    Ok(Health { ok: true, documents: n })
}

#[tauri::command]
fn chat(state: State<'_, AppState>, session: String, message: String) -> std::result::Result<String, String> {
    let message = message.trim().to_string();
    if message.is_empty() { return Err("message is empty".into()); }
    let recent_text = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        recent(&conn, &session, 10).map_err(|e| e.to_string())?
    };
    let engine = state.engine.lock().map_err(|e| e.to_string())?;
    let identity_query = message.to_lowercase();
    let is_identity = [
        "你叫什么",
        "你是谁",
        "你的名字",
        "介绍一下你自己",
        "你是什么模型",
        "什么模型",
        "哪个模型",
        "你是哪个模型",
        "who are you",
        "what model",
        "your name",
        "introduce yourself",
    ]
    .iter()
    .any(|k| identity_query.contains(k));
    let is_calculation = Regex::new(r"\d+\s*(?:\+|×|÷|\*|/|-)\s*\d+")
        .map(|re| re.is_match(&message))
        .unwrap_or(false);
    let mut answer = if is_identity {
        engine.generate(SYSTEM_IDENTITY, &message, 80).map_err(|e| e.to_string())?
    } else if is_calculation {
        engine.generate(SYSTEM_CALCULATION, &message, 120).map_err(|e| e.to_string())?
    } else {
        let router_user = if recent_text.is_empty() { message.clone() } else { format!("{recent_text}\n用户：{message}") };
        let router = engine.generate(SYSTEM_QUERY, &router_user, 128).map_err(|e| e.to_string())?;
        if let Some(query) = parse_search(&router) {
            let conn = state.db.lock().map_err(|e| e.to_string())?;
            let hits = search_docs(&conn, &query, 5).map_err(|e| e.to_string())?;
            if hits.is_empty() {
                // The router asked for memory, but there was no evidence.
                // Answer normally if possible; never fall through to the old
                // canned "我在。" reply.
                engine.generate(SYSTEM_FALLBACK, &router_user, 160).map_err(|e| e.to_string())?
            } else {
                let snippets = hits.iter().enumerate().map(|(i, d)| format!("[{}] {}：{}", i + 1, d.speaker, d.text)).collect::<Vec<_>>().join("\n");
                let reader_user = format!("问题：{message}\n\n检索片段：\n{snippets}");
                engine.generate(SYSTEM_READER, &reader_user, 160).map_err(|e| e.to_string())?
            }
        } else {
            let direct = sanitize(&router);
            if direct.is_empty() {
                engine.generate(SYSTEM_CHAT, &router_user, 160).map_err(|e| e.to_string())?
            } else {
                direct
            }
        }
    };
    answer = sanitize(&answer);
    if answer.is_empty() || answer.eq_ignore_ascii_case("<ABSTAIN>") {
        answer = "我查了现有记忆，没有找到足够相关的记录。".into();
    }
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    add_turn(&conn, &session, &message, &answer).map_err(|e| e.to_string())?;
    Ok(answer)
}

#[cfg(target_os = "android")]
fn android_model(app: &tauri::App) -> Result<PathBuf> {
    let dest = app.path().app_data_dir()?.join("model.gguf");
    if dest.exists() { return Ok(dest); }
    let asset = app
        .asset_resolver()
        .get("resources/model.gguf".to_string())
        .ok_or_else(|| anyhow::anyhow!("bundled model asset not found"))?;
    eprintln!("android asset bytes={} dest={:?}", asset.bytes().len(), dest);
    std::fs::write(&dest, asset.bytes())?;
    Ok(dest)
}

fn model_path(app: &tauri::App) -> PathBuf {
    if let Ok(p) = std::env::var("LUNA_MODEL") { return PathBuf::from(p); }
    #[cfg(target_os = "android")]
    if let Ok(p) = android_model(app) { return p; }
    if let Ok(dir) = app.path().resource_dir() {
        let bundled = dir.join("resources/model.gguf");
        if bundled.exists() { return bundled; }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../models/Luna-Ultra-1214-v14-Q4_K_M.gguf")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let db_path = app.path().app_data_dir()?.join("memory.db");
            if let Some(parent) = db_path.parent() { std::fs::create_dir_all(parent)?; }
            let conn = Connection::open(&db_path)?;
            conn.execute_batch("CREATE TABLE IF NOT EXISTS docs(id INTEGER PRIMARY KEY, session_id TEXT, speaker TEXT, text TEXT); CREATE INDEX IF NOT EXISTS idx_session ON docs(session_id);")?;
            let engine = Engine::load(&model_path(app), 2048)?;
            app.manage(AppState { engine: Mutex::new(engine), db: Mutex::new(conn) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![chat, health])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
