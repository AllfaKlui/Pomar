//! Treino: plano de 8 semanas, progresso e treino livre. 

use crate::dados::*;
use crate::dates;
use crate::model::*;
use std::collections::BTreeMap;

pub fn academia(s: &State) -> bool {
    s.prof.get("modo").map(String::as_str) == Some("Academia")
}
pub fn iniciante(s: &State) -> bool {
    s.prof.get("niv").map(String::as_str) != Some("Intermediário")
}
pub fn dias_plano(s: &State) -> &'static [Dia] {
    if academia(s) { GYM } else { CAL0 }
}
pub fn core(s: &State) -> &'static [Ex] {
    if academia(s) { CORE_G } else { CORE0 }
}
pub fn acompanhamento(s: &State) -> &'static [&'static str] {
    if academia(s) { TRK_G } else { TRK0 }
}
pub fn cadeia(s: &State) -> &'static [&'static str] {
    if academia(s) { CHAIN_G } else { CHAIN0 }
}

/// Título e orientação da fase da semana `w`.
pub fn fase(w: f64) -> (&'static str, &'static str) {
    if w <= 2.0 {
        ("Fase 1 · Técnica", "2 séries por exercício, cerca de 50% do que você consegue. Foco em técnica e adaptação dos tendões.")
    } else if w <= 4.0 {
        ("Fase 2 · Volume", "3 séries por exercício, sem ir à falha. Aumente o volume.")
    } else {
        ("Fase 3 · Progressão", "3 a 4 séries, com 1 a 2 repetições de reserva. Progrida em dificuldade e inclua o circuito de gordura 1 a 2x por semana.")
    }
}

fn wtxt(w: f64) -> String {
    if w.fract() == 0.0 { format!("{}", w as i64) } else { format!("{w}") }
}

/// O progresso de cada modo fica em `plan.logs`, e `plan.log` espelha o modo atual.
pub fn aplicar_modo(s: &mut State) {
    let g = academia(s);
    let logs = s.plan.logs.get_or_insert_with(|| PlanLogs { c: s.plan.log.clone(), g: BTreeMap::new() });
    s.plan.log = if g { logs.g.clone() } else { logs.c.clone() };
}

/// Dia do plano mostrado: o escolhido, ou o do dia da semana (seg/qua/sex = 1º/2º/3º treino).
pub fn dia_atual(s: &State, hoje_semana: u8) -> usize {
    let hj = [1u8, 3, 5].iter().position(|&x| x == hoje_semana);
    let len = dias_plano(s).len();
    let d = s.plan.d.map(|d| d as usize).unwrap_or(hj.unwrap_or(0));
    d.min(len - 1)
}

pub fn dia_de_treino(hoje_semana: u8) -> Option<usize> {
    [1u8, 3, 5].iter().position(|&x| x == hoje_semana)
}

pub fn chave_dia(w: f64, d: usize, i: usize) -> String {
    format!("{}-{d}-{i}", wtxt(w))
}
pub fn chave_core(w: f64, i: usize) -> String {
    format!("{}-c-{i}", wtxt(w))
}

pub fn feito(s: &State, chave: &str) -> bool {
    *s.plan.log.get(chave).unwrap_or(&false)
}

/// Quantos exercícios foram feitos na semana `w`.
pub fn feitos_na_semana(s: &State, w: f64) -> usize {
    let pre = format!("{}-", wtxt(w));
    s.plan.log.iter().filter(|(k, v)| **v && k.starts_with(&pre)).count()
}

pub fn alternar(s: &mut State, chave: &str) {
    aplicar_modo(s);
    let g = academia(s);
    if let Some(l) = s.plan.logs.as_mut() {
        let m = if g { &mut l.g } else { &mut l.c };
        let v = !*m.get(chave).unwrap_or(&false);
        m.insert(chave.to_string(), v);
        s.plan.log = m.clone();
    }
}

pub fn escolher_semana(s: &mut State, w: u8) {
    s.plan.w = (w as f64).clamp(1.0, 8.0);
}
pub fn escolher_dia(s: &mut State, d: u8) {
    s.plan.d = Some(d.min(2));
}

pub fn anotar(s: &mut State, exercicio: &str, semana: u8, valor: &str) {
    let v: String = valor.trim().chars().take(10).collect();
    s.plan.tr.entry(exercicio.to_string()).or_default().insert(semana.to_string(), v);
}

pub fn definir_perfil(s: &mut State, chave: &str, valor: &str) {
    s.prof.insert(chave.to_string(), valor.chars().take(100).collect());
}

/// Texto do objetivo (menor de 18 anos e "Queima de gordura" recebe orientação própria).
pub fn objetivo(s: &State) -> Option<(String, String)> {
    let o = s.prof.get("obj").filter(|o| !o.is_empty())?;
    let idade: f64 = s.prof.get("age").and_then(|a| a.trim().parse().ok()).unwrap_or(0.0);
    let t = if idade > 0.0 && idade < 18.0 && o == "Queima de gordura" {
        "Para menores de 18 anos, foque em hábitos (sono, água e movimento) e converse com um responsável e um profissional antes de mexer na alimentação.".to_string()
    } else {
        OBJETIVOS.iter().find(|x| x.0 == o).map(|x| x.1.to_string()).unwrap_or_default()
    };
    Some((o.clone(), t))
}

/// Descanso sugerido para o objetivo.
pub fn descanso(s: &State) -> Option<(&str, &'static str)> {
    let o = s.prof.get("obj")?;
    DESCANSO_OBJ.iter().find(|x| x.0 == o).map(|x| (x.0, x.1))
}

/// Minutos e quantidade de treinos livres dos últimos 7 dias (conta datas depois de hoje − 7, incluindo datas futuras).
pub fn resumo_7dias(s: &State, today: &str) -> (f64, usize) {
    let t = dates::parse(today).unwrap_or(0);
    let v: Vec<&Workout> = s.work.iter().filter(|w| dates::parse(&w.d).map_or(false, |d| t - d < 7)).collect();
    (v.iter().map(|w| w.m).sum(), v.len())
}

/// Registra um treino livre (o mais novo fica primeiro). Falso se nome vazio ou minutos inválidos.
pub fn registrar(s: &mut State, nome: &str, minutos: f64, today: &str) -> bool {
    let n: String = nome.trim().chars().take(80).collect();
    if n.is_empty() || !(minutos > 0.0) || !minutos.is_finite() {
        return false;
    }
    s.work.insert(0, Workout { d: today.to_string(), n, m: minutos });
    true
}

pub fn apagar_treino(s: &mut State, i: usize) {
    if i < s.work.len() {
        s.work.remove(i);
    }
}

/// Endereço de busca de vídeo para o exercício.
pub fn url_video(nome: &str) -> String {
    let mut o = String::from("https://www.youtube.com/results?search_query=");
    for b in format!("{nome} como fazer").bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{b:02X}"));
        }
    }
    o
}
