//! Telas Casa e Treino (e o cartão da Casa no Hoje). As regras ficam no núcleo (`pomar_core::casa` e `treino`).

use crate::app::{new_id, PomarApp, LARANJA};
use eframe::egui::{self, Color32, RichText};
use pomar_core::casa::{self, Inicio};
use pomar_core::dados::{EVERY, ROOMS};
use pomar_core::{dates, treino};
use std::time::{Duration, Instant};

enum Acao {
    Fazer(String),
    Desfazer(String),
    Adiar(String),
    Intervalo(String, i64),
    Apagar(String),
}

struct Linha {
    id: String,
    nome: String,
    room: String,
    status: String,
    every: i64,
    vencida: bool,
    feita: bool,
}

const INICIOS: [(&str, Inicio); 3] = [("Começar hoje", Inicio::Hoje), ("Começar amanhã", Inicio::Amanha), ("Já fiz hoje", Inicio::JaFiz)];
const DESCANSOS: [(u64, &str); 5] = [(30, "30 s"), (45, "45 s"), (60, "1 min"), (90, "90 s"), (120, "2 min")];

fn botao_principal(ui: &mut egui::Ui, texto: &str) -> bool {
    ui.add(egui::Button::new(RichText::new(texto).color(Color32::WHITE)).fill(LARANJA)).clicked()
}

fn escolha_intervalo(ui: &mut egui::Ui, id: impl std::hash::Hash + std::fmt::Debug, atual: &mut i64) -> bool {
    let antes = *atual;
    egui::ComboBox::from_id_salt(id).selected_text(casa::nome_intervalo(*atual)).show_ui(ui, |ui| {
        let mut opcoes: Vec<i64> = EVERY.iter().map(|e| e.0).collect();
        if !opcoes.contains(atual) {
            opcoes.push(*atual);
            opcoes.sort_unstable();
        }
        for d in opcoes {
            ui.selectable_value(atual, d, casa::nome_intervalo(d));
        }
    });
    *atual != antes
}

impl PomarApp {
    // ---------------------------------------------------------------- Hoje: cartão da Casa
    pub(crate) fn casa_no_hoje(&mut self, ui: &mut egui::Ui, today: &str) {
        if self.state.casa.is_empty() {
            return;
        }
        let venc: Vec<(String, String, String)> = casa::vencidas(&self.state, today).iter().map(|c| (c.id.clone(), c.n.clone(), format!("{} · {}", c.room, casa::status(c, today)))).collect();
        let feitas = casa::feitas_hoje(&self.state, today);
        let mut fez: Option<String> = None;
        let mut abrir = false;
        Self::card(ui, |ui| {
            ui.label(RichText::new("Casa").strong());
            if venc.is_empty() {
                ui.label(RichText::new("Casa em dia").weak());
            }
            for (id, n, det) in venc.iter().take(5) {
                let mut c = false;
                if ui.checkbox(&mut c, n).changed() && c {
                    fez = Some(id.clone());
                }
                ui.label(RichText::new(det).weak().small());
            }
            if venc.len() > 5 {
                ui.label(RichText::new(format!("+{} na aba Casa", venc.len() - 5)).weak());
            }
            if feitas > 0 {
                ui.label(RichText::new(format!("{feitas} {} hoje", if feitas == 1 { "feita" } else { "feitas" })).weak());
            }
            abrir = ui.button("Abrir Casa").clicked();
        });
        if let Some(id) = fez {
            casa::fazer(&mut self.state, &id, today);
            self.save();
        }
        if abrir {
            self.ir_para_casa();
        }
    }

    // ---------------------------------------------------------------- Casa
    pub(crate) fn casa_tab(&mut self, ui: &mut egui::Ui, today: &str) {
        ui.heading("Casa");
        ui.label(RichText::new("Tarefas que se repetem. Marque como feita e o app calcula quando vence de novo.").weak());

        let t = today.to_string();
        self.duas(ui, |s, ui| s.casa_esq(ui, &t), |s, ui| s.casa_dir(ui, &t));
    }

    fn casa_esq(&mut self, ui: &mut egui::Ui, today: &str) {
        let pend = casa::vencidas(&self.state, today).len();
        let feitas = casa::feitas_hoje(&self.state, today);
        let total = pend + feitas;
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(pend.to_string()).size(26.0).strong());
                    ui.label(RichText::new(if pend == 1 { "tarefa para hoje" } else { "tarefas para hoje" }).weak());
                });
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(feitas.to_string()).size(26.0).strong());
                    ui.label(RichText::new("feitas hoje").weak());
                });
            });
            let p = if total == 0 { 0.0 } else { feitas as f32 / total as f32 };
            ui.add(egui::ProgressBar::new(p).fill(LARANJA));
        });

        // adicionar
        Self::card(ui, |ui| {
            ui.label(RichText::new("Adicionar tarefa").strong());
            ui.add(egui::TextEdit::singleline(&mut self.cs_nome).hint_text("Ex.: Lavar o banheiro").desired_width(f32::INFINITY));
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("cs_room").selected_text(ROOMS[self.cs_room]).show_ui(ui, |ui| {
                    for (i, r) in ROOMS.iter().enumerate() {
                        ui.selectable_value(&mut self.cs_room, i, *r);
                    }
                });
                egui::ComboBox::from_id_salt("cs_every").selected_text(EVERY[self.cs_every].1).show_ui(ui, |ui| {
                    for (i, e) in EVERY.iter().enumerate() {
                        ui.selectable_value(&mut self.cs_every, i, e.1);
                    }
                });
                egui::ComboBox::from_id_salt("cs_ini").selected_text(INICIOS[self.cs_ini].0).show_ui(ui, |ui| {
                    for (i, e) in INICIOS.iter().enumerate() {
                        ui.selectable_value(&mut self.cs_ini, i, e.0);
                    }
                });
            });
            if botao_principal(ui, "Adicionar") && casa::adicionar(&mut self.state, new_id(), &self.cs_nome, ROOMS[self.cs_room], EVERY[self.cs_every].0, INICIOS[self.cs_ini].1, today) {
                self.cs_nome.clear();
                self.save();
            }
        });

        // filtro por cômodo
        ui.horizontal(|ui| {
            ui.label("Cômodo:");
            egui::ComboBox::from_id_salt("cs_filtro").selected_text(self.cs_filtro.clone()).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.cs_filtro, "Todos".to_string(), "Todos");
                for r in ROOMS {
                    ui.selectable_value(&mut self.cs_filtro, r.to_string(), *r);
                }
            });
        });

    }

    fn casa_dir(&mut self, ui: &mut egui::Ui, today: &str) {
        let mk = |t: &pomar_core::Tarefa| Linha { id: t.id.clone(), nome: t.n.clone(), room: t.room.clone(), status: casa::status(t, today), every: t.every, vencida: t.dn != today && casa::dias_ate(t, today) <= 0, feita: t.dn == today };
        let (hoje, prox): (Vec<Linha>, Vec<Linha>) = {
            let (h, p) = casa::listas(&self.state, today, &self.cs_filtro);
            (h.into_iter().map(mk).collect(), p.into_iter().map(mk).collect())
        };
        let mut acao: Option<Acao> = None;
        let armado = self.casa_del.clone();

        Self::card(ui, |ui| {
            ui.label(RichText::new("Hoje").strong());
            if hoje.is_empty() {
                ui.label(RichText::new(if self.state.casa.is_empty() { "Nenhuma tarefa ainda. Use as sugestões abaixo." } else { "Nada para hoje." }).weak());
            }
            for l in &hoje {
                if let Some(a) = Self::linha_casa(ui, l, &armado) {
                    acao = Some(a);
                }
            }
        });
        if !prox.is_empty() {
            Self::card(ui, |ui| {
                ui.label(RichText::new("Próximas").strong());
                for l in &prox {
                    if let Some(a) = Self::linha_casa(ui, l, &armado) {
                        acao = Some(a);
                    }
                }
            });
        }

        if let Some(a) = acao {
            match a {
                Acao::Fazer(id) => casa::fazer(&mut self.state, &id, today),
                Acao::Desfazer(id) => casa::desfazer(&mut self.state, &id, today),
                Acao::Adiar(id) => casa::adiar(&mut self.state, &id, today),
                Acao::Intervalo(id, d) => casa::mudar_intervalo(&mut self.state, &id, d),
                Acao::Apagar(id) => {
                    if self.casa_del.as_deref() == Some(id.as_str()) {
                        casa::remover(&mut self.state, &id);
                        self.casa_del = None;
                    } else {
                        self.casa_del = Some(id);
                        return;
                    }
                }
            }
            self.save();
        }

        egui::CollapsingHeader::new("Sugestões prontas").show(ui, |ui| {
            ui.label(RichText::new("Toque para adicionar. Depois ajuste a frequência em cada tarefa.").weak());
            let mut add: Option<usize> = None;
            for (i, (nome, room, every)) in pomar_core::dados::CASA_SUG.iter().enumerate() {
                let tem = self.state.casa.iter().any(|c| c.n == *nome);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(*nome);
                        ui.label(RichText::new(format!("{room} · {}", casa::nome_intervalo(*every))).weak().small());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add_enabled(!tem, egui::Button::new(if tem { "Adicionada" } else { "Adicionar" })).clicked() {
                            add = Some(i);
                        }
                    });
                });
            }
            if let Some(i) = add {
                casa::sugestao(&mut self.state, i, new_id(), today);
                self.save();
            }
        });
        egui::CollapsingHeader::new("Sobre os lembretes").show(ui, |ui| {
            ui.label(RichText::new("Por enquanto o app avisa pelo cartão “Casa” na tela Hoje. Notificações com o app fechado ainda não existem no desktop. As datas de cada tarefa já ficam guardadas para isso.").weak());
        });
    }

    fn linha_casa(ui: &mut egui::Ui, l: &Linha, armado: &Option<String>) -> Option<Acao> {
        let mut acao = None;
        ui.separator();
        ui.horizontal(|ui| {
            let mut feita = l.feita;
            let t = if l.feita { RichText::new(&l.nome).strikethrough() } else { RichText::new(&l.nome).strong() };
            if ui.checkbox(&mut feita, t).changed() {
                acao = Some(if feita { Acao::Fazer(l.id.clone()) } else { Acao::Desfazer(l.id.clone()) });
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let a = armado.as_deref() == Some(l.id.as_str());
                if ui.small_button(if a { "Confirmar?" } else { "Apagar" }).clicked() {
                    acao = Some(Acao::Apagar(l.id.clone()));
                }
            });
        });
        ui.label(RichText::new(format!("{} · {}", l.room, l.status)).weak().small());
        ui.horizontal(|ui| {
            let mut e = l.every;
            if escolha_intervalo(ui, ("cs_e", &l.id), &mut e) {
                acao = Some(Acao::Intervalo(l.id.clone(), e));
            }
            if l.vencida && ui.button("Adiar para amanhã").clicked() {
                acao = Some(Acao::Adiar(l.id.clone()));
            }
        });
        acao
    }

    // ---------------------------------------------------------------- Treino
    pub(crate) fn treino_tab(&mut self, ui: &mut egui::Ui, today: &str) {
        ui.heading("Treino");
        let t = today.to_string();
        self.duas(ui, |s, ui| s.treino_esq(ui, &t), |s, ui| s.plano_treino(ui, &t));
    }

    fn treino_esq(&mut self, ui: &mut egui::Ui, today: &str) {
        let (min, n) = treino::resumo_7dias(&self.state, today);
        Self::card(ui, |ui| {
            ui.label(RichText::new(format!("{} min", min.round() as i64)).size(26.0).strong());
            ui.label(RichText::new(format!("nos últimos 7 dias · {n} treinos livres")).weak());
        });

        // descanso entre séries
        let restante = self.rest_end.map(|e| e.saturating_duration_since(Instant::now()));
        if let Some(r) = restante {
            if r.is_zero() {
                self.rest_end = None;
                self.rest_fim = true;
            }
        }
        Self::card(ui, |ui| {
            ui.label(RichText::new("Descanso entre séries").strong());
            match self.rest_end.map(|e| e.saturating_duration_since(Instant::now())) {
                Some(r) => {
                    let s = r.as_secs() + 1;
                    ui.label(RichText::new(format!("{}:{:02}", s / 60, s % 60)).size(30.0).strong());
                    if ui.button("Cancelar").clicked() {
                        self.rest_end = None;
                    }
                }
                None => {
                    if self.rest_fim {
                        ui.label(RichText::new("Descanso terminado. Próxima série!").color(LARANJA).strong());
                    }
                    ui.horizontal_wrapped(|ui| {
                        for (s, t) in DESCANSOS {
                            if ui.button(t).clicked() {
                                self.rest_end = Some(Instant::now() + Duration::from_secs(s));
                                self.rest_fim = false;
                            }
                        }
                    });
                }
            }
            let dica = match treino::descanso(&self.state) {
                Some((o, t)) => format!("Para {}, costuma-se descansar {t}.", o.to_lowercase()),
                None => "Toque no tempo para começar. A tela avisa quando acabar.".into(),
            };
            ui.label(RichText::new(dica).weak());
        });

        self.plano_config(ui);
        self.treino_livre(ui, today);
    }

    fn plano_config(&mut self, ui: &mut egui::Ui) {
        treino::aplicar_modo(&mut self.state);
        let g = treino::academia(&self.state);
        let nv = treino::iniciante(&self.state);
        ui.add_space(8.0);
        ui.heading(if g { "Plano de academia" } else { "Plano de calistenia" });
        ui.label(RichText::new("3 treinos por semana, com descanso entre eles. Aquecimento de 5 a 10 min.").weak());

        // modo e nível
        let mut perfil: Option<(&str, &str)> = None;
        Self::card(ui, |ui| {
            ui.label(RichText::new("Como você vai treinar?").strong());
            ui.horizontal(|ui| {
                if ui.selectable_label(!g, "Calistenia em casa").clicked() {
                    perfil = Some(("modo", "Calistenia em casa"));
                }
                if ui.selectable_label(g, "Academia").clicked() {
                    perfil = Some(("modo", "Academia"));
                }
            });
            ui.horizontal(|ui| {
                if ui.selectable_label(nv, "Iniciante").clicked() {
                    perfil = Some(("niv", "Iniciante"));
                }
                if ui.selectable_label(!nv, "Intermediário").clicked() {
                    perfil = Some(("niv", "Intermediário"));
                }
            });
            ui.label(RichText::new(if g { "Máquinas, cabos e pesos livres. Sem tempo ou sem academia por perto? Troque para calistenia em casa." } else { "Sem equipamento: mochila, cadeira, mesa firme e sofá. Com acesso a academia, troque para o plano de academia." }).weak());
            if nv {
                ui.label(format!("Modo iniciante: {} Fique de 3 a 4 semanas na Fase 1, com esforço leve, antes de subir.", if g { "use máquinas com carga leve, 2 séries por exercício e peça ao instrutor para conferir a postura." } else { "faça flexão com as mãos na mesa ou com os joelhos no chão, remada com os joelhos dobrados e agachamento sentando e levantando da cadeira." }));
            }
        });
        if let Some((k, v)) = perfil {
            treino::definir_perfil(&mut self.state, k, v);
            treino::aplicar_modo(&mut self.state);
            self.save();
        }

        // objetivo
        let mut novo_obj: Option<&str> = None;
        Self::card(ui, |ui| {
            let atual = treino::objetivo(&self.state);
            ui.label(RichText::new("Seu objetivo").strong());
            egui::ComboBox::from_id_salt("tr_obj").selected_text(atual.as_ref().map(|a| a.0.clone()).unwrap_or_else(|| "Escolha um objetivo".into())).show_ui(ui, |ui| {
                for (o, _) in pomar_core::dados::OBJETIVOS {
                    if ui.selectable_label(atual.as_ref().map(|a| a.0.as_str()) == Some(*o), *o).clicked() {
                        novo_obj = Some(o);
                    }
                }
            });
            if let Some((_, t)) = atual {
                ui.label(t);
            }
        });
        if let Some(o) = novo_obj {
            treino::definir_perfil(&mut self.state, "obj", o);
            self.save();
        }

        // semana e fase
        let w = self.state.plan.w;
        let feitos = treino::feitos_na_semana(&self.state, w);
        let (fase, orient) = treino::fase(w);
        let mut nova_semana: Option<u8> = None;
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("tr_sem").selected_text(format!("Semana {}", w as i64)).show_ui(ui, |ui| {
                    for i in 1..=8u8 {
                        if ui.selectable_label(w as u8 == i, format!("Semana {i}")).clicked() {
                            nova_semana = Some(i);
                        }
                    }
                });
                ui.label(RichText::new(format!("{feitos} {} nesta semana", if feitos == 1 { "exercício feito" } else { "exercícios feitos" })).weak());
            });
            ui.label(RichText::new(fase).strong());
            ui.label(orient);
        });
        if let Some(i) = nova_semana {
            treino::escolher_semana(&mut self.state, i);
            self.save();
        }
    }

    fn plano_treino(&mut self, ui: &mut egui::Ui, today: &str) {
        let hoje_sem = dates::weekday(dates::parse(today).unwrap_or(0));
        treino::aplicar_modo(&mut self.state);
        let w = self.state.plan.w;

        // dia do treino
        let dias = treino::dias_plano(&self.state);
        let d = treino::dia_atual(&self.state, hoje_sem);
        let mut novo_dia: Option<u8> = None;
        let mut marcar: Option<String> = None;
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                for (i, dia) in dias.iter().enumerate() {
                    if ui.selectable_label(d == i, dia.nome).clicked() {
                        novo_dia = Some(i as u8);
                    }
                }
            });
            ui.label(RichText::new(match treino::dia_de_treino(hoje_sem) {
                Some(i) => format!("Hoje é dia de {}.", dias[i].nome),
                None => "Hoje é dia de descanso, caminhada ou core.".into(),
            }).weak());
            for (i, (nome, series)) in dias[d].ex.iter().enumerate() {
                let k = treino::chave_dia(w, d, i);
                let mut f = treino::feito(&self.state, &k);
                if ui.checkbox(&mut f, format!("{nome}")).changed() {
                    marcar = Some(k);
                }
                ui.label(RichText::new(*series).weak().small());
            }
        });
        Self::card(ui, |ui| {
            ui.label(RichText::new("Core · 2 a 3x por semana").strong());
            for (i, (nome, series)) in treino::core(&self.state).iter().enumerate() {
                let k = treino::chave_core(w, i);
                let mut f = treino::feito(&self.state, &k);
                if ui.checkbox(&mut f, *nome).changed() {
                    marcar = Some(k);
                }
                ui.label(RichText::new(*series).weak().small());
            }
        });
        if let Some(i) = novo_dia {
            treino::escolher_dia(&mut self.state, i);
            self.save();
        }
        if let Some(k) = marcar {
            treino::alternar(&mut self.state, &k);
            self.save();
        }

        // acompanhamento
        let mut nota: Option<(String, u8, String)> = None;
        Self::card(ui, |ui| {
            ui.label(RichText::new("Acompanhamento (repetições)").strong());
            ui.label(RichText::new("Anote o seu recorde em cada exercício, semana a semana. Na calistenia, as repetições da sua melhor série; na academia, a carga em kg. Ver os números subirem mostra que você está evoluindo.").weak());
            egui::ScrollArea::horizontal().id_salt("tr_acomp").show(ui, |ui| {
                egui::Grid::new("tr_grade").num_columns(9).spacing([4.0, 4.0]).show(ui, |ui| {
                    ui.label("");
                    for i in 1..=8 {
                        ui.label(RichText::new(format!("S{i}")).weak());
                    }
                    ui.end_row();
                    for ex in treino::acompanhamento(&self.state) {
                        ui.label(*ex);
                        for i in 1..=8u8 {
                            let atual = self.state.plan.tr.get(*ex).and_then(|m| m.get(&i.to_string())).cloned().unwrap_or_default();
                            let mut t = atual.clone();
                            if ui.add(egui::TextEdit::singleline(&mut t).desired_width(38.0)).changed() && t != atual {
                                nota = Some((ex.to_string(), i, t));
                            }
                        }
                        ui.end_row();
                    }
                });
            });
            ui.label(RichText::new("Passou do topo da faixa em todas as séries? Torne o exercício mais difícil.").weak());
        });
        if let Some((e, i, t)) = nota {
            treino::anotar(&mut self.state, &e, i, &t);
            self.save();
        }

        Self::card(ui, |ui| {
            ui.label(RichText::new("Cadeia de evolução").strong());
            for c in treino::cadeia(&self.state) {
                ui.label(format!("• {}", c.replace('→', ">")));
            }
        });
        Self::card(ui, |ui| {
            ui.label(RichText::new("Sinais de alerta").strong());
            ui.label("Dor muscular leve 1 a 2 dias depois é normal. Dor aguda ou na articulação: pare e reduza; se durar mais de uma semana, procure um fisioterapeuta ou médico do esporte. Com lesão antiga ou muito tempo parado, faça uma avaliação profissional antes.");
        });
    }

    fn treino_livre(&mut self, ui: &mut egui::Ui, today: &str) {
        ui.add_space(8.0);
        ui.heading("Treino livre");
        Self::card(ui, |ui| {
            ui.label(RichText::new("Registrar").strong());
            ui.add(egui::TextEdit::singleline(&mut self.tl_nome).hint_text("Ex.: Corrida, Musculação").desired_width(f32::INFINITY));
            ui.add(egui::TextEdit::singleline(&mut self.tl_min).hint_text("Minutos").desired_width(120.0));
            if botao_principal(ui, "Salvar treino") {
                let m = self.tl_min.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                if treino::registrar(&mut self.state, &self.tl_nome, m, today) {
                    self.tl_nome.clear();
                    self.tl_min.clear();
                    self.save();
                }
            }
        });
        let mut apagar: Option<usize> = None;
        Self::card(ui, |ui| {
            ui.label(RichText::new("Histórico").strong());
            if self.state.work.is_empty() {
                ui.label(RichText::new("Nada registrado.").weak());
            }
            for (i, w) in self.state.work.iter().take(15).enumerate() {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(&w.n);
                        ui.label(RichText::new(format!("{} · {} min", w.d, w.m.round() as i64)).weak().small());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let a = self.tl_del == Some(i);
                        if ui.small_button(if a { "Confirmar?" } else { "Apagar" }).clicked() {
                            if a { apagar = Some(i) } else { self.tl_del = Some(i) }
                        }
                    });
                });
            }
        });
        if let Some(i) = apagar {
            treino::apagar_treino(&mut self.state, i);
            self.tl_del = None;
            self.save();
        }
    }

    /// Tempo até a próxima atualização da tela enquanto o descanso está rodando.
    pub(crate) fn precisa_repintar(&self) -> bool {
        self.rest_end.is_some()
    }
}
