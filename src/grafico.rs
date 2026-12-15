//! grafico.rs — SVG determinístico: agentes por linguagem e a
//! constelação de 99 pontos da família 6xx.

use crate::catalogo::{catalogo, estatisticas};

fn esc(texto: &str) -> String {
    texto.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Posição determinística da estrela de cada agente na cúpula.
pub fn posicao_estrela(numero: u16) -> (u32, u32) {
    let x = 60 + ((numero as u32).wrapping_mul(2654435761) >> 16) % 640;
    let y = 40 + ((numero as u32).wrapping_mul(2246822519) >> 16) % 210;
    (x, y)
}

pub fn gerar_grafico() -> String {
    let stats = estatisticas();
    let largura = 760;
    let altura = 430;
    let maximo = stats.por_linguagem.iter().map(|(_, n)| *n).max().unwrap_or(1);
    let mut linhas = vec![
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">",
            largura, altura, largura, altura
        ),
        format!("<rect width=\"{}\" height=\"{}\" fill=\"#10182e\"/>", largura, altura),
        "<text x=\"24\" y=\"36\" font-family=\"Georgia,serif\" font-size=\"21\" fill=\"#f0e6c8\">ARA 699 · constelação da família 6xx</text>".to_string(),
        format!(
            "<text x=\"24\" y=\"58\" font-family=\"monospace\" font-size=\"12\" fill=\"#a8b6d8\">{} agentes (600–698) sob a cúpula do planetário</text>",
            stats.total
        ),
    ];
    for a in catalogo() {
        let (x, y) = posicao_estrela(a.numero);
        linhas.push(format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"3\" fill=\"#f0e6c8\"><title>{} {}</title></circle>",
            x,
            y + 30,
            a.numero,
            esc(a.nome)
        ));
    }
    for (i, (linguagem, n)) in stats.por_linguagem.iter().enumerate() {
        let y = 320 + i * 26;
        let w = n * 360 / maximo;
        linhas.push(format!(
            "<text x=\"24\" y=\"{}\" font-family=\"monospace\" font-size=\"14\" fill=\"#f0e6c8\">{}</text>",
            y + 14,
            linguagem
        ));
        linhas.push(format!(
            "<rect x=\"170\" y=\"{}\" width=\"{}\" height=\"17\" rx=\"8\" fill=\"#c9a86a\"/>",
            y, w
        ));
        linhas.push(format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"13\" fill=\"#f0e6c8\">{}</text>",
            178 + w,
            y + 14,
            n
        ));
    }
    linhas.push("</svg>".to_string());
    linhas.join("\n") + "\n"
}
