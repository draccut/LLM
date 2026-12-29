pub const CREATE_RESPONSES_TABLE: &str = "
CREATE TABLE IF NOT EXISTS responses (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    llm_name TEXT NOT NULL,
    llm_quest TEXT NOT NULL,
    llm_response TEXT NOT NULL,
    sys_prompt TEXT NOT NULL DEFAULT ''
)";

pub const CREATE_DATEDAYS_TABLE: &str = "
CREATE TABLE IF NOT EXISTS dateDays (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    refResponses INTEGER NOT NULL,
    date DATETIME
)";

pub const INSERT_RESPONSE: &str = "
INSERT INTO responses (llm_name, llm_quest, llm_response, sys_prompt)
VALUES (?1, ?2, ?3, ?4)";

pub const INSERT_DATEDAYS: &str = "
INSERT INTO dateDays (refResponses, date) VALUES (?1, DATETIME())";

pub const SEARCH_RESPONSES: &str = "
SELECT id, llm_name, llm_quest, llm_response, sys_prompt
FROM responses
WHERE llm_response LIKE ?";
