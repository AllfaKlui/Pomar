//! Casos de referência: dados de entrada e os resultados esperados, capturados do protótipo original
//! (um app em HTML, hoje fora do repositório). Servem para garantir que as contas não mudem por engano.
//! O arquivo `referencia.json` é fixo; para uma regra nova, escreva um teste novo em `unidade.rs`.

use pomar_core::{clean, stats};
use serde_json::{json, Value};

fn referencia() -> Vec<Value> {
    serde_json::from_str(include_str!("referencia.json")).expect("referencia.json inválido")
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn close(a: f64, b: f64, ctx: &str) {
    assert!((a - b).abs() < 1e-6, "{ctx}: Rust={a} esperado={b}");
}

#[test]
fn clean_confere_com_a_referencia() {
    for c in referencia() {
        let nome = c["nome"].as_str().unwrap();
        let today = c["today"].as_str().unwrap();
        let st = clean(&c["raw"], today);
        let esp = &c["esperado"]["clean"];

        // hábitos (ids novos são aleatórios, então só conferimos o resto)
        let eh = esp["habits"].as_array().unwrap();
        assert_eq!(st.habits.len(), eh.len(), "{nome}: quantidade de hábitos");
        for (a, b) in st.habits.iter().zip(eh) {
            assert_eq!(a.name, b["name"].as_str().unwrap(), "{nome}: nome");
            let esp_dias = if b["days"].is_null() { json!([]) } else { b["days"].clone() };
            assert_eq!(serde_json::to_value(&a.days).unwrap(), esp_dias, "{nome}: dias de {}", a.name);
            let done: Value = serde_json::to_value(&a.done).unwrap();
            assert_eq!(done, b["done"], "{nome}: done de {}", a.name);
        }
        // mapas numéricos
        for (campo, mapa) in [("water", &st.water), ("mood", &st.mood), ("sleep", &st.sleep), ("steps", &st.steps)] {
            let e = esp[campo].as_object().unwrap();
            assert_eq!(mapa.len(), e.len(), "{nome}: {campo} tamanho");
            for (k, v) in e {
                close(*mapa.get(k).unwrap_or_else(|| panic!("{nome}: {campo} sem {k}")), f(v), &format!("{nome}.{campo}.{k}"));
            }
        }
        close(st.goal_ml, f(&esp["goalMl"]), &format!("{nome}.goalMl"));
        close(st.steps_goal, f(&esp["stepsGoal"]), &format!("{nome}.stepsGoal"));
        assert_eq!(st.ob as u64, esp["ob"].as_bool().map_or(esp["ob"].as_u64().unwrap_or(0), |b| b as u64), "{nome}: ob");

        // lançamentos
        let ef = esp["fin"].as_array().unwrap();
        assert_eq!(st.fin.len(), ef.len(), "{nome}: quantidade de lançamentos");
        for (a, b) in st.fin.iter().zip(ef) {
            assert_eq!(a.d, b["d"].as_str().unwrap(), "{nome}: data");
            assert_eq!(a.n, b["n"].as_str().unwrap(), "{nome}: descrição");
            close(a.v, f(&b["v"]), &format!("{nome}: valor"));
            assert_eq!((a.t.as_str(), a.k.as_str(), a.f.as_str(), a.rid.as_str()), (b["t"].as_str().unwrap(), b["k"].as_str().unwrap(), b["f"].as_str().unwrap(), b["rid"].as_str().unwrap()), "{nome}: t/k/f/rid");
        }
        let ew = esp["work"].as_array().unwrap();
        assert_eq!(st.work.len(), ew.len(), "{nome}: treinos");
        for (a, b) in st.work.iter().zip(ew) {
            assert_eq!((a.d.as_str(), a.n.as_str()), (b["d"].as_str().unwrap(), b["n"].as_str().unwrap()));
            close(a.m, f(&b["m"]), "minutos");
        }
        // ids sempre únicos e válidos
        let mut ids: Vec<&str> = st.fin.iter().map(|e| e.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), st.fin.len(), "{nome}: ids repetidos");
    }
}

#[test]
fn contas_conferem_com_a_referencia() {
    for c in referencia() {
        let nome = c["nome"].as_str().unwrap();
        let today = c["today"].as_str().unwrap();
        let month = c["esperado"]["month"].as_str().unwrap();
        let st = clean(&c["raw"], today);
        let e = &c["esperado"];

        assert_eq!(stats::pct(&st, today) as u64, e["pct"].as_u64().unwrap(), "{nome}: pct");
        assert_eq!(stats::streak(&st, today) as u64, e["streak"].as_u64().unwrap(), "{nome}: sequência");
        assert_eq!(stats::due_on(&st, today).len() as u64, e["due"].as_u64().unwrap(), "{nome}: hábitos do dia");
        for (h, esp) in st.habits.iter().zip(e["hstreak"].as_array().unwrap()) {
            assert_eq!(stats::habit_streak(h, today) as u64, esp.as_u64().unwrap(), "{nome}: sequência de {}", h.name);
        }
        close(stats::month_balance(&st, month), f(&e["monthBal"]), &format!("{nome}: saldo do mês"));
        let k = stats::kakebo(&st, month);
        let ek = &e["kakebo"];
        for (a, campo) in [(k.entradas, "entradas"), (k.essencial, "essencial"), (k.lazer, "lazer"), (k.extra, "extra"), (k.sem_categoria, "sem_categoria"), (k.gasto_total, "gasto_total"), (k.guardado, "guardado")] {
            close(a, f(&ek[campo]), &format!("{nome}: kakebo.{campo}"));
        }
        assert_eq!(k.lancamentos as u64, ek["lancamentos"].as_u64().unwrap(), "{nome}: kakebo.lancamentos");
    }
}

#[test]
fn guarda_o_que_nao_entende() {
    let raw = json!({"habits": [], "cc": {"limite": 1000}, "carteira": [{"tk": "ABCD3"}], "__proto__": {"x": 1}});
    let st = clean(&raw, "2026-12-17");
    assert_eq!(st.rest["cc"]["limite"], 1000);
    assert!(st.rest.contains_key("carteira"));
    assert!(!st.rest.contains_key("__proto__"));
    // e volta no JSON salvo
    let volta: Value = serde_json::to_value(&st).unwrap();
    assert_eq!(volta["cc"]["limite"], 1000);
    assert_eq!(volta["carteira"][0]["tk"], "ABCD3");
}

/// 1.0 e 1 são o mesmo número no JavaScript; aqui também.
fn norm(v: Value) -> Value {
    match v {
        Value::Number(n) => match n.as_f64() {
            Some(x) if x.fract() == 0.0 && x.abs() < 1e15 => json!(x as i64),
            _ => Value::Number(n),
        },
        Value::Array(a) => Value::Array(a.into_iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, norm(v))).collect()),
        o => o,
    }
}
fn j<T: serde::Serialize>(t: &T) -> Value {
    norm(serde_json::to_value(t).unwrap())
}

fn caso_casa() -> (Value, String) {
    let c = referencia().into_iter().find(|c| c["nome"] == "casa_treino").expect("caso casa_treino");
    let today = c["today"].as_str().unwrap().to_string();
    (c, today)
}

fn tarefas_json(st: &pomar_core::State) -> Value {
    Value::Array(st.casa.iter().map(|c| json!({"n": c.n, "room": c.room, "every": c.every, "last": c.last, "dn": c.dn, "prev": c.prev})).collect())
}

#[test]
fn casa_e_plano_clean_confere_com_a_referencia() {
    let (c, today) = caso_casa();
    let st = clean(&c["raw"], &today);
    let e = &c["esperado"]["casa"];
    assert_eq!(tarefas_json(&st), norm(e["clean"]["casa"].clone()), "tarefas");
    close(st.casa_done, f(&e["clean"]["casaDone"]), "casaDone");
    assert_eq!(j(&st.casa_log), norm(e["clean"]["casaLog"].clone()));
    assert_eq!(j(&st.mob), norm(e["clean"]["mob"].clone()));
    assert_eq!(j(&st.prof), e["clean"]["prof"]);
    assert_eq!(j(&st.plan), norm(e["clean"]["plan"].clone()));
    // ids únicos mesmo com repetidos e vazios
    let mut ids: Vec<&str> = st.casa.iter().map(|t| t.id.as_str()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), st.casa.len());
}

#[test]
fn casa_e_treino_calculos_conferem_com_a_referencia() {
    use pomar_core::{casa, treino};
    let (c, today) = caso_casa();
    let mut st = clean(&c["raw"], &today);
    let e = &c["esperado"]["casa"];
    for (i, t) in st.casa.iter().enumerate() {
        assert_eq!(casa::dias_ate(t, &today), e["dias"][i].as_i64().unwrap(), "dias da tarefa {i}");
        // o texto de referência começa com emoji; comparamos o texto depois dele
        let ref_txt = e["st"][i].as_str().unwrap();
        let ref_txt = ref_txt.trim_start_matches(|ch: char| !ch.is_alphanumeric()).trim();
        assert_eq!(casa::status(t, &today), ref_txt, "situação da tarefa {i}");
    }
    let due: Vec<usize> = casa::vencidas(&st, &today).iter().map(|t| st.casa.iter().position(|x| std::ptr::eq(x, *t)).unwrap()).collect();
    assert_eq!(serde_json::to_value(&due).unwrap(), e["due"]);
    for w in 1..=8 {
        let (t, d) = treino::fase(w as f64);
        assert_eq!(json!([t, d]), e["fases"][w - 1], "fase da semana {w}");
        treino::aplicar_modo(&mut st);
        assert_eq!(treino::feitos_na_semana(&st, w as f64) as u64, e["semana"][w - 1].as_u64().unwrap(), "feitos na semana {w}");
    }
    let (min, n) = treino::resumo_7dias(&st, &today);
    close(min, f(&e["r7"]["min"]), "minutos 7 dias");
    assert_eq!(n as u64, e["r7"]["n"].as_u64().unwrap());
}

#[test]
fn sequencia_de_acoes_confere_com_a_referencia() {
    use pomar_core::casa::{self, Inicio};
    use pomar_core::treino;
    let (c, today) = caso_casa();
    let mut st = clean(&c["raw"], &today);
    let mut n = 0;
    let mut id = || {
        n += 1;
        format!("n{n}")
    };
    // a mesma sequência de ações usada para capturar o resultado esperado
    casa::fazer(&mut st, "c1", &today);
    casa::fazer(&mut st, "c2", &today);
    casa::fazer(&mut st, "c2", &today);
    casa::desfazer(&mut st, "c1", &today);
    casa::desfazer(&mut st, "c4", &today);
    casa::adiar(&mut st, "c3", &today);
    casa::mudar_intervalo(&mut st, "c5", 14);
    assert!(casa::adicionar(&mut st, id(), "Nova", "Sala", 7, Inicio::Amanha, &today));
    assert!(casa::adicionar(&mut st, id(), "Feita", "Sala", 3, Inicio::JaFiz, &today));
    assert!(casa::adicionar(&mut st, id(), "Hoje", "Geral", 2, Inicio::Hoje, &today));
    let vazio = casa::adicionar(&mut st, id(), "", "Sala", 2, Inicio::Hoje, &today);
    assert!(!vazio, "nome vazio não adiciona");
    casa::remover(&mut st, "c6");
    casa::sugestao(&mut st, 0, id(), &today);
    casa::sugestao(&mut st, 0, id(), &today);
    casa::sugestao(&mut st, 3, id(), &today);
    treino::definir_perfil(&mut st, "modo", "Academia");
    treino::alternar(&mut st, "2-0-0");
    treino::alternar(&mut st, "2-c-1");
    treino::definir_perfil(&mut st, "modo", "Calistenia em casa");
    treino::aplicar_modo(&mut st);
    treino::alternar(&mut st, "2-0-1");
    treino::alternar(&mut st, "2-0-0");
    treino::escolher_semana(&mut st, 3);
    treino::escolher_dia(&mut st, 2);
    treino::anotar(&mut st, "Prancha (s)", 3, "45");
    treino::anotar(&mut st, "Supino reto (kg)", 1, "60");
    assert!(treino::registrar(&mut st, "Corrida", 30.0, &today));
    assert!(!treino::registrar(&mut st, "", 5.0, &today));
    assert!(!treino::registrar(&mut st, "Zero", 0.0, &today));
    treino::definir_perfil(&mut st, "niv", "Iniciante");

    let e = &c["esperado"]["casa"]["ops"];
    assert_eq!(tarefas_json(&st), e["casa"], "tarefas depois das ações");
    close(st.casa_done, f(&e["casaDone"]), "casaDone");
    assert_eq!(j(&st.casa_log), norm(e["casaLog"].clone()), "casaLog");
    assert_eq!(j(&st.plan), norm(e["plan"].clone()), "plano");
    assert_eq!(j(&st.prof), e["prof"], "perfil");
    let work: Vec<Value> = st.work.iter().map(|w| json!({"d": w.d, "n": w.n, "m": w.m})).collect();
    assert_eq!(norm(Value::Array(work)), norm(e["work"].clone()), "treinos livres");
}
