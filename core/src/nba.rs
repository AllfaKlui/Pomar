//! "Próxima melhor ação": sugestões em ordem de prioridade. Versão inicial com as regras que só
//! dependem de dados já modelados no desktop (hábitos, água, sono, humor). As demais regras da versão
//! outras áreas (fatura, contas, casa, treino) entram quando esses dados forem modelados.

use crate::stats;
use crate::model::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Suggestion {
    pub id: &'static str,
    pub priority: u32,
    pub title: String,
    pub detail: String,
}

/// `hour` é a hora local (0 a 23); recebê-la como parâmetro deixa as regras fáceis de testar.
pub fn suggestions(s: &State, today: &str, hour: u32, snoozed: &[&str]) -> Vec<Suggestion> {
    let mut v: Vec<Suggestion> = vec![];
    let mut add = |id: &'static str, p: u32, t: String, d: String| {
        if !snoozed.contains(&id) {
            v.push(Suggestion { id, priority: p, title: t, detail: d });
        }
    };

    let pendentes: Vec<&str> = stats::due_on(s, today)
        .into_iter()
        .filter(|h| !*h.done.get(today).unwrap_or(&false))
        .map(|h| h.name.as_str())
        .collect();
    if !pendentes.is_empty() && hour >= 18 {
        let n = pendentes.len();
        add(
            "hab",
            70,
            format!("Faltam {} {} hoje", n, if n == 1 { "hábito" } else { "hábitos" }),
            pendentes.iter().take(3).cloned().collect::<Vec<_>>().join(", "),
        );
    }

    let ml = *s.water.get(today).unwrap_or(&0.0);
    let p = ml / s.goal_ml;
    if hour >= 15 && p < 0.6 {
        add("agua", 65, format!("Você está em {}% da meta de água", (p * 100.0).round()), "Beba agora e depois ao longo da tarde.".into());
    } else if hour >= 11 && p < 0.3 {
        add("agua", 55, format!("Você está em {}% da meta de água", (p * 100.0).round()), "Um copo agora ajuda.".into());
    }

    if hour < 13 && s.sleep.get(today).copied().unwrap_or(0.0) == 0.0 {
        add("sono", 45, "Registre quantas horas você dormiu".into(), "Ver o sono ao longo da semana ajuda a entender sua energia.".into());
    }
    if hour >= 19 && s.mood.get(today).copied().unwrap_or(0.0) == 0.0 {
        add("humor", 35, "Como foi o seu dia?".into(), "Um toque para registrar o humor.".into());
    }

    v.sort_by(|a, b| b.priority.cmp(&a.priority));
    v
}
