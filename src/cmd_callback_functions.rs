use std::sync::OnceLock;

use crate::config_loader::*;
use crate::dispatcher_struct::AppFuture;
use crate::llm_list::{LLM_LIST, LLM_LIST_LEN};
use crate::open_ki_api::ask_llm;
use crate::file_reader::build_context_from_path;
use crate::path_config::SQLITE_DATABASE_PATH;
use crate::sysprompts::SYS_PROMPTS;

pub struct ChatBuffer {
    pub prompt: OnceLock<String>,
    pub response: OnceLock<String>,
}

pub static CHAT_BUF: ChatBuffer = ChatBuffer {
    prompt: OnceLock::new(),
    response: OnceLock::new(),
};

pub async fn try_until_success(request_str: &str, start_index: u64, llm_res_txt: &mut String) {
    let len = LLM_LIST_LEN as u64;
    if len == 0 {
        println!("Keine Modelle in der Liste.");
        return;
    }
    let start = start_index % len;
    for offset in 0..len {
        let i = ((start + offset) % len) as usize;
        let llm = &LLM_LIST[i];
        println!("Probiere Modell [{}]: {}", i, llm);
        if ask_llm(llm, request_str, llm_res_txt).await {
            return;
        }
        println!("{} fehlgeschlagen. Versuche nächstes Modell...", llm);
    }
    println!("Kein LLM erreichbar.");
}

pub fn build_sys_prompt(sys_id: usize, args: &[String]) -> String {
    let user_prompt = args.join(" ");
    if sys_id == 0 || sys_id >= SYS_PROMPTS.len() {
        return user_prompt;
    }
    let mut buf = String::with_capacity(SYS_PROMPTS[sys_id].len() + user_prompt.len() + 1);
    buf.push_str(SYS_PROMPTS[sys_id]);
    buf.push('\n');
    buf.push_str(&user_prompt);
    buf
}

pub fn print_llm_list() {
    for i in 0..LLM_LIST_LEN {
        println!("{}: {}", i, LLM_LIST[i]);
    }
}

pub fn print_sys_prompt_list() {
    for i in 0..SYS_PROMPTS.len() {
        println!("{}: {}", i, SYS_PROMPTS[i]);
    }
}

pub fn cmd_read(args: Vec<String>) -> AppFuture {
    Box::pin(async move {
        if args.len() < 2 {
            println!("Verwendung: --read <datei|ordner> <prompt...>");
            return;
        }
        if args.len() < 3 {
            let path = &args[1];
            let context = match build_context_from_path(path) {
                Ok(c) => c,
                Err(e) => {
                    println!("Fehler beim Lesen des Kontexts: {}", e);
                    return;
                }
            };
            let full_request = format!("\n{}", context);
            let mut llm_res_txt = String::new();
            let raw_cfg = load_config();
            try_until_success(&full_request, get_llm_index(raw_cfg) as u64, &mut llm_res_txt).await;
            if !llm_res_txt.is_empty() {
                let _ = CHAT_BUF.response.set(llm_res_txt);
            } else {
                println!("Fehler: Es konnte keine Antwort generiert werden.");
            }
        } else {
            let path = &args[1];
            let user_prompt = args[2..].join(" ");
            println!("Lese Kontext aus: {}...", path);
            let context = match build_context_from_path(path) {
                Ok(c) => c,
             Err(e) => {
                 println!("Fehler beim Lesen des Kontexts: {}", e);
                 return;
             }
            };
            let full_request = format!("Kontext:\n{}\n\nFrage: {}", context, user_prompt);
            let _ = CHAT_BUF.prompt.set(full_request.clone());
            let mut llm_res_txt = String::new();
            let raw_cfg = load_config();
            try_until_success(&full_request, get_llm_index(raw_cfg) as u64, &mut llm_res_txt).await;
            if !llm_res_txt.is_empty() {
                let _ = CHAT_BUF.response.set(llm_res_txt);
            } else {
                println!("Fehler: Es konnte keine Antwort generiert werden.");
            }
        }
    })
}

pub fn cmd_set_llm(args: Vec<String>) -> AppFuture {
    Box::pin(async move {
        if args.len() < 2 {
            println!("Usage: --set-llm <id>");
            return;
        }
        match args[1].parse::<u8>() {
            Ok(idx) => {
                let cfg = load_config();
                save_config(with_llm_index(cfg, idx));
                println!("LLM-Index gespeichert: {}", idx);
            }
            Err(_) => println!("Ungültiger Index (0-255)"),
        }
    })
}

pub fn cmd_set_sys(args: Vec<String>) -> AppFuture {
    Box::pin(async move {
        if args.len() < 2 {
            println!("Usage: --set-sys <id>");
            return;
        }
        match args[1].parse::<u8>() {
            Ok(idx) => {
                if (idx as usize) >= SYS_PROMPTS.len() {
                    println!("Systemprompt existiert nicht (0-{})", SYS_PROMPTS.len() - 1);
                    return;
                }
                let cfg = load_config();
                save_config(with_sys_index(cfg, idx));
                println!("Sysprompt-Index gespeichert: {}", idx);
            }
            Err(_) => println!("Ungültiger Index (0-255)"),
        }
    })
}

pub fn cmd_default(args: Vec<String>) -> AppFuture {
    Box::pin(async move {
        if args.is_empty() || args.iter().all(|s| s.is_empty()) {
            println!("Kein Prompt angegeben.");
            return;
        }
        let cfg = load_config();
        let llm_idx = get_llm_index(cfg) as u64;
        let sys_idx = get_sys_index(cfg) as usize;
        let prompt = build_sys_prompt(sys_idx, &args);
        let mut response_txt_buffer = String::with_capacity(0xFF);
        try_until_success(&prompt, llm_idx, &mut response_txt_buffer).await;
        let _ = CHAT_BUF.prompt.set(prompt.clone());
        let _ = CHAT_BUF.response.set(response_txt_buffer.clone());
        if !response_txt_buffer.is_empty() {
            let db = match crate::llm_database::LLMDatabase::new(SQLITE_DATABASE_PATH) {
                Some(database) => database,
             None => {
                 println!("Konnte DB nicht öffnen – Antwort nicht gespeichert.");
                 return;
             }
            };
            let llm_name = LLM_LIST[get_llm_index(cfg) as usize];
            let sys_prompt = if sys_idx < SYS_PROMPTS.len() {
                SYS_PROMPTS[sys_idx]
            } else {
                ""
            };
            if db.write_xxx(llm_name, &prompt, &response_txt_buffer, sys_prompt) {
                println!("Antwort automatisch in DB gespeichert.");
            } else {
                println!("Fehler beim Speichern in die DB.");
            }
        }
    })
}

pub fn cmd_list_llm(_: Vec<String>) -> AppFuture {
    Box::pin(async move {
        print_llm_list();
    })
}

pub fn cmd_list_sys(_: Vec<String>) -> AppFuture {
    Box::pin(async move {
        print_sys_prompt_list();
    })
}

pub fn cmd_db_search_content(pre_args: Vec<String>) -> AppFuture {
    let args = pre_args[1..].to_vec();
    Box::pin(async move {
        let db = match crate::llm_database::LLMDatabase::new(SQLITE_DATABASE_PATH) {
            Some(database) => database,
             None => return,
        };
        if args.is_empty() {
            println!("Kein Suchbegriff angegeben.");
            return;
        }
        let search_result = db.search_xxx(&args[0]);
        if let Some((id, prompt, response, date, sys)) = search_result {
            let prompt = prompt.replace("\\n", "\n");
            let response = response.replace("\\n", "\n");
            let sys = sys.replace("\\n", "\n");
            println!("[{}] {} | {} | {} | sys: {}", id, date, prompt, response, sys);
        }
    })
}
