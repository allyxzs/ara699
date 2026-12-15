//! catalogo.rs — núcleo do ARA 699 Central Suprema de Automações.
//! Catálogo completo da família 6xx (600–698; nome/função dos READMEs
//! de cada agente), linguagem pela rotação da família, busca sem
//! acento, estatísticas, estado SIMULADO (rotulado como tal) e sonda
//! real apenas em 127.0.0.1:NNN0, só quando o usuário pede.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use crate::json;

pub const PRIMEIRO: u16 = 600;
pub const ULTIMO: u16 = 698;
pub const HOST_SONDA: &str = "127.0.0.1";

#[derive(Debug, Clone, PartialEq)]
pub struct Agente {
    pub numero: u16,
    pub nome: &'static str,
    pub funcao: &'static str,
    pub linguagem: &'static str,
    pub porta: u16,
}

pub fn linguagem_do(numero: u16) -> &'static str {
    // Rotação da família a partir do 600: Go, TypeScript, Python, Rust.
    match numero % 4 {
        0 => "Go",
        1 => "TypeScript",
        2 => "Python",
        _ => "Rust",
    }
}

pub fn porta_do(numero: u16) -> u16 {
    numero * 10
}

include!("catalogo_dados.rs");

pub fn catalogo() -> Vec<Agente> {
    DEFINICOES
        .iter()
        .map(|(numero, nome, funcao)| Agente {
            numero: *numero,
            nome,
            funcao,
            linguagem: linguagem_do(*numero),
            porta: porta_do(*numero),
        })
        .collect()
}

pub fn agente(numero: u16) -> Option<Agente> {
    catalogo().into_iter().find(|a| a.numero == numero)
}

/// Minúsculas e sem acento, para a busca achar "automacao" em
/// "Automação" e "catalogo" em "Catálogo".
pub fn normalizar(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            'ñ' | 'Ñ' => 'n',
            outro => outro.to_ascii_lowercase(),
        })
        .collect()
}

pub fn buscar(termo: &str) -> Vec<Agente> {
    let alvo = normalizar(termo.trim());
    if alvo.is_empty() {
        return catalogo();
    }
    // "automacao" também acha "Automações": radical sem o -o final de -ção.
    let radical = alvo.strip_suffix("cao").map(|r| format!("{}c", r));
    let casa = |texto: &str| {
        texto.contains(&alvo)
            || radical.as_ref().map(|r| texto.contains(r.as_str())).unwrap_or(false)
    };
    catalogo()
        .into_iter()
        .filter(|a| {
            casa(&normalizar(a.nome))
                || casa(&normalizar(a.funcao))
                || normalizar(a.linguagem).contains(&alvo)
                || a.numero.to_string() == alvo
                || a.porta.to_string() == alvo
        })
        .collect()
}

#[derive(Debug, PartialEq)]
pub struct Estatisticas {
    pub total: usize,
    pub por_linguagem: Vec<(&'static str, usize)>,
    pub primeira_porta: u16,
    pub ultima_porta: u16,
}

pub fn estatisticas() -> Estatisticas {
    let todos = catalogo();
    let por_linguagem = ["Go", "TypeScript", "Python", "Rust"]
        .iter()
        .map(|ling| (*ling, todos.iter().filter(|a| a.linguagem == *ling).count()))
        .collect();
    Estatisticas {
        total: todos.len(),
        por_linguagem,
        primeira_porta: porta_do(PRIMEIRO),
        ultima_porta: porta_do(ULTIMO),
    }
}

/// Estado SIMULADO e determinístico — não é medição de verdade.
/// Serve para a cúpula do planetário mostrar a constelação acesa sem
/// fingir que sondou alguém; a sonda real é outro caminho, a pedido.
pub fn estado_simulado(numero: u16) -> &'static str {
    match (numero as u32 * 37) % 10 {
        0..=6 => "online (simulado)",
        7..=8 => "degradado (simulado)",
        _ => "offline (simulado)",
    }
}

pub fn linhas_demo() -> Vec<String> {
    let stats = estatisticas();
    let (mut online, mut degradado, mut offline) = (0, 0, 0);
    for a in catalogo() {
        match estado_simulado(a.numero) {
            "online (simulado)" => online += 1,
            "degradado (simulado)" => degradado += 1,
            _ => offline += 1,
        }
    }
    let linguagens: Vec<String> = stats
        .por_linguagem
        .iter()
        .map(|(ling, n)| format!("{} {}", n, ling))
        .collect();
    let mut linhas = vec![
        "ARA 699 · Central Suprema de Automações — planetário da família 6xx (demo offline, 2026-12-15)"
            .to_string(),
        format!(
            "constelação completa: {} agentes ({}–{}), portas {}–{} em {}",
            stats.total, PRIMEIRO, ULTIMO, stats.primeira_porta, stats.ultima_porta, HOST_SONDA
        ),
        format!("por linguagem: {}", linguagens.join(" · ")),
        format!(
            "estado SIMULADO (não medido): {} online · {} degradado · {} offline",
            online, degradado, offline
        ),
        "busca sem acento por \"ponte\":".to_string(),
    ];
    for a in buscar("ponte").iter().take(6) {
        linhas.push(format!(
            "  {} {} [{} · porta {}] — {}",
            a.numero, a.nome, a.linguagem, a.porta, a.funcao
        ));
    }
    linhas.push(format!(
        "  … {} agentes casam com \"ponte\" no total",
        buscar("ponte").len()
    ));
    linhas.push(
        "sonda real só a pedido e só em 127.0.0.1:NNN0 (comando: sondar <número>)".to_string(),
    );
    linhas
}

pub fn agente_json(a: &Agente) -> String {
    format!(
        "{{\"numero\":{},\"nome\":{},\"funcao\":{},\"linguagem\":{},\"porta\":{},\"estado_simulado\":{}}}",
        a.numero,
        json::texto(a.nome),
        json::texto(a.funcao),
        json::texto(a.linguagem),
        a.porta,
        json::texto(estado_simulado(a.numero))
    )
}

pub fn catalogo_json(agentes: &[Agente]) -> String {
    let itens: Vec<String> = agentes.iter().map(agente_json).collect();
    format!("{{\"agentes\":[{}],\"total\":{}}}", itens.join(","), agentes.len())
}

/// Sonda real, só loopback: GET http://127.0.0.1:NNN0/api/health.
/// Recusa qualquer número fora da família — nenhum host externo é
/// aceito em nenhum caminho deste código.
pub fn sondar(numero: u16) -> Result<String, String> {
    let alvo = agente(numero)
        .ok_or_else(|| format!("sonda recusada: {} não é agente da família 6xx (600–698)", numero))?;
    let endereco = format!("{}:{}", HOST_SONDA, alvo.porta);
    let socket = endereco
        .to_socket_addrs()
        .map_err(|e| e.to_string())?
        .next()
        .ok_or("endereço loopback não resolvido")?;
    let mut fluxo = TcpStream::connect_timeout(&socket, Duration::from_millis(450))
        .map_err(|_| format!("{} {} não respondeu em {} (porta fechada?)", numero, alvo.nome, endereco))?;
    let _ = fluxo.set_read_timeout(Some(Duration::from_millis(450)));
    let pedido = format!(
        "GET /api/health HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        endereco
    );
    fluxo
        .write_all(pedido.as_bytes())
        .map_err(|e| e.to_string())?;
    let mut resposta = String::new();
    let _ = fluxo.read_to_string(&mut resposta);
    let corpo = resposta.split("\r\n\r\n").nth(1).unwrap_or("").trim();
    if corpo.contains("\"ok\":true") || corpo.contains("\"ok\": true") {
        Ok(format!(
            "{} {} respondeu em {}: {}",
            numero, alvo.nome, endereco, corpo
        ))
    } else {
        Err(format!(
            "{} {} respondeu algo inesperado em {}: {}",
            numero,
            alvo.nome,
            endereco,
            if corpo.is_empty() { "(vazio)" } else { corpo }
        ))
    }
}
