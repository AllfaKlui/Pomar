//! Modelo de dados do Pomar (mesmo formato do arquivo de backup).
//! Os campos que não são modelados aqui passam intactos em `rest`, então abrir e salvar
//! um backup no desktop não apaga nada que o app ainda não entende (campos de versões antigas ou futuras).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Habit {
    pub id: String,
    pub name: String,
    /// data -> feito
    pub done: BTreeMap<String, bool>,
    /// dias da semana (0 = domingo). Vazio = todos os dias.
    pub days: Vec<u8>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub id: String,
    pub d: String,
    pub n: String,
    pub v: f64,
    /// "e" = entrada (ganho), "s" = saída (gasto)
    pub t: String,
    /// categoria: "", "E" essencial, "L" lazer, "X" extra, "G" guardado
    pub k: String,
    /// "c" = no cartão de crédito
    pub f: String,
    pub rid: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Workout {
    pub d: String,
    pub n: String,
    pub m: f64,
}

/// Tarefa recorrente da aba Casa.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Tarefa {
    pub id: String,
    pub n: String,
    pub room: String,
    /// intervalo em dias
    pub every: i64,
    /// última vez que venceu ou foi feita
    pub last: String,
    /// data em que foi marcada como feita ("" = não feita hoje)
    pub dn: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prev: Option<String>,
}

/// Progresso por modo de treino: "c" = calistenia, "g" = academia.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct PlanLogs {
    pub c: BTreeMap<String, bool>,
    pub g: BTreeMap<String, bool>,
}

/// Plano de treino de 8 semanas.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Plan {
    pub w: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d: Option<u8>,
    pub log: BTreeMap<String, bool>,
    /// exercício -> semana -> anotação
    pub tr: BTreeMap<String, BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logs: Option<PlanLogs>,
}

impl Default for Plan {
    fn default() -> Self {
        Plan { w: 1.0, d: None, log: BTreeMap::new(), tr: BTreeMap::new(), logs: None }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct State {
    pub habits: Vec<Habit>,
    pub water: BTreeMap<String, f64>,
    #[serde(rename = "goalMl")]
    pub goal_ml: f64,
    pub fin: Vec<Entry>,
    pub work: Vec<Workout>,
    pub mood: BTreeMap<String, f64>,
    pub sleep: BTreeMap<String, f64>,
    pub steps: BTreeMap<String, f64>,
    #[serde(rename = "stepsGoal")]
    pub steps_goal: f64,
    pub ob: u8,
    pub demo: u8,
    pub casa: Vec<Tarefa>,
    #[serde(rename = "casaDone")]
    pub casa_done: f64,
    #[serde(rename = "casaLog")]
    pub casa_log: BTreeMap<String, f64>,
    /// minutos de mobilidade por dia
    pub mob: BTreeMap<String, f64>,
    pub plan: Plan,
    /// perfil (modo, nível, objetivo, idade...)
    pub prof: BTreeMap<String, String>,
    /// tudo que o desktop ainda não entende, preservado como veio
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

impl Default for State {
    fn default() -> Self {
        State {
            habits: vec![],
            water: BTreeMap::new(),
            goal_ml: 2000.0,
            fin: vec![],
            work: vec![],
            mood: BTreeMap::new(),
            sleep: BTreeMap::new(),
            steps: BTreeMap::new(),
            steps_goal: 8000.0,
            ob: 0,
            demo: 0,
            casa: vec![],
            casa_done: 0.0,
            casa_log: BTreeMap::new(),
            mob: BTreeMap::new(),
            plan: Plan::default(),
            prof: BTreeMap::new(),
            rest: Map::new(),
        }
    }
}
