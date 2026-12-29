use rusqlite::{Connection, Row, params};
use std::io::{self, Write};
use crate::sql_queries;

pub struct LLMDatabase {
    pub verbindung: Connection,
}

impl LLMDatabase {
    pub fn new(db_path: &str) -> Option<Self> {
        crate::clogg::clogg("Versuche Verbindung zu LLM-SQLite-Datei aufzubauen.");
        let verbindung = match Connection::open(db_path) {
            Ok(conn) => conn,
            Err(_) => {
                crate::clogg::clogg("Fehler: LLM-Datenbankdatei konnte nicht geoeffnet werden.");
                return None;
            }
        };
        let db = LLMDatabase { verbindung };
        if db.tabellen_erstellen() {
            Some(db)
        } else {
            None
        }
    }

    fn tabellen_erstellen(&self) -> bool {
        crate::clogg::clogg("Erstelle LLM-Tabellen falls nicht vorhanden.");
        let responses_ok = self.verbindung.execute(sql_queries::CREATE_RESPONSES_TABLE, ()).is_ok();
        let datedays_ok = self.verbindung.execute(sql_queries::CREATE_DATEDAYS_TABLE, ()).is_ok();
        responses_ok && datedays_ok
    }

    pub fn write_xxx(
        &self,
        llm_name: &str,
        llm_quest: &str,
        llm_response: &str,
        sys_prompt: &str,
    ) -> bool {
        crate::clogg::clogg("Fuehre LLM-Insert-Statements aus.");

        let response_ok = self.verbindung
            .execute(
                sql_queries::INSERT_RESPONSE,
                params![llm_name, llm_quest, llm_response, sys_prompt],
            )
            .is_ok();

        if !response_ok {
            crate::clogg::clogg("Fehler: Response-Insert fehlgeschlagen.");
            return false;
        }

        let new_id = self.verbindung.last_insert_rowid();

        let datedays_ok = self.verbindung
            .execute(sql_queries::INSERT_DATEDAYS, params![new_id])
            .is_ok();

        if datedays_ok {
            true
        } else {
            crate::clogg::clogg("Fehler: dateDays-Insert fehlgeschlagen.");
            false
        }
    }

    pub fn search_xxx(&self, topic: &str) -> Option<(i64, String, String, String, String)> {
        crate::clogg::clogg("Bereite LLM-Search-Query vor.");
        let mut stmt = match self.verbindung.prepare(sql_queries::SEARCH_RESPONSES) {
            Ok(s) => s,
            Err(e) => {
                crate::clogg::clogg(&format!("Fehler: Search-Statement: {e}"));
                return None;
            }
        };

        let search_pattern = format!("%{topic}%");
        const INDEX_ID: usize = 0;
        const INDEX_LLM: usize = 1;
        const INDEX_PROMPT: usize = 2;
        const INDEX_RESPONSE: usize = 3;
        const INDEX_SYS: usize = 4;

        let rows_result = stmt.query_map(params![search_pattern], |row: &Row| {
            Ok((
                row.get::<_, i64>(INDEX_ID)?,
                row.get::<_, String>(INDEX_LLM)?,
                row.get::<_, String>(INDEX_PROMPT)?,
                row.get::<_, String>(INDEX_RESPONSE)?,
                row.get::<_, String>(INDEX_SYS)?,
            ))
        });

        let rows: Vec<(i64, String, String, String, String)> = match rows_result {
            Ok(iter) => iter.filter_map(|r| r.ok()).collect(),
            Err(e) => {
                crate::clogg::clogg(&format!("Fehler: Search-Ausfuehrung: {e}"));
                return None;
            }
        };

        match rows.len() {
            0 => {
                println!("Keine Antworten gefunden die '{topic}' enthalten.");
                None
            }
            1 => Some(rows.into_iter().next().unwrap()),
            _ => benutzer_auswahl_durchfuehren(&rows),
        }
    }
}

fn benutzer_auswahl_durchfuehren(
    rows: &[(i64, String, String, String, String)],
) -> Option<(i64, String, String, String, String)> {
    println!("Gefunden {} Treffer:", rows.len());
    for (idx, (row_id, _name, _quest, resp, _sys)) in rows.iter().enumerate() {
        let snippet = if resp.len() <= 80 {
            resp.clone()
        } else {
            format!("{}...", &resp[..75])
        };
        println!("{}. [id={}] {}", idx + 1, row_id, snippet);
    }
    loop {
        print!("Geben Sie den Index (1–{}) der gewünschten Antwort ein: ", rows.len());
        let _ = io::stdout().flush();
        let mut eingabe = String::new();
        if io::stdin().read_line(&mut eingabe).is_err() {
            continue;
        }
        if let Ok(idx) = eingabe.trim().parse::<usize>() {
            if (1..=rows.len()).contains(&idx) {
                return Some(rows[idx - 1].clone());
            }
        }
        println!("Index außerhalb des Bereichs. Versuchen Sie es erneut.");
    }
}
