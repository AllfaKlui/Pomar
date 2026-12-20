use pomar_core::{dates, nba, store, State};

#[test]
fn datas() {
    assert_eq!(dates::parse("1970-01-01"), Some(0));
    assert_eq!(dates::fmt(0), "1970-01-01");
    assert_eq!(dates::parse("2026-02-30"), None);
    assert_eq!(dates::parse("2024-02-29"), Some(dates::parse("2024-02-28").unwrap() + 1));
    assert_eq!(dates::parse("2026-13-01"), None);
    assert_eq!(dates::parse("26-1-1"), None);
    assert_eq!(dates::weekday(dates::parse("2026-12-17").unwrap()), 4); // quinta-feira
    assert_eq!(dates::weekday(dates::parse("2026-12-20").unwrap()), 0); // domingo
    assert_eq!(dates::add("2026-12-31", 1).unwrap(), "2027-01-01");
    assert_eq!(dates::month_days("2024-02-10"), Some(29));
    assert_eq!(dates::month_days("2026-12-01"), Some(31));
    // ida e volta por 150 anos
    for n in (-20000..40000).step_by(37) {
        assert_eq!(dates::parse(&dates::fmt(n)), Some(n));
    }
}

#[test]
fn backup_aceita_formatos_antigos_e_recusa_lixo() {
    let hoje = "2026-12-17";
    let env = r#"{"app":"FORJA","schema":5,"data":{"habits":[{"id":"a","name":"Beber água","done":{}}]}}"#;
    assert_eq!(store::parse_backup(env, hoje).unwrap().habits[0].name, "Beber água");
    let puro = r#"{"habits":[{"id":"a","name":"X","done":{}}]}"#;
    assert_eq!(store::parse_backup(puro, hoje).unwrap().habits.len(), 1);
    assert!(store::parse_backup("{quebrado", hoje).is_err());
    assert!(store::parse_backup(r#"{"nada":1}"#, hoje).is_err());
}

#[test]
fn ida_e_volta_do_arquivo() {
    let dir = std::env::temp_dir().join(format!("pomar-teste-{}", std::process::id()));
    let f = dir.join("dados.json");
    let novo = store::load(&f, "2026-12-17").unwrap(); // arquivo ausente = estado novo, com os hábitos iniciais
    assert_eq!(novo.habits.len(), 6);
    assert_eq!(novo.ob, 0);
    let mut s = State::default();
    s.water.insert("2026-12-17".into(), 500.0);
    s.prof.insert("obj".into(), "Força".into());
    store::save(&f, &s).unwrap();
    assert!(!f.with_extension("tmp").exists());
    assert_eq!(store::load(&f, "2026-12-17").unwrap(), s);
    std::fs::write(&f, "{corrompido").unwrap();
    assert!(store::load(&f, "2026-12-17").is_err()); // corrompido vira erro, não estado vazio
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn sugestoes() {
    let hoje = "2026-12-17";
    let mut s = State::default();
    s.habits.push(pomar_core::Habit { id: "a".into(), name: "Ler".into(), ..Default::default() });
    fn ids(s: &State, h: u32) -> Vec<&'static str> {
        nba::suggestions(s, "2026-12-17", h, &[]).iter().map(|x| x.id).collect()
    }
    assert!(!ids(&s, 10).contains(&"hab"), "hábitos pendentes só à noite");
    assert!(ids(&s, 19).contains(&"hab"));
    assert!(ids(&s, 16).contains(&"agua"));
    assert_eq!(ids(&s, 19)[0], "hab"); // prioridade maior primeiro
    assert!(!nba::suggestions(&s, hoje, 19, &["hab"]).iter().any(|x| x.id == "hab"), "agora não");
    s.habits[0].done.insert(hoje.into(), true);
    assert!(!ids(&s, 19).contains(&"hab"));
}
