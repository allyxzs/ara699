use ara699::catalogo::{
    agente, buscar, catalogo, estado_simulado, estatisticas, linguagem_do, linhas_demo,
    normalizar, porta_do, sondar, PRIMEIRO, ULTIMO,
};
use ara699::grafico::gerar_grafico;
use ara699::json::{escapar, extrair_numero, extrair_string};
use ara699::web::{pagina, rotear};

#[test]
fn catalogo_completo_600_a_698_sem_buraco() {
    let todos = catalogo();
    assert_eq!(todos.len(), 99);
    assert_eq!(todos.first().unwrap().numero, PRIMEIRO);
    assert_eq!(todos.last().unwrap().numero, ULTIMO);
    for (i, a) in todos.iter().enumerate() {
        assert_eq!(a.numero, 600 + i as u16);
        assert!(!a.nome.is_empty() && !a.funcao.is_empty());
        assert_eq!(a.porta, a.numero * 10);
    }
    assert_eq!(agente(697).unwrap().nome, "Ponte de Agentes");
    assert_eq!(agente(698).unwrap().nome, "Barramento de Eventos");
    assert!(agente(699).is_none());
    assert!(agente(500).is_none());
}

#[test]
fn rotacao_de_linguagens_e_portas() {
    assert_eq!(linguagem_do(600), "Go");
    assert_eq!(linguagem_do(601), "TypeScript");
    assert_eq!(linguagem_do(602), "Python");
    assert_eq!(linguagem_do(603), "Rust");
    assert_eq!(linguagem_do(697), "TypeScript");
    assert_eq!(linguagem_do(698), "Python");
    assert_eq!(porta_do(699), 6990);
}

#[test]
fn estatisticas_conferem() {
    let stats = estatisticas();
    assert_eq!(stats.total, 99);
    let soma: usize = stats.por_linguagem.iter().map(|(_, n)| n).sum();
    assert_eq!(soma, 99);
    // 600..=698: Go 25 (600,604,…,696), TS 25, Python 25, Rust 24
    assert_eq!(
        stats.por_linguagem,
        vec![("Go", 25), ("TypeScript", 25), ("Python", 25), ("Rust", 24)]
    );
    assert_eq!(stats.primeira_porta, 6000);
    assert_eq!(stats.ultima_porta, 6980);
}

#[test]
fn busca_sem_acento_por_nome_funcao_linguagem_e_numero() {
    assert_eq!(normalizar("Automação ÇÃÕ"), "automacao cao");
    assert!(buscar("ponte de agentes").iter().any(|a| a.numero == 697));
    assert!(buscar("BARRAMENTO").iter().any(|a| a.numero == 698));
    assert!(buscar("automacao").len() > 1);
    assert_eq!(buscar("697").len(), 1);
    assert_eq!(buscar("6980").len(), 1);
    assert_eq!(buscar("rust").len(), 24);
    assert_eq!(buscar("").len(), 99);
    assert!(buscar("teletransporte-quantico").is_empty());
}

#[test]
fn estado_e_simulado_e_rotulado() {
    for numero in 600..=698 {
        assert!(estado_simulado(numero).contains("(simulado)"));
    }
    let demo = linhas_demo().join("\n");
    assert_eq!(demo, linhas_demo().join("\n"));
    assert!(demo.contains("99 agentes (600–698)"));
    assert!(demo.contains("SIMULADO (não medido)"));
}

#[test]
fn sonda_recusa_fora_da_familia_sem_tocar_rede() {
    assert!(sondar(699).unwrap_err().contains("recusada"));
    assert!(sondar(80).unwrap_err().contains("recusada"));
    let (status, _, corpo) = rotear("POST", "/api/sondar", "{\"numero\":22}");
    assert_eq!(status, 422);
    assert!(corpo.contains("127.0.0.1"));
}

#[test]
fn grafico_deterministico_com_constelacao() {
    let svg = gerar_grafico();
    assert_eq!(svg, gerar_grafico());
    assert_eq!(svg.matches("<circle").count(), 99);
    assert!(svg.contains("TypeScript"));
}

#[test]
fn rotas_health_demo_catalogo_busca_e_pagina() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara699\",\"porta\":6990}");
    let (_, _, corpo) = rotear("GET", "/api/catalogo", "");
    assert!(corpo.contains("\"total\":99"));
    let (_, _, corpo) = rotear("POST", "/api/buscar", "{\"termo\":\"ponte\"}");
    assert!(corpo.contains("Ponte de Agentes"));
    let (_, _, corpo) = rotear("GET", "/api/buscar?termo=barramento", "");
    assert!(corpo.contains("Barramento de Eventos"));
    let (_, _, corpo) = rotear("GET", "/api/agente/697", "");
    assert!(corpo.contains("\"porta\":6970"));
    assert_eq!(rotear("GET", "/api/agente/999", "").0, 404);
    assert_eq!(rotear("GET", "/nada", "").0, 404);
    let html = pagina();
    for trecho in ["cúpula", "projetor central", "SIMULADO", "697", "698"] {
        assert!(html.contains(trecho), "página sem {trecho}");
    }
    assert_eq!(html.matches("<tr><td>").count(), 99);
}

#[test]
fn json_minimo_escapa_e_extrai() {
    assert_eq!(escapar("a\"b\\c\nd"), "a\\\"b\\\\c\\nd");
    assert_eq!(
        extrair_string("{\"termo\": \"automação\"}", "termo").unwrap(),
        "automação"
    );
    assert_eq!(extrair_numero("{\"numero\": 697}", "numero"), Some(697));
    assert_eq!(extrair_string("{}", "termo"), None);
}
