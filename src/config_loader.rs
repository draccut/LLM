use std::fs;
use std::path::Path;
use crate::clogg::priln;
use crate::llm_list::LLM_LIST;
use crate::path_config::CONFIG_PATH;
use crate::sysprompts::SYS_PROMPTS;

pub const MASK_LLM: u16 = 0xFF00;
pub const MASK_SYS: u16 = 0x00FF;
pub const MAX_PREVIEW_CHARS: usize = 0xFF;
pub const PREVIEW_SUFFIX: &str = " . . . .";

pub fn load_config() -> u16 {
    let path = Path::new(CONFIG_PATH);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    match fs::read(path) {
        Ok(bytes) if bytes.len() >= 2 => u16::from_le_bytes([bytes[0], bytes[1]]),
        Ok(bytes) if bytes.len() == 1 => u16::from_le_bytes([bytes[0], 0]),
        _ => {
            let _ = fs::write(path, 0u16.to_le_bytes());
            0
        }
    }
}

pub fn save_config(value: u16) {
    let path = Path::new(CONFIG_PATH);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, value.to_le_bytes());
}

pub fn get_llm_index(value: u16) -> u8 {
    ((value & MASK_LLM) >> 8) as u8
}

pub fn get_sys_index(value: u16) -> u8 {
    (value & MASK_SYS) as u8
}

pub fn with_llm_index(value: u16, llm: u8) -> u16 {
    (value & MASK_SYS) | ((llm as u16) << 8)
}

pub fn with_sys_index(value: u16, sys: u8) -> u16 {
    (value & MASK_LLM) | (sys as u16)
}

pub fn fist_255_chars(text: &str) -> String {
    if text.chars().count() <= MAX_PREVIEW_CHARS {
        text.to_string()
    } else {
        let truncated: String = text.chars().take(MAX_PREVIEW_CHARS).collect();
        format!("{}{}", truncated, PREVIEW_SUFFIX)
    }
}

pub fn print_current_config() {
    let raw = load_config();
    let syspro = fist_255_chars(SYS_PROMPTS[get_sys_index(raw) as usize]);
    priln(0xCCCCCC, &format!("current LLM in use: {}", LLM_LIST[get_llm_index(raw) as usize]));
    priln(0x00AAAA, &format!("current Sysprompt: {}", syspro));
}


