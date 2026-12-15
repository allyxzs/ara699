//! JSON mínimo, só o que a Central Suprema precisa: escapar texto para
//! montar respostas e extrair um campo string/número de um corpo POST.

pub fn escapar(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len() + 2);
    for c in texto.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida
}

pub fn texto(valor: &str) -> String {
    format!("\"{}\"", escapar(valor))
}

/// Extrai `"chave": "valor"` de um JSON simples (com escapes básicos).
pub fn extrair_string(corpo: &str, chave: &str) -> Option<String> {
    let padrao = format!("\"{}\"", chave);
    let inicio = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[inicio..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let mut valor = String::new();
    let mut chars = resto.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(valor),
            '\\' => match chars.next()? {
                'n' => valor.push('\n'),
                't' => valor.push('\t'),
                'r' => valor.push('\r'),
                outro => valor.push(outro),
            },
            c => valor.push(c),
        }
    }
    None
}

/// Extrai `"chave": 123` de um JSON simples.
pub fn extrair_numero(corpo: &str, chave: &str) -> Option<i64> {
    let padrao = format!("\"{}\"", chave);
    let inicio = corpo.find(&padrao)? + padrao.len();
    let resto = corpo[inicio..].trim_start().strip_prefix(':')?.trim_start();
    let digitos: String = resto
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    digitos.parse().ok()
}
