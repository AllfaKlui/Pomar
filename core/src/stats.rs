//! Contas e estatísticas: hábitos, sequências, finanças do mês e Kakebo.

use crate::dates;
use crate::model::*;

pub fn habit_due(h: &Habit, date: &str) -> bool {
    h.days.is_empty() || dates::parse(date).map_or(false, |n| h.days.contains(&dates::weekday(n)))
}

pub fn due_on<'a>(s: &'a State, date: &str) -> Vec<&'a Habit> {
    s.habits.iter().filter(|h| habit_due(h, date)).collect()
}

/// Porcentagem (0 a 100) dos hábitos de hoje que foram feitos.
pub fn pct(s: &State, date: &str) -> u32 {
    let u = due_on(s, date);
    if u.is_empty() {
        return 0;
    }
    let feitos = u.iter().filter(|h| *h.done.get(date).unwrap_or(&false)).count();
    ((feitos as f64 / u.len() as f64) * 100.0).round() as u32
}

/// Dias seguidos em que todos os hábitos programados foram feitos.
/// Dias sem hábito programado são neutros. Hoje ainda não feito não quebra a sequência.
pub fn streak(s: &State, today: &str) -> u32 {
    let Some(t) = dates::parse(today) else { return 0 };
    let mut n = 0;
    for i in 0..400 {
        let k = dates::fmt(t - i);
        let u = due_on(s, &k);
        if !u.is_empty() {
            if u.iter().all(|h| *h.done.get(&k).unwrap_or(&false)) {
                n += 1;
            } else if i != 0 {
                break;
            }
        }
    }
    n
}

pub fn habit_streak(h: &Habit, today: &str) -> u32 {
    let Some(t) = dates::parse(today) else { return 0 };
    let mut n = 0;
    for i in 0..400 {
        let k = dates::fmt(t - i);
        if habit_due(h, &k) {
            if *h.done.get(&k).unwrap_or(&false) {
                n += 1;
            } else if i != 0 {
                break;
            }
        }
    }
    n
}

/// Saldo do mês (entradas menos saídas) para o mês de `month` ("AAAA-MM").
pub fn month_balance(s: &State, month: &str) -> f64 {
    s.fin
        .iter()
        .filter(|x| x.d.starts_with(month))
        .map(|x| if x.t == "e" { x.v } else { -x.v })
        .sum()
}

#[derive(Debug, Default, PartialEq)]
pub struct Kakebo {
    pub entradas: f64,
    pub essencial: f64,
    pub lazer: f64,
    pub extra: f64,
    pub sem_categoria: f64,
    pub gasto_total: f64,
    pub guardado: f64,
    pub lancamentos: usize,
}

/// Kakebo do mês: o que foi guardado ("G") não conta como gasto.
pub fn kakebo(s: &State, month: &str) -> Kakebo {
    let mut r = Kakebo::default();
    for x in s.fin.iter().filter(|x| x.d.starts_with(month)) {
        r.lancamentos += 1;
        if x.t == "e" {
            r.entradas += x.v;
        } else {
            match x.k.as_str() {
                "G" => r.guardado += x.v,
                "E" => r.essencial += x.v,
                "L" => r.lazer += x.v,
                "X" => r.extra += x.v,
                _ => r.sem_categoria += x.v,
            }
        }
    }
    r.gasto_total = r.essencial + r.lazer + r.extra + r.sem_categoria;
    r
}
