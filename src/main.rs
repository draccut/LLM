mod llm_list;
mod llm_database;
mod sql_queries;
mod clogg;
mod config_loader;
mod dispatcher_struct;
mod cmd_callback_functions;
mod file_reader;
mod path_config;
mod open_ki_api;
mod sysprompts;
mod version_includer;

use std::env;

use crate::config_loader::print_current_config;
use crate::dispatcher_struct::AppEntry;
use crate::cmd_callback_functions::*;
use crate::version_includer::print_version;

static DISPATCH_TABLE: &[AppEntry] = &[
    AppEntry {
        long_id: "--set-llm",
        short_id: "-L",
        desc: "LLM-Index speichern (Maske 0xFF00)",
        func_ptr: cmd_set_llm,
    },
    AppEntry {
        long_id: "--set-sys",
        short_id: "-S",
        desc: "Sysprompt-Index speichern (Maske 0x00FF)",
        func_ptr: cmd_set_sys,
    },
    AppEntry {
        long_id: "--list-llm",
        short_id: "-l",
        desc: "Modelle anzeigen",
        func_ptr: cmd_list_llm,
    },
    AppEntry {
        long_id: "--list-sys",
        short_id: "-s",
        desc: "Systemprompts anzeigen",
        func_ptr: cmd_list_sys,
    },
    AppEntry {
        long_id: "--search-in-db",
        short_id: "-sdb",
        desc: "Suche in DB nach Keyword",
        func_ptr: cmd_db_search_content,
    },
    AppEntry {
        long_id: "--read",
        short_id: "-r",
        desc: "Datei oder Ordner lesen und als Kontext an Prompt anhängen",
        func_ptr: cmd_read,
    },
];

fn print_dispatch_table() {
    println!("Verfügbare Befehle:");
    println!();
    for entry in DISPATCH_TABLE {
        println!("{:<28} {:<5} {}", entry.long_id, entry.short_id, entry.desc);
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_dispatch_table();
        print_current_config();
        print_version();
        return Ok(());
    }
    let target = &args[1];
    for entry in DISPATCH_TABLE {
        if target == entry.long_id || target == entry.short_id {
            (entry.func_ptr)(args[1..].to_vec()).await;
            return Ok(());
        }
    }
    cmd_default(args[1..].to_vec()).await;
    Ok(())
}


#[cfg(test)]
mod tests {
    use std::fs;
    use crate::config_loader::*;
    use crate::llm_database::LLMDatabase;

    const TEST_DB_PARTS: &[&str; 2] = &["/tmp/test_llm_database", ".db"];

    fn get_database_name_by_id(id_test: usize) -> String {
        format!("{}{}{}", TEST_DB_PARTS[0], id_test, TEST_DB_PARTS[1])
    }

    fn remove_database_file(id_test: usize) {
        let _ = fs::remove_file(get_database_name_by_id(id_test));
    }

    fn setup_clean_db(id_test: usize) -> LLMDatabase {
        remove_database_file(id_test);
        LLMDatabase::new(&get_database_name_by_id(id_test)).expect("Test-DB konnte nicht erstellt werden")
    }

    fn insert_five_entries(db: &LLMDatabase) {
        let entries = [
            ("Claude", "Was ist Rust?", "Rust ist eine Systemprogrammiersprache.", "sys1"),
            ("GPT-4", "Erkläre Ownership", "Ownership ist das zentrale Konzept in Rust.", "sys2"),
            ("Gemini", "Was ist ein Trait?", "Traits sind wie Interfaces.", "sys3"),
            ("Claude", "Wie funktioniert async?", "Async/Await ermöglicht Nebenläufigkeit.", "sys4"),
            ("GPT-4", "Was ist ein Borrow?", "Borrowing erlaubt Referenzen ohne Ownership-Transfer.", "sys5"),
        ];
        for (name, quest, resp, sys) in entries {
            assert!(db.write_xxx(name, quest, resp, sys));
        }
    }

    #[test]
    fn test_config_masks() {
        let base: u16 = 0xABCD;
        assert_eq!(get_llm_index(base), 0xAB);
        assert_eq!(get_sys_index(base), 0xCD);
        let rebuilt = with_llm_index(with_sys_index(0, 0xCD), 0xAB);
        assert_eq!(rebuilt, 0xABCD);
    }

    #[test]
    fn test_search_single_match() {
        let db = setup_clean_db(10);
        insert_five_entries(&db);
        let result = db.search_xxx("Borrow");
        assert!(result.is_some());
        let (id, name, quest, response, sys) = result.unwrap();
        assert!(id > 0);
        assert_eq!(name, "GPT-4");
        assert_eq!(quest, "Was ist ein Borrow?");
        assert!(response.contains("Borrowing"));
        assert_eq!(sys, "sys5");
        remove_database_file(10);
    }

    #[test]
    fn test_search_no_match() {
        let db = setup_clean_db(11);
        insert_five_entries(&db);
        let result = db.search_xxx("QuantencomputingXYZ123");
        assert!(result.is_none());
        remove_database_file(11);
    }
}
