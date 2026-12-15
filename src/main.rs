//! main.rs — CLI e servidor do ARA 699 Central Suprema de Automações.
//! Servidor só em 127.0.0.1:6990, biblioteca padrão, sem crates.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use ara699::catalogo::{buscar, catalogo, linhas_demo, sondar};
use ara699::grafico::gerar_grafico;
use ara699::web::rotear;
use ara699::{PORTA, VERSAO};

const USO: &str = "\
ARA 699 · Central Suprema de Automações — hub final que encerra e conecta toda a família ARA 6xx

uso: ara699 <comando>
  demo                 constelação completa e estado simulado (offline)
  catalogo             lista os 99 agentes (600–698)
  buscar <termo>       busca sem acento por nome, função, linguagem, número ou porta
  sondar <número>      sonda real de 127.0.0.1:NNN0/api/health (só localhost, a pedido)
  grafico <arquivo>    grava o gráfico determinístico da constelação
  serve                sobe o planetário em 127.0.0.1:6990
  --version            versão";

fn atender(mut fluxo: TcpStream) {
    let mut buffer = [0u8; 16384];
    let lidos = fluxo.read(&mut buffer).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buffer[..lidos]).into_owned();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha.next().unwrap_or("GET");
    let caminho = linha.next().unwrap_or("/");
    let (status, tipo, resposta) = rotear(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        404 => "Not Found",
        422 => "Unprocessable Entity",
        502 => "Bad Gateway",
        _ => "OK",
    };
    let saida = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        razao,
        tipo,
        resposta.len(),
        resposta
    );
    let _ = fluxo.write_all(saida.as_bytes());
}

fn servir() {
    let ouvinte = TcpListener::bind(("127.0.0.1", PORTA)).expect("porta 6990 ocupada?");
    println!(
        "ARA 699 Central Suprema de Automações em http://127.0.0.1:{} (só local)",
        PORTA
    );
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("");
    let codigo = match comando {
        "demo" => {
            println!("{}", linhas_demo().join("\n"));
            0
        }
        "catalogo" => {
            for a in catalogo() {
                println!(
                    "{} {} [{} · porta {}] — {}",
                    a.numero, a.nome, a.linguagem, a.porta, a.funcao
                );
            }
            0
        }
        "buscar" => {
            let termo = args[1..].join(" ");
            let achados = buscar(&termo);
            for a in &achados {
                println!(
                    "{} {} [{} · porta {}] — {}",
                    a.numero, a.nome, a.linguagem, a.porta, a.funcao
                );
            }
            println!("{} agente(s) para {:?}", achados.len(), termo);
            0
        }
        "sondar" => {
            let numero: u16 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            match sondar(numero) {
                Ok(mensagem) => {
                    println!("{}", mensagem);
                    0
                }
                Err(erro) => {
                    eprintln!("erro: {}", erro);
                    1
                }
            }
        }
        "grafico" => match args.get(1) {
            Some(caminho) => match std::fs::write(caminho, gerar_grafico()) {
                Ok(()) => {
                    println!("gráfico gravado em {}", caminho);
                    0
                }
                Err(erro) => {
                    eprintln!("erro: {}", erro);
                    1
                }
            },
            None => {
                print!("{}", gerar_grafico());
                0
            }
        },
        "serve" => {
            servir();
            0
        }
        "--version" | "-v" => {
            println!("{}", VERSAO);
            0
        }
        "" | "--help" | "-h" => {
            println!("{}", USO);
            0
        }
        outro => {
            eprintln!("comando desconhecido: {}\n\n{}", outro, USO);
            2
        }
    };
    std::process::exit(codigo);
}
