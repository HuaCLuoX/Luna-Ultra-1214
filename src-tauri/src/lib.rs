use anyhow::Result;
use luna_core::Engine;
use regex::Regex;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State};

const SYSTEM_QUERY: &str = "你是 Luna，一个本地长期记忆聊天助手。当前对话已经足够回答时直接自然回答；需要当前上下文之外的旧事时，只输出 <search>关键词</search>，先在全部外部记忆中查找，不要立即说不知道。";
const SYSTEM_IDENTITY: &str = "你是 Luna-1215，由 Stellae Vanae 制作的本地轻量模型。被问身份时只输出「我是 Luna-1215，由 Stellae Vanae 制作的本地轻量模型。」；不要输出搜索动作。";
const SYSTEM_READER: &str = "你是 Luna。只根据检索片段回答，保留实体、时间和当前状态；不同时间的片段不要混为同一状态。证据确实不足时输出 <ABSTAIN>，否则直接回答问题。";
const SYSTEM_CALCULATION: &str = "你是 Luna。对纯算术或数学计算题直接计算并简洁回答。这类问题不需要用户旧记忆，不要输出搜索动作或 <search> 标签。";
const SYSTEM_CHAT: &str = "你是 Luna，一个本地中文聊天助手。自然、友好、简洁地回答用户；可以适当关心，但不要固定人设，不要使用特定昵称或角色称呼，不要假装联网。不要输出 <search>、<code> 或其他内部标签。回答通常一到三小段。";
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
                for c in chars { out.push(c.to_string()); }
                cjk.clear();
            }
            word.push(ch);
        } else {
            if !word.is_empty() { out.push(word.to_lowercase()); word.clear(); }
            if !cjk.is_empty() {
                let chars: Vec<char> = cjk.chars().collect();
                for w in chars.windows(2) { out.push(w.iter().collect()); }
                for c in chars { out.push(c.to_string()); }
                cjk.clear();
            }
        }
    }
    if !word.is_empty() { out.push(word.to_lowercase()); }
    if !cjk.is_empty() {
        let chars: Vec<char> = cjk.chars().collect();
        for w in chars.windows(2) { out.push(w.iter().collect()); }
        for c in chars { out.push(c.to_string()); }
    }
    out
}

fn fts_tokens(text: &str) -> String {
    tokenize(text).join(" ")
}

fn index_doc(conn: &Connection, id: i64, text: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO docs_fts(rowid, tokens) VALUES (?1, ?2)",
        params![id, fts_tokens(text)],
    )?;
    Ok(())
}

fn backfill_fts(conn: &Connection) -> Result<()> {
    let missing: Vec<(i64, String)> = {
        let mut stmt = conn.prepare(
            "SELECT id,text FROM docs WHERE id NOT IN (SELECT rowid FROM docs_fts) ORDER BY id",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        out
    };
    for (id, text) in missing {
        index_doc(conn, id, &text)?;
    }
    Ok(())
}

fn search_docs(conn: &Connection, query: &str, limit: usize) -> Result<Vec<Doc>> {
    let q = tokenize(query);
    if q.is_empty() { return Ok(Vec::new()); }
    // FTS5 exposes bm25() and persists the inverted index in SQLite.  The
    // previous implementation rebuilt an in-memory BM25 index from every doc
    // on every query, which is O(N) and can exhaust memory at 1M rows.
    let match_query = q
        .iter()
        .map(|t| format!("\"{}\"", t.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" OR ");
    let mut stmt = conn.prepare(
        "SELECT d.id, d.text, d.speaker
         FROM docs_fts JOIN docs d ON d.id = docs_fts.rowid
         WHERE docs_fts MATCH ?1
         ORDER BY bm25(docs_fts) LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![match_query, limit as i64], |r| {
        Ok(Doc { id: r.get(0)?, text: r.get(1)?, speaker: r.get(2)? })
    })?;
    let mut out = Vec::new();
    for r in rows { out.push(r?); }
    Ok(out)
}

fn recent(conn: &Connection, session: &str, limit: usize) -> Result<String> {
    let mut stmt = conn.prepare(
        "SELECT speaker,text FROM docs WHERE session_id=?1
         AND NOT (speaker='Luna' AND text IN
           ('我查了现有记忆，没有找到足够相关的记录。',
            '我暂时没有回答出来，可以换个说法吗？',
            '我在。'))
         ORDER BY id DESC LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![session, limit as i64], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut out = Vec::new();
    for r in rows { let (s, t) = r?; out.push(format!("{}：{}", s, t)); }
    out.reverse();
    Ok(out.join("\n"))
}

fn recent_user(conn: &Connection, session: &str, limit: usize) -> Result<String> {
    let mut stmt = conn.prepare(
        "SELECT text FROM docs WHERE session_id=?1 AND speaker='用户'
         ORDER BY id DESC LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![session, limit as i64], |r| r.get::<_, String>(0))?;
    let mut out = Vec::new();
    for r in rows { out.push(r?); }
    out.reverse();
    Ok(out.join("\n"))
}

fn first_user(conn: &Connection, session: &str) -> Result<Option<String>> {
    let mut stmt = conn.prepare(
        "SELECT text FROM docs WHERE session_id=?1 AND speaker='用户' ORDER BY id ASC LIMIT 1",
    )?;
    let mut rows = stmt.query(params![session])?;
    match rows.next()? {
        Some(row) => Ok(Some(row.get(0)?)),
        None => Ok(None),
    }
}

fn needs_context(message: &str) -> bool {
    let m = message.trim();
    let greetings = ["哈喽", "你好", "嗨", "早", "早上好", "晚上好", "晚安", "在吗", "喵"];
    if m.chars().count() <= 6
        && greetings.iter().any(|g| m.starts_with(g) || m.contains(g))
    {
        return false;
    }
    let follow = [
        "为什么", "怎么", "然后", "那", "这个", "它", "刚才", "之前",
        "你说", "真的", "吗", "呢", "啥", "什么", "？", "?",
    ];
    m.chars().count() <= 16 && follow.iter().any(|k| m.contains(k))
}

fn normalize_reply(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace() && !"，。！？、,.!?；;：:".contains(*c))
        .flat_map(|c| c.to_lowercase())
        .collect()
}

fn unsupported_memory_claim(answer: &str, context: &str) -> bool {
    for marker in ["你刚才说", "你刚才提到", "你之前说", "你之前提到"] {
        if let Some(pos) = answer.find(marker) {
            let claim: String = answer[pos + marker.len()..]
                .chars()
                .take_while(|c| !"，。！？、,.!?；;：:".contains(*c))
                .take(16)
                .collect();
            if claim.chars().count() >= 2 && !context.contains(&claim) {
                return true;
            }
        }
    }
    false
}

fn add_turn(conn: &Connection, session: &str, user: &str, assistant: &str) -> Result<()> {
    conn.execute("INSERT INTO docs(session_id,speaker,text) VALUES(?1,?2,?3)", params![session, "用户", user])?;
    let user_id = conn.last_insert_rowid();
    index_doc(conn, user_id, user)?;
    conn.execute("INSERT INTO docs(session_id,speaker,text) VALUES(?1,?2,?3)", params![session, "Luna", assistant])?;
    let assistant_id = conn.last_insert_rowid();
    index_doc(conn, assistant_id, assistant)?;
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
    let recent_user_text = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        recent_user(&conn, &session, 10).map_err(|e| e.to_string())?
    };
    let first_user_text = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        first_user(&conn, &session).map_err(|e| e.to_string())?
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
    let is_first_message_query = message.contains("最开始")
        || message.contains("第一句话")
        || message.contains("第一句")
        || message.contains("最初的");
    let chat_user = if recent_text.is_empty() {
        message.clone()
    } else if needs_context(&message) {
        format!("{recent_text}\n用户：{message}")
    } else {
        message.clone()
    };
    let mut answer = if is_identity {
        engine.generate(SYSTEM_IDENTITY, &message, 80).map_err(|e| e.to_string())?
    } else if is_calculation {
        let calc_user = format!("请直接回答：{message}");
        engine.generate(SYSTEM_CALCULATION, &calc_user, 120).map_err(|e| e.to_string())?
    } else if is_first_message_query {
        match &first_user_text {
            Some(first) => format!("你最开始说的是：「{first}」。"),
            None => String::new(),
        }
    } else {
        let router_user = if recent_text.is_empty() { message.clone() } else { format!("{recent_text}\n用户：{message}") };
        let router = engine.generate(SYSTEM_QUERY, &router_user, 128).map_err(|e| e.to_string())?;
        if let Some(query) = parse_search(&router) {
            let conn = state.db.lock().map_err(|e| e.to_string())?;
            let hits = search_docs(&conn, &query, 5).map_err(|e| e.to_string())?;
            if hits.is_empty() {
                // The router asked for memory, but there was no evidence.
                // Answer the current message directly. Do not replay the
                // recent context here: after a few fallback replies it can
                // poison the general chat prompt with "我查了现有记忆……".
                engine.generate(SYSTEM_CHAT, &chat_user, 160).map_err(|e| e.to_string())?
            } else {
                let snippets = hits.iter().enumerate().map(|(i, d)| format!("[{}] {}：{}", i + 1, d.speaker, d.text)).collect::<Vec<_>>().join("\n");
                let reader_user = format!("问题：{message}\n\n检索片段：\n{snippets}");
                let reader_answer = engine.generate(SYSTEM_READER, &reader_user, 160).map_err(|e| e.to_string())?;
                if sanitize(&reader_answer).is_empty()
                    || sanitize(&reader_answer).eq_ignore_ascii_case("<ABSTAIN>")
                {
                    engine.generate(SYSTEM_CHAT, &chat_user, 160).map_err(|e| e.to_string())?
                } else {
                    reader_answer
                }
            }
        } else {
            // The router decided that no memory lookup is needed. Answer the
            // current message directly with the neutral general-chat prompt.
            engine.generate(SYSTEM_CHAT, &chat_user, 160).map_err(|e| e.to_string())?
        }
    };
    answer = sanitize(&answer);
    let normalized_user = normalize_reply(&message);
    let normalized_answer = normalize_reply(&answer);
    let grounding_context = format!("{recent_user_text}\n{message}");
    let echoed = !normalized_user.is_empty() && normalized_user == normalized_answer;
    let unsupported = unsupported_memory_claim(&answer, &grounding_context);
    let denial_loop = message.contains("我没说") && answer.contains("你没说");
    if echoed || unsupported {
        answer = "我一下子没跟上，你指的是哪件事？".into();
    } else if denial_loop {
        answer = "好，我记错了。你指的是哪件事？".into();
    }
    if answer.is_empty() || answer.eq_ignore_ascii_case("<ABSTAIN>") {
        answer = "我暂时没有回答出来，可以换个说法吗？".into();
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
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS docs(id INTEGER PRIMARY KEY, session_id TEXT, speaker TEXT, text TEXT);
                 CREATE INDEX IF NOT EXISTS idx_session ON docs(session_id);
                 CREATE VIRTUAL TABLE IF NOT EXISTS docs_fts
                   USING fts5(tokens, content='', tokenize='unicode61');",
            )?;
            backfill_fts(&conn)?;
            let engine = Engine::load(&model_path(app), 2048)?;
            app.manage(AppState { engine: Mutex::new(engine), db: Mutex::new(conn) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![chat, health])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
