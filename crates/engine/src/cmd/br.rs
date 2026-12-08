//! Comandos brasileiros do CapiTexto: ABNT (NBR 14724 / NBR 6023 / NBR 10520),
//! valor por extenso em Reais (R$), formatação/validação de CPF/CNPJ/CEP e
//! contador de linhas para Redação ENEM / Concursos (limite de 30 linhas).

use std::sync::Arc;

use serde_json::{Value, json};
use wordcraft_doc::para::InlineObject;
use wordcraft_doc::props::{Align, CharProps, LineSpacing};
use wordcraft_doc::{Block, Paragraph, PartKind, StoryRef, para_block};

use super::{sel_result, type_text};
use crate::{CmdError, CmdResult, CommandSpec, Session, p};

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("br.applyAbnt", "Aplicar ABNT (NBR 14724)", "Brasil & ABNT › ABNT", apply_abnt),
        CommandSpec::new("br.abntLongQuote", "Citação Direta > 3 linhas (4 cm)", "Brasil & ABNT › ABNT", abnt_long_quote),
        CommandSpec::new("br.insertAbntCitation", "Inserir Citação NBR 10520", "Brasil & ABNT › ABNT", insert_abnt_citation)
            .params(r#"{"autor"?: string, "ano"?: string, "pagina"?: string}"#),
        CommandSpec::new("br.insertAbntReference", "Inserir Referência NBR 6023", "Brasil & ABNT › ABNT", insert_abnt_reference)
            .params(r#"{"autor"?: string, "titulo"?: string, "local"?: string, "editora"?: string, "ano"?: string}"#),
        CommandSpec::new("br.valorPorExtenso", "Valor por Extenso (R$)", "Brasil & ABNT › Escritório BR", valor_por_extenso_cmd)
            .params(r#"{"valor"?: string (usa o texto selecionado se omitido)}"#),
        CommandSpec::new("br.formatBrId", "Formatar e Validar CPF / CNPJ / CEP", "Brasil & ABNT › Escritório BR", format_br_id_cmd)
            .params(r#"{"texto"?: string (usa o texto selecionado se omitido)}"#),
        CommandSpec::new("br.enemStatus", "Contador Redação ENEM (30 linhas)", "Brasil & ABNT › Concursos", enem_status).pure(),
    ]
}

/// Formata o documento inteiro segundo a ABNT NBR 14724:
/// papel A4, margens 3/3/2/2 cm, pt-BR, 12 pt, espaçamento 1,5, recuo 1,25 cm e paginação superior direita.
fn apply_abnt(s: &mut Session, _v: &Value) -> CmdResult {
    s.doc.last_section.page_w = 595.28;
    s.doc.last_section.page_h = 841.89;
    s.doc.last_section.margin_top = 85.04;
    s.doc.last_section.margin_left = 85.04;
    s.doc.last_section.margin_bottom = 56.69;
    s.doc.last_section.margin_right = 56.69;

    {
        let styles = Arc::make_mut(&mut s.doc.styles);
        styles.default_chr.lang = Some("pt-BR".into());
        styles.default_chr.size = Some(12.0);
    }

    for block in &mut s.doc.body {
        if let Block::Para(p) = Arc::make_mut(block) {
            let is_heading = p.props.style.as_deref().is_some_and(|st| {
                let low = st.to_ascii_lowercase();
                low.starts_with("heading") || low == "title" || low == "subtitle"
            });
            if !is_heading {
                p.props.align = Some(Align::Justify);
                p.props.line_spacing = Some(LineSpacing::Multiple(1.5));
                p.props.indent_first = Some(35.43);
                p.props.space_after = Some(0.0);
                p.touch();
            }
        }
    }

    if s.doc.last_section.headers.default.is_none() {
        let mut hd = Paragraph::new().styled("Header");
        hd.props.align = Some(Align::Right);
        let _ = hd.insert_object(
            0,
            InlineObject::Field { instr: "PAGE".into(), result: "1".into(), locked: false, dirty: false, code: false, form: String::new() },
            &CharProps::default(),
        );
        let hid = s.doc.add_part(PartKind::Header, vec![para_block(hd)]);
        s.doc.last_section.headers.default = Some(hid);
    }

    sel_result(s)
}

/// Formata os parágrafos selecionados como citação direta longa (ABNT NBR 10520):
/// recuo esquerdo de 4 cm (113,39 pt), espaçamento simples, justificado e sem recuo na primeira linha.
fn abnt_long_quote(s: &mut Session, _v: &Value) -> CmdResult {
    let story = s.sel.focus.story;
    for path in super::selected_paths(s) {
        let para = s.doc.para_mut(story, &path)?;
        para.props.align = Some(Align::Justify);
        para.props.indent_left = Some(113.39);
        para.props.indent_first = Some(0.0);
        para.props.line_spacing = Some(LineSpacing::Multiple(1.0));
        para.props.space_before = Some(6.0);
        para.props.space_after = Some(6.0);
        para.touch();
    }
    let _ = crate::cmd::format::specs();
    sel_result(s)
}

/// Insere uma citação padrão ABNT NBR 10520 no cursor.
fn insert_abnt_citation(s: &mut Session, v: &Value) -> CmdResult {
    let autor = p::str(v, "autor").unwrap_or("SOBRENOME").trim().to_uppercase();
    let ano = p::str(v, "ano").unwrap_or("2026").trim();
    let citation = match p::str(v, "pagina").map(str::trim).filter(|pg| !pg.is_empty()) {
        Some(pg) => format!("({autor}, {ano}, p. {pg})"),
        None => format!("({autor}, {ano})"),
    };
    type_text(s, &citation)?;
    sel_result(s)
}

/// Insere um modelo de referência bibliográfica ABNT NBR 6023 no cursor.
fn insert_abnt_reference(s: &mut Session, v: &Value) -> CmdResult {
    let autor = p::str(v, "autor").unwrap_or("SOBRENOME, Nome");
    let titulo = p::str(v, "titulo").unwrap_or("Título da obra: subtítulo");
    let local = p::str(v, "local").unwrap_or("São Paulo");
    let editora = p::str(v, "editora").unwrap_or("Editora");
    let ano = p::str(v, "ano").unwrap_or("2026");
    let text = format!("{autor}. {titulo}. {local}: {editora}, {ano}.");
    type_text(s, &text)?;
    sel_result(s)
}

/// Converte o valor em Reais selecionado (ou passado em `valor`) para extenso em Português do Brasil.
fn valor_por_extenso_cmd(s: &mut Session, v: &Value) -> CmdResult {
    let raw = p::str(v, "valor").map(str::to_string).unwrap_or_else(|| s.selected_text());
    let cleaned = raw.trim();
    if cleaned.is_empty() {
        type_text(s, "R$ 1.500,00 (um mil e quinhentos reais)")?;
        return Ok(json!({"inserted": "R$ 1.500,00 (um mil e quinhentos reais)"}));
    }
    let cents = parse_brl_cents(cleaned).ok_or_else(|| CmdError::Params(format!("valor monetário inválido: `{cleaned}`")))?;
    let formatted_num = format_brl(cents);
    let extenso = reais_por_extenso(cents);
    let out = format!("{formatted_num} ({extenso})");
    type_text(s, &out)?;
    Ok(json!({"valor": formatted_num, "extenso": extenso, "inserted": out}))
}

/// Formata e valida CPF (11 dígitos), CNPJ (14 dígitos) ou CEP (8 dígitos).
fn format_br_id_cmd(s: &mut Session, v: &Value) -> CmdResult {
    let raw = p::str(v, "texto").map(str::to_string).unwrap_or_else(|| s.selected_text());
    let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
    let (kind, formatted, valid) = match digits.len() {
        11 => (
            "CPF",
            format!("{}.{}.{}-{}", &digits[0..3], &digits[3..6], &digits[6..9], &digits[9..11]),
            is_valid_cpf(&digits),
        ),
        14 => (
            "CNPJ",
            format!(
                "{}.{}.{}/{}-{}",
                &digits[0..2],
                &digits[2..5],
                &digits[5..8],
                &digits[8..12],
                &digits[12..14]
            ),
            is_valid_cnpj(&digits),
        ),
        8 => ("CEP", format!("{}-{}", &digits[0..5], &digits[5..8]), true),
        _ => {
            return Err(CmdError::Params(
                "selecione um CPF (11 dígitos), CNPJ (14 dígitos) ou CEP (8 dígitos)".into(),
            ));
        }
    };
    type_text(s, &formatted)?;
    Ok(json!({"tipo": kind, "formatado": formatted, "valido": valid}))
}

/// Conta linhas reais do corpo do documento para o Modo Redação ENEM / Concursos (máximo 30 linhas).
fn enem_status(s: &mut Session, _v: &Value) -> CmdResult {
    let layout = s.layout();
    let lines: usize = layout
        .pages
        .iter()
        .flat_map(|page| &page.items)
        .map(|item| match item {
            wordcraft_layout::Placed::Lines { story, l0, l1, .. } if *story == StoryRef::Body => l1.saturating_sub(*l0),
            _ => 0,
        })
        .sum();
    let max_lines = 30usize;
    let status = if lines < 7 {
        "abaixo_minimo"
    } else if lines <= max_lines {
        "dentro_limite"
    } else {
        "excedeu_limite"
    };
    Ok(json!({
        "linhas": lines,
        "limite": max_lines,
        "restantes": max_lines.saturating_sub(lines),
        "excesso": lines.saturating_sub(max_lines),
        "palavras": s.word_count(),
        "status": status
    }))
}

/// Faz o parsing de um valor brasileiro como `R$ 1.234,56`, `1234,56` ou `1500` em centavos.
pub fn parse_brl_cents(input: &str) -> Option<u64> {
    let s = input.trim().trim_start_matches("R$").trim();
    if s.is_empty() {
        return None;
    }
    let normalized = if s.contains(',') {
        s.replace('.', "").replace(',', ".")
    } else {
        s.replace('.', "")
    };
    let mut parts = normalized.split('.');
    let int_part = parts.next()?.trim();
    let frac_part = parts.next().unwrap_or("");
    if parts.next().is_some() || int_part.is_empty() || !int_part.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if !frac_part.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let reais: u64 = int_part.parse().ok()?;
    let cents: u64 = match frac_part.len() {
        0 => 0,
        1 => frac_part.parse::<u64>().ok()? * 10,
        _ => frac_part[..2].parse().ok()?,
    };
    reais.checked_mul(100)?.checked_add(cents)
}

/// Formata centavos como `R$ 1.234,56`.
pub fn format_brl(total_cents: u64) -> String {
    let reais = total_cents / 100;
    let cents = total_cents % 100;
    let digits = reais.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    format!("R$ {grouped},{cents:02}")
}

/// Converte um valor em centavos para texto por extenso em Português do Brasil.
pub fn reais_por_extenso(total_cents: u64) -> String {
    let reais = total_cents / 100;
    let cents = total_cents % 100;
    if reais == 0 && cents == 0 {
        return "zero real".into();
    }
    let mut parts = Vec::new();
    if reais > 0 {
        let mut r = numero_por_extenso(reais);
        let de = reais >= 1_000_000 && reais.is_multiple_of(1_000_000);
        r.push_str(if reais == 1 {
            " real"
        } else if de {
            " de reais"
        } else {
            " reais"
        });
        parts.push(r);
    }
    if cents > 0 {
        let mut c = numero_por_extenso(cents);
        c.push_str(if cents == 1 { " centavo" } else { " centavos" });
        parts.push(c);
    }
    parts.join(" e ")
}

fn numero_por_extenso(n: u64) -> String {
    if n == 0 {
        return "zero".into();
    }
    let scales = [
        (1_000_000_000_000u64, "trilhão", "trilhões"),
        (1_000_000_000u64, "bilhão", "bilhões"),
        (1_000_000u64, "milhão", "milhões"),
        (1_000u64, "mil", "mil"),
        (1u64, "", ""),
    ];
    let mut rem = n;
    let mut groups: Vec<(u64, String)> = Vec::new();
    for (div, sing, plur) in scales {
        let q = rem / div;
        rem %= div;
        if q == 0 {
            continue;
        }
        let words = if div == 1_000 && q == 1 {
            "um mil".into()
        } else if div == 1 {
            ate_999(q)
        } else {
            format!("{} {}", ate_999(q), if q == 1 { sing } else { plur })
        };
        groups.push((q, words));
    }
    let mut out = String::new();
    for (i, (q, w)) in groups.iter().enumerate() {
        if i > 0 {
            let last = i + 1 == groups.len();
            if last && (*q < 100 || q.is_multiple_of(100)) {
                out.push_str(" e ");
            } else {
                out.push_str(", ");
            }
        }
        out.push_str(w);
    }
    out
}

fn ate_999(n: u64) -> String {
    const UNID: [&str; 20] = [
        "", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez", "onze", "doze", "treze",
        "quatorze", "quinze", "dezesseis", "dezessete", "dezoito", "dezenove",
    ];
    const DEZ: [&str; 10] = ["", "", "vinte", "trinta", "quarenta", "cinquenta", "sessenta", "setenta", "oitenta", "noventa"];
    const CENT: [&str; 10] = [
        "", "cento", "duzentos", "trezentos", "quatrocentos", "quinhentos", "seiscentos", "setecentos", "oitocentos", "novecentos",
    ];
    if n == 100 {
        return "cem".into();
    }
    let c = (n / 100) as usize;
    let r = n % 100;
    let mut parts = Vec::new();
    if c > 0 {
        parts.push(CENT[c]);
    }
    if r >= 20 {
        parts.push(DEZ[(r / 10) as usize]);
        let u = (r % 10) as usize;
        if u > 0 {
            parts.push(UNID[u]);
        }
    } else if r > 0 {
        parts.push(UNID[r as usize]);
    }
    parts.join(" e ")
}

/// Valida os dois dígitos verificadores oficiais de um CPF (11 dígitos).
pub fn is_valid_cpf(digits: &str) -> bool {
    let b: Vec<u32> = digits.chars().filter_map(|c| c.to_digit(10)).collect();
    if b.len() != 11 || b.iter().all(|&d| d == b[0]) {
        return false;
    }
    let calc = |slice: &[u32], start_w: u32| -> u32 {
        let sum: u32 = slice.iter().enumerate().map(|(i, &d)| d * (start_w - i as u32)).sum();
        let r = (sum * 10) % 11;
        if r == 10 { 0 } else { r }
    };
    calc(&b[..9], 10) == b[9] && calc(&b[..10], 11) == b[10]
}

/// Valida os dois dígitos verificadores oficiais de um CNPJ (14 dígitos).
pub fn is_valid_cnpj(digits: &str) -> bool {
    let b: Vec<u32> = digits.chars().filter_map(|c| c.to_digit(10)).collect();
    if b.len() != 14 || b.iter().all(|&d| d == b[0]) {
        return false;
    }
    let calc = |slice: &[u32], weights: &[u32]| -> u32 {
        let sum: u32 = slice.iter().zip(weights).map(|(&d, &w)| d * w).sum();
        let r = sum % 11;
        if r < 2 { 0 } else { 11 - r }
    };
    let w1 = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let w2 = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    calc(&b[..12], &w1) == b[12] && calc(&b[..13], &w2) == b[13]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_brl_extenso() {
        assert_eq!(parse_brl_cents("R$ 1.500,50"), Some(150_050));
        assert_eq!(reais_por_extenso(150_050), "um mil e quinhentos reais e cinquenta centavos");
        assert_eq!(reais_por_extenso(100), "um real");
    }

    #[test]
    fn test_cpf_cnpj_validation() {
        assert!(is_valid_cpf("52998224725"));
        assert!(!is_valid_cpf("11111111111"));
        assert!(is_valid_cnpj("11222333000181"));
        assert!(!is_valid_cnpj("11222333000182"));
    }
}
