//! Ler e gravar o arquivo de dados e os backups. Gravação atômica: escreve num arquivo temporário e renomeia,
//! para que uma queda de energia no meio nunca deixe o arquivo pela metade.

use crate::clean::clean;
use crate::model::State;
use serde_json::{json, Value};
use std::{fs, io, path::Path};

pub const SCHEMA: u32 = 6;
const MAX_BYTES: u64 = 50 * 1024 * 1024;

pub fn parse_backup(text: &str, today: &str) -> Result<State, String> {
    let v: Value = serde_json::from_str(text).map_err(|_| "Arquivo inválido: não parece um backup do Pomar.".to_string())?;
    // aceita o envelope {app, schema, exportedAt, data} e também o estado puro (backups antigos)
    let raw = match v.get("data") {
        Some(d) if d.is_object() => d,
        _ => &v,
    };
    if !raw.get("habits").map_or(false, Value::is_array) {
        return Err("Arquivo inválido: não parece um backup do Pomar.".into());
    }
    Ok(clean(raw, today))
}

pub fn to_backup(s: &State, exported_at: &str) -> String {
    let data = serde_json::to_value(s).unwrap_or(Value::Null);
    serde_json::to_string_pretty(&json!({"app": "POMAR", "schema": SCHEMA, "exportedAt": exported_at, "data": data})).unwrap_or_default()
}

/// Carrega os dados. Arquivo ausente = estado novo; arquivo corrompido vira erro (o app avisa e não sobrescreve).
pub fn load(path: &Path, today: &str) -> io::Result<State> {
    match fs::metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(clean(&serde_json::json!({}), today)),
        Err(e) => return Err(e),
        Ok(m) if m.len() > MAX_BYTES => return Err(io::Error::new(io::ErrorKind::InvalidData, "arquivo grande demais")),
        Ok(_) => {}
    }
    let text = fs::read_to_string(path)?;
    parse_backup(&text, today).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

pub fn save(path: &Path, s: &State) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    // o arquivo de dados guarda o estado puro, o estado puro, sem envelope
    fs::write(&tmp, serde_json::to_string(s).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?)?;
    fs::rename(&tmp, path)
}
