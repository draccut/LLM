use std::fs;
use std::path::Path;

pub const MAX_FILE_SIZE: u64 = 0x1000 * 0x80; // 512 KB
pub const XML_OPEN: &str = "<";
pub const XML_CLOSE: &str = ">";
pub const XML_SLASH: &str = "</";
pub const NEWLINE: &str = "\n";

pub fn build_context_from_path(path: &str) -> Result<String, String> {
    let p = Path::new(path);
    if !p.exists() {
        return Err(format!("Pfad existiert nicht: {}", path));
    }
    let mut buf = String::with_capacity(0x4000);
    if p.is_file() {
        append_file(&mut buf, p)?;
    } else if p.is_dir() {
        walk_dir(&mut buf, p)?;
    } else {
        return Err(format!("Weder Datei noch Verzeichnis: {}", path));
    }
    Ok(buf)
}

fn append_file(buf: &mut String, path: &Path) -> Result<(), String> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if meta.len() > MAX_FILE_SIZE {
        return Ok(());
    }
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let name = path
    .file_name()
    .and_then(|n| n.to_str())
    .unwrap_or("unknown");
    buf.push_str(XML_OPEN);
    buf.push_str(name);
    buf.push_str(XML_CLOSE);
    buf.push_str(NEWLINE);
    buf.push_str(&content);
    buf.push_str(NEWLINE);
    buf.push_str(XML_SLASH);
    buf.push_str(name);
    buf.push_str(XML_CLOSE);
    buf.push_str(NEWLINE);
    buf.push_str(NEWLINE);
    Ok(())
}

fn walk_dir(buf: &mut String, dir: &Path) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_file() {
            let _ = append_file(buf, &path);
        } else if path.is_dir() {
            walk_dir(buf, &path)?;
        }
    }
    Ok(())
}
