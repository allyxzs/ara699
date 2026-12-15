//! web.rs — planetário: cúpula com a constelação de 99 agentes,
//! projetor central, busca sem acento e o catálogo completo.
//! `rotear` é puro (testável); a sonda real só roda a pedido explícito.

use crate::catalogo::{
    agente_json, buscar, catalogo, catalogo_json, estado_simulado, estatisticas, linhas_demo,
    sondar,
};
use crate::grafico::posicao_estrela;
use crate::json;

fn esc(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn pagina() -> String {
    let todos = catalogo();
    let stats = estatisticas();
    let estrelas: Vec<String> = todos
        .iter()
        .map(|a| {
            let (x, y) = posicao_estrela(a.numero);
            // comprime as estrelas para dentro da cúpula (semicírculo)
            let cx = 480i32;
            let dx = x as i32 - 380;
            let ex = cx + dx * 11 / 10;
            let ey = 70 + (y as i32) * 3 / 4;
            let cor = match estado_simulado(a.numero) {
                "online (simulado)" => "#f0e6c8",
                "degradado (simulado)" => "#c9a86a",
                _ => "#5a6a8a",
            };
            format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"4\" fill=\"{}\"><title>{} {} — {}</title></circle>",
                ex,
                ey,
                cor,
                a.numero,
                esc(a.nome),
                estado_simulado(a.numero)
            )
        })
        .collect();
    let linhas: Vec<String> = todos
        .iter()
        .map(|a| {
            format!(
                "<tr><td>{}</td><td><strong>{}</strong><br><span>{}</span></td><td>{}</td><td>{}</td><td>{}</td></tr>",
                a.numero,
                esc(a.nome),
                esc(a.funcao),
                a.linguagem,
                a.porta,
                estado_simulado(a.numero)
            )
        })
        .collect();
    let linguagens: Vec<String> = stats
        .por_linguagem
        .iter()
        .map(|(l, n)| format!("{} {}", n, l))
        .collect();
    format!(
        r##"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 699 · Central Suprema de Automações</title>
<style>
  body{{margin:0;background:#0b1120;color:#f0e6c8;font-family:Georgia,serif}}
  header{{padding:22px 28px 2px}} h1{{margin:0;font-size:30px}}
  header p{{margin:6px 0 0;font-style:italic;color:#a8b6d8}}
  main{{padding:14px 28px 34px}}
  .cupula{{display:block;margin:0 auto;max-width:100%}}
  .painel{{background:#141e38;border:2px solid #c9a86a;border-radius:8px;padding:16px 18px;margin:16px auto;max-width:920px}}
  .painel h2{{margin:0 0 10px;font-size:19px}}
  label{{display:block;font-family:monospace;font-size:12px;margin:8px 0 3px;color:#a8b6d8}}
  input{{width:100%;box-sizing:border-box;padding:8px;background:#0b1120;color:#f0e6c8;border:1px solid #c9a86a;border-radius:4px;font-family:monospace}}
  button{{margin-top:12px;padding:9px 18px;background:#c9a86a;color:#141e38;border:2px solid #8a6d3b;border-radius:4px;font-family:Georgia,serif;font-size:15px;cursor:pointer}}
  pre{{background:#0b1120;color:#f0e6c8;padding:11px;border-radius:4px;font-size:12px;white-space:pre-wrap}}
  table{{width:100%;border-collapse:collapse;font-size:14px}}
  td,th{{border-bottom:1px solid #2a3a5e;padding:6px 8px;text-align:left;vertical-align:top}}
  td span{{color:#a8b6d8;font-size:13px}}
  .nota{{font-size:13px;color:#a8b6d8}}
</style></head><body>
<header><h1>ARA 699 · Central Suprema de Automações</h1>
<p>O hub final que encerra e conecta toda a família 6xx — {total} agentes sob a cúpula do planetário.</p></header>
<main>
  <svg class="cupula" width="960" height="430" viewBox="0 0 960 430" role="img"
       aria-label="Cúpula de planetário com a constelação de 99 agentes e o projetor central">
    <path d="M60 400 A420 330 0 0 1 900 400 Z" fill="#10182e" stroke="#c9a86a" stroke-width="5"/>
    <path d="M480 392 L240 120 M480 392 L480 60 M480 392 L720 120" stroke="#c9a86a55" stroke-width="2"/>
    {estrelas}
    <g>
      <polygon points="448,400 512,400 496,352 464,352" fill="#2a3a5e" stroke="#c9a86a" stroke-width="3"/>
      <circle cx="480" cy="344" r="17" fill="#c9a86a" stroke="#8a6d3b" stroke-width="3"/>
      <text x="480" y="424" text-anchor="middle" font-family="monospace" font-size="13" fill="#a8b6d8">projetor central · ara699 · 127.0.0.1:6990</text>
    </g>
  </svg>
  <section class="painel">
    <h2>Constelação completa: {total} agentes (600–698)</h2>
    <p>{linguagens} · portas 6000–6980, sempre em 127.0.0.1.</p>
    <p class="nota">As cores das estrelas são estado <strong>SIMULADO</strong> (não medido).
    A sonda real só acontece quando você pede, e só fala com 127.0.0.1:NNN0.</p>
    <label for="termo">buscar sem acento (nome, função, linguagem, número ou porta)</label>
    <input id="termo" value="ponte">
    <button id="buscar" type="button">Buscar na constelação</button>
    <label for="sonda">sondar de verdade (número 600–698, só localhost)</label>
    <input id="sonda" value="697">
    <button id="sondar" type="button">Sondar 127.0.0.1</button>
    <pre id="saida">A busca não precisa de acento: "automacao" acha "Automação".</pre>
  </section>
  <section class="painel">
    <h2>Catálogo da família 6xx</h2>
    <table><thead><tr><th>Nº</th><th>Agente</th><th>Linguagem</th><th>Porta</th><th>Estado</th></tr></thead>
    <tbody>{linhas}</tbody></table>
  </section>
</main>
<script>
const saida = document.getElementById('saida');
document.getElementById('buscar').addEventListener('click', async () => {{
  const r = await fetch('/api/buscar', {{method:'POST', headers:{{'content-type':'application/json'}},
    body: JSON.stringify({{termo: document.getElementById('termo').value}})}});
  const corpo = await r.json();
  saida.textContent = corpo.total + ' agente(s):\n' +
    corpo.agentes.map(a => a.numero + ' ' + a.nome + ' [' + a.linguagem + ' · ' + a.porta + ']').join('\n');
}});
document.getElementById('sondar').addEventListener('click', async () => {{
  const r = await fetch('/api/sondar', {{method:'POST', headers:{{'content-type':'application/json'}},
    body: JSON.stringify({{numero: Number(document.getElementById('sonda').value)}})}});
  saida.textContent = JSON.stringify(await r.json(), null, 2);
}});
</script>
</body></html>"##,
        total = stats.total,
        linguagens = linguagens.join(" · "),
        estrelas = estrelas.join("\n"),
        linhas = linhas.join("\n")
    )
}

/// Roteador puro: (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let (rota, consulta) = match caminho.split_once('?') {
        Some((r, q)) => (r, q),
        None => (caminho, ""),
    };
    match (metodo, rota) {
        ("GET", "/") => (200, "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara699\",\"porta\":6990}".to_string(),
        ),
        ("GET", "/api/demo") => {
            let linhas: Vec<String> = linhas_demo().iter().map(|l| json::texto(l)).collect();
            (
                200,
                "application/json; charset=utf-8",
                format!("{{\"linhas\":[{}]}}", linhas.join(",")),
            )
        }
        ("GET", "/api/catalogo") => (
            200,
            "application/json; charset=utf-8",
            catalogo_json(&catalogo()),
        ),
        ("GET", "/api/buscar") => {
            let termo = consulta
                .split('&')
                .find_map(|par| par.strip_prefix("termo="))
                .unwrap_or("")
                .replace('+', " ");
            let termo = percent_decode(&termo);
            (
                200,
                "application/json; charset=utf-8",
                catalogo_json(&buscar(&termo)),
            )
        }
        ("POST", "/api/buscar") => {
            let termo = json::extrair_string(corpo, "termo").unwrap_or_default();
            (
                200,
                "application/json; charset=utf-8",
                catalogo_json(&buscar(&termo)),
            )
        }
        ("POST", "/api/sondar") => {
            let numero = json::extrair_numero(corpo, "numero").unwrap_or(-1);
            if !(600..=698).contains(&numero) {
                return (
                    422,
                    "application/json; charset=utf-8",
                    format!(
                        "{{\"erro\":{}}}",
                        json::texto("sonda recusada: número fora da família 6xx (600–698); só 127.0.0.1:NNN0")
                    ),
                );
            }
            match sondar(numero as u16) {
                Ok(mensagem) => (
                    200,
                    "application/json; charset=utf-8",
                    format!(
                        "{{\"numero\":{},\"origem\":\"sonda local 127.0.0.1\",\"resultado\":{}}}",
                        numero,
                        json::texto(&mensagem)
                    ),
                ),
                Err(erro) => (
                    502,
                    "application/json; charset=utf-8",
                    format!("{{\"erro\":{}}}", json::texto(&erro)),
                ),
            }
        }
        ("GET", rota) if rota.starts_with("/api/agente/") => {
            let numero: i64 = rota.trim_start_matches("/api/agente/").parse().unwrap_or(-1);
            match crate::catalogo::agente(numero as u16) {
                Some(a) if (600..=698).contains(&numero) => {
                    (200, "application/json; charset=utf-8", agente_json(&a))
                }
                _ => (
                    404,
                    "application/json; charset=utf-8",
                    "{\"erro\":\"agente fora da família 6xx\"}".to_string(),
                ),
            }
        }
        _ => (
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}".to_string(),
        ),
    }
}

fn percent_decode(texto: &str) -> String {
    let bytes = texto.as_bytes();
    let mut saida = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(valor) = u8::from_str_radix(&texto[i + 1..i + 3], 16) {
                saida.push(valor);
                i += 3;
                continue;
            }
        }
        saida.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&saida).into_owned()
}
