//! Validação de dados que entram (arquivo ou backup): descarta o que é inválido e completa o que falta.
//! Tipos são forçados, textos limitados, ids e datas checados. Nunca falha: dado ruim é descartado ou corrigido.

use crate::dates;
use crate::model::*;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub const HABITOS_INICIAIS: [&str; 6] = ["Acordar cedo", "Planejar o dia", "Treinar", "Ler 10 páginas", "Meditar 5 min", "Revisar finanças"];

const KEYS_PROTEGIDAS: [&str; 3] = ["__proto__", "constructor", "prototype"];

fn num(v: Option<&Value>, def: f64) -> f64 {
    let x = match v {
        Some(Value::Number(n)) => n.as_f64(),
        // regra herdada do protótipo original: texto vazio usa o padrão; texto numérico vira número (vírgula não vale)
        Some(Value::String(s)) if s.trim().is_empty() => None,
        Some(Value::String(s)) => s.trim().parse::<f64>().ok(),
        Some(Value::Bool(b)) => Some(*b as u8 as f64),
        Some(Value::Null) => Some(0.0),
        _ => None,
    };
    match x {
        Some(x) if x.is_finite() => x,
        _ => def,
    }
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map_or(true, |x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

fn text(v: Option<&Value>, max: usize) -> String {
    match v {
        Some(Value::String(s)) => s.chars().take(max).collect(),
        Some(Value::Number(n)) => n.to_string().chars().take(max).collect(),
        _ => String::new(),
    }
}

fn id_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= 24 && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

fn arr(v: Option<&Value>) -> &[Value] {
    match v {
        Some(Value::Array(a)) => a,
        _ => &[],
    }
}

fn obj(v: Option<&Value>) -> Option<&Map<String, Value>> {
    match v {
        Some(Value::Object(o)) => Some(o),
        _ => None,
    }
}

/// Garante ids únicos e válidos (gera um novo quando falta ou repete).
struct Ids(std::collections::HashSet<String>, u32);
impl Ids {
    fn new() -> Self {
        Ids(Default::default(), 0)
    }
    fn take(&mut self, want: &str, prefix: &str) -> String {
        if id_ok(want) && self.0.insert(want.to_string()) {
            return want.to_string();
        }
        loop {
            self.1 += 1;
            let c = format!("{prefix}{:x}", self.1);
            if self.0.insert(c.clone()) {
                return c;
            }
        }
    }
}

fn key_ok(k: &str) -> bool {
    !k.is_empty() && k.chars().count() <= 40 && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') && !KEYS_PROTEGIDAS.contains(&k)
}

fn num_map(v: Option<&Value>) -> BTreeMap<String, f64> {
    let mut m = BTreeMap::new();
    if let Some(o) = obj(v) {
        for (k, x) in o.iter().take(6000) {
            if key_ok(k) {
                m.insert(k.clone(), num(Some(x), 0.0));
            }
        }
    }
    m
}

/// Valida o JSON de estado. `today` (AAAA-MM-DD) substitui datas inválidas.
pub fn clean(raw: &Value, today: &str) -> State {
    let mut s = State::default();
    let o = match raw {
        Value::Object(o) => o,
        _ => return clean(&Value::Object(Map::new()), today),
    };

    let mut ids = Ids::new();
    // quem abre o app pela primeira vez (sem a chave "habits") recebe os hábitos iniciais, como no protótipo original
    if o.get("habits").map_or(true, Value::is_null) {
        for (i, n) in HABITOS_INICIAIS.iter().enumerate() {
            s.habits.push(Habit { id: format!("h{}", i + 1), name: n.to_string(), ..Default::default() });
        }
    }
    for h in arr(o.get("habits")).iter().take(200) {
        let name = text(h.get("name"), 80);
        let mut done = BTreeMap::new();
        if let Some(d) = obj(h.get("done")) {
            for (k, v) in d.iter().take(6000) {
                if key_ok(k) {
                    done.insert(k.clone(), truthy(v));
                }
            }
        }
        let mut days: Vec<u8> = arr(h.get("days"))
            .iter()
            .map(|x| num(Some(x), -1.0))
            .filter(|x| (0.0..=6.0).contains(x) && x.fract() == 0.0)
            .map(|x| x as u8)
            .collect();
        days.sort_unstable();
        days.dedup();
        if days.len() >= 7 {
            days.clear();
        }
        let id = ids.take(&text(h.get("id"), 40), "h");
        s.habits.push(Habit { id, name, done, days });
    }

    s.water = num_map(o.get("water"));
    let g = num(o.get("goalMl"), 2000.0);
    s.goal_ml = if g == 0.0 { 2000.0 } else { g };
    s.steps = num_map(o.get("steps")).into_iter().map(|(k, v)| (k, v.clamp(0.0, 200000.0))).collect();
    s.steps_goal = if o.contains_key("stepsGoal") && !o["stepsGoal"].is_null() { num(o.get("stepsGoal"), 8000.0).clamp(1000.0, 50000.0) } else { 8000.0 };
    s.sleep = num_map(o.get("sleep"));
    s.mood = num_map(o.get("mood"));

    let mut fid = Ids::new();
    let mut cid = Ids::new();
    for e in arr(o.get("fin")).iter().take(20000) {
        let d = text(e.get("d"), 10);
        let t = if text(e.get("t"), 1) == "e" { "e" } else { "s" };
        let k = text(e.get("k"), 1);
        let k = if ["E", "L", "X", "G"].contains(&k.as_str()) { k } else { String::new() };
        let f = if text(e.get("f"), 1) == "c" { "c" } else { "" };
        s.fin.push(Entry {
            id: fid.take(&text(e.get("id"), 40), "f"),
            d: if dates::is_date(&d) { d } else { today.to_string() },
            n: text(e.get("n"), 120),
            v: num(e.get("v"), 0.0),
            t: t.into(),
            k,
            f: f.into(),
            rid: {
                let r = text(e.get("rid"), 40);
                if id_ok(&r) { r } else { String::new() }
            },
        });
    }

    for w in arr(o.get("work")).iter().take(5000) {
        let d = text(w.get("d"), 10);
        s.work.push(Workout {
            d: if dates::is_date(&d) { d } else { today.to_string() },
            n: text(w.get("n"), 80),
            m: num(w.get("m"), 0.0),
        });
    }

    s.ob = o.get("ob").map_or(false, truthy) as u8;
    s.demo = o.get("demo").map_or(false, truthy) as u8;

    for t in arr(o.get("casa")).iter().take(500) {
        let every = num(t.get("every"), 7.0);
        let every = (every + 0.5).floor().max(1.0) as i64; // arredonda metades para cima
        let room = text(t.get("room"), 30);
        let (last, dn, prev) = (text(t.get("last"), 10), text(t.get("dn"), 10), text(t.get("prev"), 10));
        s.casa.push(Tarefa {
            id: cid.take(&text(t.get("id"), 40), "c"),
            n: text(t.get("n"), 80),
            room: if room.is_empty() { "Geral".into() } else { room },
            every,
            last: if dates::is_date(&last) { last } else { today.to_string() },
            dn: if dates::is_date(&dn) { dn } else { String::new() },
            prev: dates::is_date(&prev).then_some(prev),
        });
    }
    s.casa_done = num(o.get("casaDone"), 0.0);
    s.casa_log = num_map(o.get("casaLog"));
    s.mob = num_map(o.get("mob"));
    if let Some(p) = obj(o.get("prof")) {
        for (k, v) in p.iter().take(6000) {
            if k.len() <= 12 && !k.is_empty() && k.bytes().all(|b| b.is_ascii_lowercase()) {
                s.prof.insert(k.clone(), text(Some(v), 100));
            }
        }
    }
    let p = obj(o.get("plan"));
    let g = |k: &str| p.and_then(|p| p.get(k));
    let bool_map = |v: Option<&Value>| -> BTreeMap<String, bool> {
        let mut m = BTreeMap::new();
        if let Some(o) = obj(v) {
            for (k, x) in o.iter().take(6000) {
                if key_ok(k) {
                    m.insert(k.clone(), truthy(x));
                }
            }
        }
        m
    };
    s.plan.w = num(g("w"), 1.0).clamp(1.0, 8.0);
    if let Some(d) = g("d").filter(|d| !d.is_null()) {
        s.plan.d = Some(((num(Some(d), 0.0) + 0.5).floor()).clamp(0.0, 2.0) as u8);
    }
    s.plan.log = bool_map(g("log"));
    if let Some(o) = obj(g("tr")) {
        for (k, v) in o.iter().take(6000) {
            if !k.is_empty() && k.chars().count() <= 40 && !k.contains(['\n', '\r', '\u{2028}', '\u{2029}']) && !KEYS_PROTEGIDAS.contains(&k.as_str()) {
                let mut inner = BTreeMap::new();
                if let Some(i) = obj(Some(v)) {
                    for (kk, vv) in i.iter().take(6000) {
                        if key_ok(kk) {
                            inner.insert(kk.clone(), text(Some(vv), 10));
                        }
                    }
                }
                s.plan.tr.insert(k.clone(), inner);
            }
        }
    }
    if let Some(l) = obj(g("logs")) {
        s.plan.logs = Some(PlanLogs { c: bool_map(l.get("c")), g: bool_map(l.get("g")) });
    }

    // o resto passa sem mudança (preservado como veio)
    const MODELADAS: [&str; 17] = ["habits", "water", "goalMl", "fin", "work", "mood", "sleep", "steps", "stepsGoal", "ob", "demo", "casa", "casaDone", "casaLog", "mob", "plan", "prof"];
    for (k, v) in o {
        if !MODELADAS.contains(&k.as_str()) && !KEYS_PROTEGIDAS.contains(&k.as_str()) {
            s.rest.insert(k.clone(), v.clone());
        }
    }
    s
}
