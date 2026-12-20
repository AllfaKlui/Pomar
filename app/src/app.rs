use crate::paths;
use eframe::egui::{self, Color32, RichText};
use pomar_core::{dates, nba, stats, store, Entry, State};

pub(crate) const LARANJA: Color32 = Color32::from_rgb(0xe8, 0x59, 0x0c);

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Hoje,
    Treino,
    Casa,
    Dinheiro,
    Perfil,
}

pub struct PomarApp {
    pub(crate) state: State,
    file: std::path::PathBuf,
    load_error: Option<String>,
    tab: Tab,
    month: String,
    snoozed: Vec<&'static str>,
    // formulário de lançamento
    f_desc: String,
    f_valor: String,
    f_saida: bool,
    f_cat: usize,
    f_cartao: bool,
    // backup
    bk_path: String,
    bk_msg: String,
    bk_pending: Option<State>,
    del_armed: Option<String>,
    sono: String,
    // Casa
    pub(crate) cs_nome: String,
    pub(crate) cs_room: usize,
    pub(crate) cs_every: usize,
    pub(crate) cs_ini: usize,
    pub(crate) cs_filtro: String,
    pub(crate) casa_del: Option<String>,
    // Treino
    pub(crate) rest_end: Option<std::time::Instant>,
    pub(crate) rest_fim: bool,
    pub(crate) tl_nome: String,
    pub(crate) tl_min: String,
    pub(crate) tl_del: Option<usize>,
}

fn local_today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}
fn local_hour() -> u32 {
    use chrono::Timelike;
    chrono::Local::now().hour()
}
pub(crate) fn new_id() -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static C: AtomicU32 = AtomicU32::new(0);
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    format!("{:x}{:x}", ms, C.fetch_add(1, Ordering::Relaxed))
}
fn brl(v: f64) -> String {
    let neg = v < 0.0;
    let c = (v.abs() * 100.0).round() as u64;
    let (i, d) = (c / 100, c % 100);
    let s = i.to_string();
    let mut out = String::new();
    for (n, ch) in s.chars().enumerate() {
        if n > 0 && (s.len() - n) % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    format!("{}R$ {},{:02}", if neg { "-" } else { "" }, out, d)
}
/// "1.234,56" ou "1234.56" -> 1234.56
fn parse_valor(t: &str) -> Option<f64> {
    let t = t.trim().replace("R$", "").replace(' ', "");
    let t = if t.contains(',') { t.replace('.', "").replace(',', ".") } else { t };
    t.parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0 && *v < 1e9)
}

const CATS: [(&str, &str); 5] = [("", "Sem categoria"), ("E", "Essencial"), ("L", "Lazer"), ("X", "Extra"), ("G", "Guardado")];

impl PomarApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut v = egui::Visuals::light();
        v.selection.bg_fill = LARANJA;
        v.selection.stroke = egui::Stroke::new(1.0, Color32::WHITE); // texto claro sobre o laranja
        v.hyperlink_color = LARANJA;
        cc.egui_ctx.set_visuals(v);
        cc.egui_ctx.all_styles_mut(|s| {
            s.spacing.item_spacing = egui::vec2(8.0, 8.0);
            s.spacing.button_padding = egui::vec2(10.0, 6.0);
            for (_, f) in s.text_styles.iter_mut() {
                f.size *= 1.12;
            }
        });
        let file = paths::data_file();
        let today = local_today();
        let (state, load_error) = match store::load(&file, &today) {
            Ok(s) => (s, None),
            Err(e) => (State::default(), Some(format!("Não consegui abrir {}: {e}. Seus dados NÃO foram apagados e nada será salvo até você resolver isso.", file.display()))),
        };
        PomarApp {
            state,
            file,
            load_error,
            tab: match std::env::var("POMAR_TAB").as_deref() { Ok("treino") => Tab::Treino, Ok("casa") => Tab::Casa, Ok("dinheiro") => Tab::Dinheiro, Ok("perfil") => Tab::Perfil, _ => Tab::Hoje }, // POMAR_TAB: só para capturas de tela e testes
            month: today[..7].to_string(),
            snoozed: vec![],
            f_desc: String::new(),
            f_valor: String::new(),
            f_saida: true,
            f_cat: 0,
            f_cartao: false,
            bk_path: paths::home_dir().join(format!("pomar-backup-{today}.json")).display().to_string(),
            bk_msg: String::new(),
            bk_pending: None,
            del_armed: None,
            sono: String::new(),
            cs_nome: String::new(),
            cs_room: 0,
            cs_every: 3,
            cs_ini: 0,
            cs_filtro: "Todos".into(),
            casa_del: None,
            rest_end: None,
            rest_fim: false,
            tl_nome: String::new(),
            tl_min: String::new(),
            tl_del: None,
        }
    }

    pub(crate) fn ir_para_casa(&mut self) {
        self.tab = Tab::Casa;
    }

    pub(crate) fn save(&mut self) {
        if self.load_error.is_some() {
            return; // nunca sobrescreve um arquivo que não conseguimos ler
        }
        if let Err(e) = store::save(&self.file, &self.state) {
            self.bk_msg = format!("Não foi possível salvar: {e}");
        }
    }

    pub(crate) fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        egui::Frame::group(ui.style()).inner_margin(12.0).corner_radius(12.0).show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        }).inner
    }

    /// Em janela larga, duas colunas lado a lado; em janela estreita, uma embaixo da outra.
    pub(crate) fn duas(&mut self, ui: &mut egui::Ui, esq: impl FnOnce(&mut Self, &mut egui::Ui), dir: impl FnOnce(&mut Self, &mut egui::Ui)) {
        if ui.available_width() >= 760.0 {
            ui.columns(2, |c| {
                // `vertical` desfaz o alinhamento "esticado" das colunas (botões não ocupam a largura toda)
                c[0].vertical(|ui| esq(self, ui));
                c[1].vertical(|ui| dir(self, ui));
            });
        } else {
            esq(self, ui);
            dir(self, ui);
        }
    }

    fn hoje(&mut self, ui: &mut egui::Ui, today: &str, hour: u32) {
        let n = dates::parse(today).unwrap_or(0);
        const SEM: [&str; 7] = ["domingo", "segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado"];
        let (y, m, d) = dates::civil_from_days(n);
        ui.heading("Hoje");
        ui.label(RichText::new(format!("{}, {d:02}/{m:02}/{y}", SEM[dates::weekday(n) as usize])).weak());

        let t = today.to_string();
        self.duas(ui, |s, ui| s.hoje_esq(ui, &t, hour), |s, ui| s.hoje_dir(ui, &t));
    }

    fn hoje_esq(&mut self, ui: &mut egui::Ui, today: &str, hour: u32) {
        // próxima melhor ação
        let sug = nba::suggestions(&self.state, today, hour, &self.snoozed);
        Self::card(ui, |ui| {
            ui.label(RichText::new("Próxima melhor ação").strong().color(LARANJA));
            match sug.first() {
                Some(s) => {
                    ui.label(RichText::new(&s.title).size(18.0).strong());
                    ui.label(RichText::new(&s.detail).weak());
                    if ui.button("Agora não").clicked() {
                        self.snoozed.push(s.id);
                    }
                }
                None => {
                    ui.label("Tudo em dia por agora.");
                }
            }
        });

        // hábitos
        let ids: Vec<(String, String, bool, u32)> = stats::due_on(&self.state, today)
            .iter()
            .map(|h| (h.id.clone(), h.name.clone(), *h.done.get(today).unwrap_or(&false), stats::habit_streak(h, today)))
            .collect();
        let mut toggled: Option<String> = None;
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Hábitos").strong());
                ui.label(RichText::new(format!("{}% · sequência {}", stats::pct(&self.state, today), stats::streak(&self.state, today))).weak());
            });
            if ids.is_empty() {
                ui.label(RichText::new("Nenhum hábito programado para hoje.").weak());
            }
            for (id, name, done, st) in &ids {
                let mut c = *done;
                let t = if *st > 1 { format!("{name}   (seq. {st})") } else { name.clone() };
                if ui.checkbox(&mut c, t).changed() {
                    toggled = Some(id.clone());
                }
            }
        });
        if let Some(id) = toggled {
            if let Some(h) = self.state.habits.iter_mut().find(|h| h.id == id) {
                let v = !*h.done.get(today).unwrap_or(&false);
                h.done.insert(today.to_string(), v);
            }
            self.save();
        }

        self.casa_no_hoje(ui, today);
    }

    fn hoje_dir(&mut self, ui: &mut egui::Ui, today: &str) {
        // água
        let ml = *self.state.water.get(today).unwrap_or(&0.0);
        let meta = self.state.goal_ml;
        let mut add = 0.0;
        Self::card(ui, |ui| {
            ui.label(RichText::new("Água").strong());
            ui.add(egui::ProgressBar::new((ml / meta).clamp(0.0, 1.0) as f32).fill(LARANJA).text(format!("{ml:.0} / {meta:.0} ml")));
            ui.horizontal(|ui| {
                for (t, v) in [("+250", 250.0), ("+500", 500.0), ("-250", -250.0)] {
                    if ui.button(t).clicked() {
                        add = v;
                    }
                }
            });
        });
        if add != 0.0 {
            self.state.water.insert(today.to_string(), (ml + add).max(0.0));
            self.save();
        }

        // humor e sono
        let mood = *self.state.mood.get(today).unwrap_or(&0.0) as i32;
        let mut set_mood = 0;
        Self::card(ui, |ui| {
            ui.label(RichText::new("Humor de hoje").strong());
            ui.horizontal_wrapped(|ui| {
                for (i, e) in ["1 Péssimo", "2 Ruim", "3 Normal", "4 Bom", "5 Ótimo"].iter().enumerate() {
                    let sel = mood == i as i32 + 1;
                    if ui.selectable_label(sel, *e).clicked() {
                        set_mood = i as i32 + 1;
                    }
                }
            });
        });
        if set_mood != 0 {
            self.state.mood.insert(today.to_string(), set_mood as f64);
            self.save();
        }
        Self::card(ui, |ui| {
            ui.label(RichText::new("Sono").strong());
            ui.horizontal(|ui| {
                let atual = self.state.sleep.get(today).copied().unwrap_or(0.0);
                ui.add(egui::TextEdit::singleline(&mut self.sono).hint_text(if atual > 0.0 { format!("{atual} h") } else { "Horas dormidas".into() }).desired_width(120.0));
                if ui.button("Salvar").clicked() {
                    if let Ok(h) = self.sono.trim().replace(',', ".").parse::<f64>() {
                        if h > 0.0 && h <= 24.0 {
                            self.state.sleep.insert(today.to_string(), h);
                            self.sono.clear();
                            self.save();
                        }
                    }
                }
            });
        });
    }

    fn dinheiro(&mut self, ui: &mut egui::Ui, today: &str) {
        ui.heading("Finanças");
        ui.horizontal(|ui| {
            let (y, m) = (self.month[..4].parse::<i64>().unwrap_or(2026), self.month[5..7].parse::<i64>().unwrap_or(1));
            let mut shift = 0;
            if ui.button("<").clicked() {
                shift = -1;
            }
            ui.label(RichText::new(format!("{m:02}/{y}")).strong());
            if ui.button(">").clicked() {
                shift = 1;
            }
            if shift != 0 {
                let t = y * 12 + (m - 1) + shift;
                self.month = format!("{:04}-{:02}", t.div_euclid(12), t.rem_euclid(12) + 1);
            }
        });
        let t = today.to_string();
        self.duas(ui, |s, ui| s.dinheiro_esq(ui, &t), |s, ui| s.dinheiro_dir(ui));
    }

    fn dinheiro_esq(&mut self, ui: &mut egui::Ui, today: &str) {
        let month = self.month.clone();
        let bal = stats::month_balance(&self.state, &month);
        let kk = stats::kakebo(&self.state, &month);
        Self::card(ui, |ui| {
            ui.label(RichText::new(brl(bal)).size(26.0).strong().color(if bal < 0.0 { Color32::from_rgb(0xc0, 0x39, 0x2b) } else { Color32::from_rgb(0x2e, 0x7d, 0x32) }));
            ui.label(RichText::new(format!("Entradas {} · Gastos {} · Guardado {}", brl(kk.entradas), brl(kk.gasto_total), brl(kk.guardado))).weak());
        });

        Self::card(ui, |ui| {
            ui.label(RichText::new("Novo lançamento").strong());
            ui.add(egui::TextEdit::singleline(&mut self.f_desc).hint_text("Descrição").desired_width(f32::INFINITY));
            ui.add(egui::TextEdit::singleline(&mut self.f_valor).hint_text("Valor (ex.: 49,90)").desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.f_saida, true, "Gasto");
                ui.selectable_value(&mut self.f_saida, false, "Ganho");
            });
            if self.f_saida {
                egui::ComboBox::from_label("Categoria").selected_text(CATS[self.f_cat].1).show_ui(ui, |ui| {
                    for (i, (_, n)) in CATS.iter().enumerate() {
                        ui.selectable_value(&mut self.f_cat, i, *n);
                    }
                });
                ui.checkbox(&mut self.f_cartao, "No cartão de crédito");
            }
            if ui.add(egui::Button::new(RichText::new("Adicionar").color(Color32::WHITE)).fill(LARANJA)).clicked() {
                if let Some(v) = parse_valor(&self.f_valor) {
                    let d = if today.starts_with(&month) { today.to_string() } else { format!("{month}-01") };
                    self.state.fin.push(Entry {
                        id: new_id(),
                        d,
                        n: self.f_desc.trim().chars().take(120).collect(),
                        v,
                        t: if self.f_saida { "s" } else { "e" }.into(),
                        k: if self.f_saida { CATS[self.f_cat].0.into() } else { String::new() },
                        f: if self.f_saida && self.f_cartao { "c".into() } else { String::new() },
                        rid: String::new(),
                    });
                    self.f_desc.clear();
                    self.f_valor.clear();
                    self.save();
                }
            }
        });

    }

    fn dinheiro_dir(&mut self, ui: &mut egui::Ui) {
        let month = self.month.clone();
        let mut del: Option<String> = None;
        Self::card(ui, |ui| {
            let mut list: Vec<&Entry> = self.state.fin.iter().filter(|x| x.d.starts_with(&month)).collect();
            list.sort_by(|a, b| b.d.cmp(&a.d));
            if list.is_empty() {
                ui.label(RichText::new("Nada lançado neste mês.").weak());
            }
            for e in list.iter().take(200) {
                ui.horizontal(|ui| {
                    let dd = &e.d[8..10];
                    ui.label(RichText::new(dd).weak());
                    ui.label(if e.n.is_empty() { "(sem descrição)" } else { &e.n });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let armed = self.del_armed.as_deref() == Some(e.id.as_str());
                        if ui.small_button(if armed { "Confirmar?" } else { "Apagar" }).clicked() {
                            if armed { del = Some(e.id.clone()) } else { self.del_armed = Some(e.id.clone()) }
                        }
                        let cor = if e.t == "e" { Color32::from_rgb(0x2e, 0x7d, 0x32) } else { Color32::from_rgb(0x44, 0x44, 0x44) };
                        ui.label(RichText::new(format!("{}{}", if e.t == "e" { "+" } else { "-" }, brl(e.v))).color(cor));
                    });
                });
            }
        });
        if let Some(id) = del {
            self.state.fin.retain(|e| e.id != id);
            self.del_armed = None;
            self.save();
        }
    }

    fn perfil(&mut self, ui: &mut egui::Ui, today: &str) {
        ui.heading("Perfil e dados");
        Self::card(ui, |ui| {
            ui.label(RichText::new("Seus dados").strong());
            ui.label(RichText::new(format!("Ficam só neste computador, em:\n{}", self.file.display())).weak());
        });
        Self::card(ui, |ui| {
            ui.label(RichText::new("Backup").strong());
            ui.label(RichText::new("Guarda uma cópia dos seus dados em um arquivo. Para restaurar, digite o caminho do arquivo, leia e confirme em Restaurar.").weak());
            ui.add(egui::TextEdit::singleline(&mut self.bk_path).desired_width(f32::INFINITY));
            ui.horizontal(|ui| {
                if ui.button("Salvar backup").clicked() {
                    let txt = store::to_backup(&self.state, today);
                    self.bk_msg = match std::fs::write(&self.bk_path, txt) {
                        Ok(_) => format!("Backup salvo em {}", self.bk_path),
                        Err(e) => format!("Não foi possível salvar: {e}"),
                    };
                }
                if ui.button("Ler backup").clicked() {
                    self.bk_pending = None;
                    self.bk_msg = match std::fs::metadata(&self.bk_path) {
                        Ok(m) if m.len() > 50_000_000 => "Arquivo grande demais para ser um backup.".into(),
                        Ok(_) => match std::fs::read_to_string(&self.bk_path).map_err(|e| e.to_string()).and_then(|t| store::parse_backup(&t, today)) {
                            Ok(s) => {
                                let m = format!("Backup lido: {} hábitos, {} lançamentos. Confira e toque em “Restaurar”.", s.habits.len(), s.fin.len());
                                self.bk_pending = Some(s);
                                m
                            }
                            Err(e) => e,
                        },
                        Err(e) => format!("Não encontrei o arquivo: {e}"),
                    };
                }
            });
            if self.bk_pending.is_some() && ui.add(egui::Button::new(RichText::new("Restaurar (substitui os dados atuais)").color(Color32::WHITE)).fill(Color32::from_rgb(0xc0, 0x39, 0x2b))).clicked() {
                if let Some(s) = self.bk_pending.take() {
                    // guarda uma cópia dos dados atuais antes de substituir
                    let _ = std::fs::copy(&self.file, self.file.with_extension("antes-da-restauracao.json"));
                    self.state = s;
                    self.load_error = None;
                    self.save();
                    self.bk_msg = "Backup restaurado. Uma cópia dos dados anteriores ficou ao lado do arquivo de dados.".into();
                }
            }
            if !self.bk_msg.is_empty() {
                ui.label(&self.bk_msg);
            }
        });
        Self::card(ui, |ui| {
            ui.label(RichText::new("Pomar para desktop").strong());
            ui.label(RichText::new(format!("Versão {} · em desenvolvimento. Ainda vêm: Metas, Semana, Leitura, Bem-estar, Cartão e Investir.", env!("CARGO_PKG_VERSION"))).weak());
        });
    }
}

impl eframe::App for PomarApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let today = local_today();
        let hour = local_hour();
        if let Some(e) = &self.load_error {
            egui::Frame::new().fill(Color32::from_rgb(0xfd, 0xec, 0xea)).inner_margin(10.0).show(ui, |ui| {
                ui.colored_label(Color32::from_rgb(0xc0, 0x39, 0x2b), e);
            });
        }
        egui::Panel::left("menu").resizable(false).exact_size(176.0).show(ui, |ui| {
            ui.add_space(8.0);
            ui.label(RichText::new("Pomar").size(24.0).strong().color(LARANJA));
            ui.add_space(10.0);
            let w = ui.available_width();
            for (t, n) in [(Tab::Hoje, "Hoje"), (Tab::Treino, "Treino"), (Tab::Casa, "Casa"), (Tab::Dinheiro, "Dinheiro"), (Tab::Perfil, "Perfil")] {
                if ui.add_sized([w, 36.0], egui::Button::selectable(self.tab == t, RichText::new(n).size(16.0))).clicked() {
                    self.tab = t;
                }
            }
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                ui.add_space(6.0);
                ui.label(RichText::new(format!("versão {}", env!("CARGO_PKG_VERSION"))).weak().small());
            });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                // conteúdo com largura máxima, centralizado
                let avail = ui.available_width();
                let w = avail.min(1100.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(((avail - w) / 2.0).max(0.0));
                    ui.vertical(|ui| {
                        ui.set_width(w - 12.0);
                        match self.tab {
                            Tab::Hoje => self.hoje(ui, &today, hour),
                            Tab::Treino => self.treino_tab(ui, &today),
                            Tab::Casa => self.casa_tab(ui, &today),
                            Tab::Dinheiro => self.dinheiro(ui, &today),
                            Tab::Perfil => self.perfil(ui, &today),
                        }
                        ui.add_space(16.0);
                    });
                });
            });
        });
        // atualiza a cada 60 s para virar o dia e reavaliar as sugestões, sem gastar CPU o resto do tempo
        let espera = if self.precisa_repintar() { 250 } else { 60_000 };
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(espera));
    }
}
