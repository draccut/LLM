const NONZERO_FALLBACK_24: u32 = 0x000001u32;
const RESET: &str = "\x1b[0m";

pub fn priln(color: u64, text: &str) {
    let fg_seq = ansi_fg(color);
    println!("{}{}{}", fg_seq, text, RESET);
}

fn ansi_fg(color: u64) -> String {
    let mut fg24 = (color & 0xFFFFFF) as u32;
    if fg24 == 0 {
        fg24 = NONZERO_FALLBACK_24;
    }
    let r = ((fg24 >> 16) & 0xFF) as u8;
    let g = ((fg24 >> 8) & 0xFF) as u8;
    let b = (fg24 & 0xFF) as u8;
    format!("\x1b[38;2;{};{};{}m", r, g, b)
}

pub fn clogg(message: &str) {
    priln(0xFFFF00, message);
}
