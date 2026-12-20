//! Casa: tarefas que se repetem. 
//! Próxima data = última + intervalo. Marcar como feita move a última para hoje.

use crate::dates;
use crate::model::*;

fn n(s: &str) -> i64 {
    dates::parse(s).unwrap_or(0)
}

/// Dias até a tarefa vencer (negativo = atrasada).
pub fn dias_ate(c: &Tarefa, today: &str) -> i64 {
    n(&c.last) + c.every - n(today)
}

/// Tarefas que vencem hoje ou estão atrasadas e ainda não foram feitas hoje, as mais atrasadas primeiro.
pub fn vencidas<'a>(s: &'a State, today: &str) -> Vec<&'a Tarefa> {
    let mut v: Vec<&Tarefa> = s.casa.iter().filter(|c| c.dn != today && dias_ate(c, today) <= 0).collect();
    v.sort_by_key(|c| dias_ate(c, today));
    v
}

pub fn feitas_hoje(s: &State, today: &str) -> usize {
    s.casa.iter().filter(|c| c.dn == today).count()
}

/// Texto de situação, sem emoji.
pub fn status(c: &Tarefa, today: &str) -> String {
    let d = dias_ate(c, today);
    if c.dn == today {
        "Feito hoje".into()
    } else if d < 0 {
        format!("atrasada há {} {}", -d, if d == -1 { "dia" } else { "dias" })
    } else if d == 0 {
        "Hoje".into()
    } else if d == 1 {
        "Amanhã".into()
    } else {
        format!("em {d} dias")
    }
}

/// Lista da aba: (vencem hoje ou já feitas hoje, próximas), filtradas por cômodo ("Todos" = sem filtro).
pub fn listas<'a>(s: &'a State, today: &str, room: &str) -> (Vec<&'a Tarefa>, Vec<&'a Tarefa>) {
    let f = |c: &&Tarefa| room == "Todos" || c.room == room;
    let mut hoje: Vec<&Tarefa> = s.casa.iter().filter(f).filter(|c| c.dn == today || dias_ate(c, today) <= 0).collect();
    hoje.sort_by_key(|c| (c.dn == today, dias_ate(c, today)));
    let mut prox: Vec<&Tarefa> = s.casa.iter().filter(f).filter(|c| c.dn != today && dias_ate(c, today) > 0).collect();
    prox.sort_by_key(|c| dias_ate(c, today));
    (hoje, prox)
}

fn add(d: &str, k: i64) -> String {
    dates::add(d, k).unwrap_or_else(|| d.to_string())
}

pub fn fazer(s: &mut State, id: &str, today: &str) {
    if let Some(c) = s.casa.iter_mut().find(|c| c.id == id) {
        if c.dn != today {
            c.prev = Some(c.last.clone());
            c.last = today.to_string();
            c.dn = today.to_string();
            s.casa_done += 1.0;
            *s.casa_log.entry(today.to_string()).or_insert(0.0) += 1.0;
        }
    }
}

pub fn desfazer(s: &mut State, id: &str, today: &str) {
    if let Some(c) = s.casa.iter_mut().find(|c| c.id == id) {
        if c.dn == today {
            c.last = c.prev.clone().unwrap_or_else(|| add(today, -c.every));
            c.dn.clear();
            s.casa_done = (s.casa_done - 1.0).max(0.0);
            let e = s.casa_log.entry(today.to_string()).or_insert(0.0);
            *e = (*e - 1.0).max(0.0);
        }
    }
}

/// Adia para amanhã.
pub fn adiar(s: &mut State, id: &str, today: &str) {
    if let Some(c) = s.casa.iter_mut().find(|c| c.id == id) {
        c.last = add(today, 1 - c.every);
        c.dn.clear();
    }
}

pub fn mudar_intervalo(s: &mut State, id: &str, dias: i64) {
    if let Some(c) = s.casa.iter_mut().find(|c| c.id == id) {
        c.every = dias.max(1);
    }
}

pub fn remover(s: &mut State, id: &str) {
    s.casa.retain(|c| c.id != id);
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Inicio {
    Hoje,
    Amanha,
    JaFiz,
}

/// Adiciona uma tarefa. Devolve false se o nome estiver vazio.
pub fn adicionar(s: &mut State, id: String, nome: &str, room: &str, every: i64, inicio: Inicio, today: &str) -> bool {
    let nome: String = nome.trim().chars().take(80).collect();
    if nome.is_empty() {
        return false;
    }
    let every = every.max(1);
    let (last, dn) = match inicio {
        Inicio::JaFiz => (today.to_string(), today.to_string()),
        Inicio::Amanha => (add(today, 1 - every), String::new()),
        Inicio::Hoje => (add(today, -every), String::new()),
    };
    s.casa.push(Tarefa { id, n: nome, room: room.chars().take(30).collect(), every, last, dn, prev: None });
    true
}

/// Adiciona uma sugestão pronta (índice em `dados::CASA_SUG`), sem duplicar.
pub fn sugestao(s: &mut State, i: usize, id: String, today: &str) {
    if let Some(&(nome, room, every)) = crate::dados::CASA_SUG.get(i) {
        if s.casa.iter().any(|c| c.n == nome) {
            return;
        }
        s.casa.push(Tarefa { id, n: nome.into(), room: room.into(), every, last: add(today, -every), dn: String::new(), prev: None });
    }
}

pub fn nome_intervalo(dias: i64) -> String {
    crate::dados::EVERY.iter().find(|e| e.0 == dias).map(|e| e.1.to_string()).unwrap_or_else(|| format!("A cada {dias} dias"))
}
