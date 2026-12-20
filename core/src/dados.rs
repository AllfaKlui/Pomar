// Tabelas de treino e sugestões da Casa (conteúdo do app).
pub type Ex = (&'static str, &'static str);
pub struct Dia {
    pub nome: &'static str,
    pub ex: &'static [Ex],
}

pub const ROOMS: &[&str] = &["Cozinha", "Banheiro", "Quarto", "Sala", "Lavanderia", "Área externa", "Geral"];
pub const EVERY: &[(i64, &str)] = &[(1, "Todo dia"), (2, "A cada 2 dias"), (3, "A cada 3 dias"), (7, "Toda semana"), (14, "A cada 2 semanas"), (30, "Todo mês"), (60, "A cada 2 meses"), (90, "A cada 3 meses"), (180, "A cada 6 meses")];
pub const CASA_SUG: &[(&str, &str, i64)] = &[("Lavar a louça", "Cozinha", 1),
    ("Tirar o lixo", "Cozinha", 2),
    ("Limpar fogão e bancadas", "Cozinha", 7),
    ("Passar pano na cozinha", "Cozinha", 7),
    ("Limpar a geladeira", "Cozinha", 30),
    ("Limpar o ralo e a caixa de gordura", "Cozinha", 30),
    ("Lavar o banheiro", "Banheiro", 7),
    ("Lavar o box e o espelho", "Banheiro", 7),
    ("Trocar as toalhas", "Banheiro", 7),
    ("Arrumar a cama", "Quarto", 1),
    ("Trocar a roupa de cama", "Quarto", 14),
    ("Varrer a casa", "Sala", 3),
    ("Passar pano na casa", "Sala", 7),
    ("Tirar o pó dos móveis", "Sala", 7),
    ("Lavar roupa", "Lavanderia", 3),
    ("Limpar a área externa", "Área externa", 14)];
pub const CAL0: &[Dia] = &[Dia { nome: "Empurra", ex: &[("Flexão normal", "4 x 8-12"), ("Flexão diamante", "3 x 6-10"), ("Flexão declinada ou pike", "3 x 6-10"), ("Tríceps no banco", "3 x 8-12"), ("Elevação lateral com mochila", "3 x 12-15"), ("Flexão de punho + rosca inversa", "2 x 15-20")] },
    Dia { nome: "Puxa", ex: &[("Remada invertida na mesa", "4 x 6-10"), ("Remada unilateral com mochila", "3 x 10-12 por lado"), ("Superman com pausa de 3s", "3 x 10-12"), ("Rosca direta com mochila", "3 x 10-12"), ("Pescoço isométrico", "1-2 x 5-10s por direção")] },
    Dia { nome: "Perna", ex: &[("Agachamento búlgaro", "3 x 8-12 por perna"), ("Agachamento com mochila", "3 x 12-15"), ("Stiff com uma perna", "3 x 10 por perna"), ("Ponte de glúteo ou hip thrust", "3 x 12-15"), ("Flexora com toalha", "3 x 8-12"), ("Panturrilha em pé, uma perna", "3 x 15-20")] }];
pub const GYM: &[Dia] = &[Dia { nome: "Empurra", ex: &[("Supino reto com barra ou halteres", "4 x 8-12"), ("Supino inclinado com halteres", "3 x 8-12"), ("Desenvolvimento de ombros (máquina ou halteres)", "3 x 8-12"), ("Elevação lateral com halteres", "3 x 12-15"), ("Tríceps na polia com corda", "3 x 10-12"), ("Tríceps testa ou francês", "3 x 8-12")] },
    Dia { nome: "Puxa", ex: &[("Puxada na frente (pulley)", "4 x 8-12"), ("Remada sentada no cabo ou máquina", "3 x 8-12"), ("Remada curvada com halteres", "3 x 10-12"), ("Face pull na polia", "3 x 12-15"), ("Rosca direta com barra ou halteres", "3 x 10-12"), ("Rosca martelo", "3 x 10-12")] },
    Dia { nome: "Perna", ex: &[("Leg press ou agachamento livre", "4 x 8-12"), ("Agachamento búlgaro com halteres", "3 x 8-12 por perna"), ("Mesa flexora", "3 x 10-12"), ("Cadeira extensora", "3 x 10-12"), ("Stiff com halteres", "3 x 8-12"), ("Panturrilha em pé", "3 x 12-20")] }];
pub const CORE0: &[Ex] = &[("Prancha", "3 x 30-45s"), ("Elevação de perna", "3 x 10-15"), ("Dead bug", "3 x 10"), ("Torção russa", "2 x 20")];
pub const CORE_G: &[Ex] = &[("Prancha", "3 x 30-45s"), ("Elevação de pernas no banco ou na barra", "3 x 10-15"), ("Abdominal na polia", "3 x 12-15"), ("Dead bug", "3 x 10")];
pub const TRK0: &[&str] = &["Flexão normal", "Remada invertida", "Agachamento búlgaro", "Prancha (s)"];
pub const TRK_G: &[&str] = &["Supino reto (kg)", "Puxada (kg)", "Leg press ou agachamento (kg)", "Prancha (s)"];
pub const CHAIN0: &[&str] = &["Flexão normal → declinada → com uma mão elevada", "Agachamento → búlgaro → pistol assistido", "Mochila: vá acrescentando livros ou garrafas", "Dupla progressão: 3 x 8 → 3 x 12; depois torne mais difícil e volte para 8"];
pub const CHAIN_G: &[&str] = &["Quando passar do topo da faixa em todas as séries, aumente a carga de 2 a 5%", "Dupla progressão: 3 x 8 → 3 x 12; depois aumente a carga e volte para 8", "Comece por máquinas e cabos e avance para pesos livres", "Peça ao instrutor para conferir sua postura na primeira semana"];
pub const OBJETIVOS: &[(&str, &str)] = &[("Massa muscular", "Dupla progressão: faça 3 x 8 e, ao chegar em 3 x 12, torne o exercício mais difícil e volte para 8. Descida lenta de 3 a 4 s, 1 a 2 repetições de reserva, proteína e sono de qualidade."), ("Força", "Use variações mais difíceis e mochila com peso, segure 2 a 3 s na posição mais difícil e descanse 2 a 3 min nos exercícios principais, com 4 a 8 repetições bem feitas."), ("Queima de gordura", "A gordura sai sobretudo pela alimentação em déficit moderado; o treino ajuda a manter a massa. Use supersets, caminhadas de 6 a 10 mil passos e, só a partir da semana 5, o circuito 1 a 2x por semana (30 s de esforço, 30 s de descanso, 8 a 10 rodadas).")];
pub const DESCANSO_OBJ: &[(&str, &str)] = &[("Massa muscular", "60 a 90 s"), ("Força", "2 a 3 min"), ("Queima de gordura", "30 a 45 s")];
