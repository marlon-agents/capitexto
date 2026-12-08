//! Built-in sample documents and templates (original text, generated in code).

use std::sync::Arc;
use wordcraft_doc::para::InlineObject;
use wordcraft_doc::props::{Align, Border, BorderStyle, Borders, CharProps, NumRef, Rgb, TabAlign, TabLeader, TabStop, TextColor};
use wordcraft_doc::{Block, Document, ListKind, Paragraph, PartKind, Table, para_block};

fn para(text: &str) -> Paragraph {
    Paragraph::with_text(text, CharProps::default())
}

fn styled(text: &str, style: &str) -> Paragraph {
    para(text).styled(style)
}

/// Append text with formatting to a paragraph.
fn add(p: &mut Paragraph, text: &str, props: CharProps) {
    let at = p.len();
    let _ = p.insert_text(at, text, &props);
}

fn bold() -> CharProps {
    CharProps { bold: Some(true), ..Default::default() }
}
fn italic() -> CharProps {
    CharProps { italic: Some(true), ..Default::default() }
}

/// The showcase document: a short studio handbook with headings, lists, a table, a quote,
/// a footer with page numbers.
pub fn sample_document() -> Document {
    let mut d = Document::new();
    d.core.title = "The Open Studio Handbook".into();
    d.core.creator = "WordCraft".into();
    let mut b: Vec<Block> = Vec::new();
    b.push(Block::Para(styled("The Open Studio Handbook", "Title")));
    b.push(Block::Para(styled("How a small community of makers shares space, tools and time", "Subtitle")));
    let mut intro = para("Every Thursday evening the old print shop on Alder Street fills with people who make things. ");
    add(&mut intro, "Painters", bold());
    add(&mut intro, " set up by the north windows, ", CharProps::default());
    add(&mut intro, "letterpress", italic());
    add(
        &mut intro,
        " regulars claim the back room, and somebody always brings bread. This handbook collects what we have learned about running a shared studio: the routines that keep it pleasant, the tools we pool, and the small agreements that let thirty strangers become a crew.",
        CharProps::default(),
    );
    b.push(Block::Para(intro));
    b.push(Block::Para(styled("Why share a studio?", "Heading1")));
    b.push(Block::Para(para("Rent is the obvious reason, but it is not the best one. A shared room puts your work next to work you would never have seen otherwise. A ceramicist explains glaze chemistry to a comic artist; a photographer borrows a weaver's loom for a still life. The cross-talk is the point.")));
    let mut quote = styled("A studio is a place where unfinished things are welcome.", "Quote");
    quote.props.space_before = Some(12.0);
    b.push(Block::Para(quote));
    b.push(Block::Para(styled("What we agree on", "Heading2")));
    let mut num = (*d.numbering).clone();
    let bullets = num.add_list(ListKind::Bullet);
    let steps = num.add_list(ListKind::Numbered);
    d.numbering = Arc::new(num);
    for (lead, rest) in [
        ("Clean as you go. ", "Leave a table the way you would like to find it."),
        ("Label what is yours. ", "Unlabelled supplies on the commons shelf are fair game."),
        ("Ask before you borrow. ", "Even from the shelf, a quick note helps everyone keep track."),
        ("Quiet hours ", "run from 9 to 11 on weekday mornings."),
    ] {
        let mut p = Paragraph::new().styled("ListParagraph");
        add(&mut p, lead, bold());
        add(&mut p, rest, CharProps::default());
        p.props.numbering = Some(NumRef { num: bullets, level: 0 });
        b.push(Block::Para(p));
    }
    b.push(Block::Para(styled("Shared equipment", "Heading2")));
    b.push(Block::Para(para("The table below lists what the membership owns together and who keeps each item in working order.")));
    let rows = [
        ["Equipment", "Location", "Steward", "Booking"],
        ["Etching press", "Back room", "Mara O.", "Sign-up sheet"],
        ["Kiln (cone 10)", "Yard shed", "Theo P.", "48 h notice"],
        ["Large-format printer", "Office", "Ines R.", "Calendar"],
        ["Light table", "North windows", "Anyone", "First come"],
    ];
    let mut t = Table::new(rows.len(), 4, 468.0);
    t.props.style = Some("GridTable4AccentBlue".into());
    for (r, row) in rows.iter().enumerate() {
        for (c, txt) in row.iter().enumerate() {
            if let Some(cell) = t.rows.get_mut(r).and_then(|x| x.cells.get_mut(c)) {
                cell.blocks = vec![para_block(para(txt))];
            }
        }
    }
    if let Some(r) = t.rows.first_mut() {
        r.props.header = true;
    }
    b.push(Block::Table(t));
    b.push(Block::Para(styled("Opening the studio", "Heading2")));
    for s in [
        "Switch on the main breaker by the door.",
        "Open both skylights unless it is raining.",
        "Start the kettle. This step is not optional.",
        "Check the booking sheet for the kiln and press.",
    ] {
        let mut p = para(s).styled("ListParagraph");
        p.props.numbering = Some(NumRef { num: steps, level: 0 });
        b.push(Block::Para(p));
    }
    b.push(Block::Para(styled("Membership", "Heading1")));
    let mut m = para("Membership is ");
    add(&mut m, "pay what you can", CharProps { bold: Some(true), color: Some(TextColor::Rgb(Rgb(0x15, 0x60, 0x82))), ..Default::default() });
    add(
        &mut m,
        ", reviewed every season. New members shadow a regular for their first two visits, and everyone takes one cleaning shift a month. If you have never made anything before, you are exactly who we hoped would show up.",
        CharProps::default(),
    );
    b.push(Block::Para(m));
    let mut h = para("Questions go to the front desk, or to the notice board by the sink. ");
    add(
        &mut h,
        "Visit the community board",
        CharProps { style: Some("Hyperlink".into()), link: Some("https://getartcraft.com/".into()), ..Default::default() },
    );
    add(&mut h, " for events.", CharProps::default());
    b.push(Block::Para(h));
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    // Footer: centred page number.
    let mut f = Paragraph::new().styled("Footer");
    f.props.align = Some(Align::Center);
    let _ = f.insert_object(
        0,
        InlineObject::Field { instr: "PAGE".into(), result: "1".into(), locked: false, dirty: false, code: false, form: String::new() },
        &CharProps::default(),
    );
    let fid = d.add_part(PartKind::Footer, vec![para_block(f)]);
    d.last_section.footers.default = Some(fid);
    let mut hd = styled("The Open Studio Handbook\t\tSpring edition", "Header");
    hd.props.borders = Some(Borders {
        bottom: Some(Border { style: BorderStyle::Single, width: 0.5, color: Some(Rgb(0xBF, 0xBF, 0xBF)), space: 4.0 }),
        ..Default::default()
    });
    let hid = d.add_part(PartKind::Header, vec![para_block(hd)]);
    d.last_section.headers.default = Some(hid);
    d
}

/// A block-style letter.
pub fn letter() -> Document {
    let mut d = Document::new();
    let lines: Vec<Paragraph> = vec![
        styled("Your Name", "Title"),
        para("123 Your Street · City, ST 00000 · you@example.com"),
        para(""),
        para(&crate::cmd::insert::format_date("MMMM d, yyyy")),
        para(""),
        para("Recipient Name"),
        para("Title, Company"),
        para("Street Address"),
        para(""),
        para("Dear Recipient,"),
        para(
            "Start with a sentence that says why you are writing. Keep paragraphs short and specific, and close with what you would like to happen next.",
        ),
        para("Thank you for your time."),
        para("Sincerely,"),
        para(""),
        para("Your Name"),
    ];
    d.body = lines.into_iter().map(para_block).collect();
    d
}

/// A one-page résumé.
pub fn resume() -> Document {
    let mut d = Document::new();
    let mut b: Vec<Block> =
        vec![Block::Para(styled("Alex Rivera", "Title")), Block::Para(para("Illustrator · alex@example.com · portfolio.example.com"))];
    for (head, items) in [
        ("Experience", vec![("Lead Illustrator, Harbor Books", "2021 – present"), ("Freelance Illustrator", "2016 – 2021")]),
        ("Education", vec![("BFA Illustration, Coastal College of Art", "2016")]),
        ("Skills", vec![("Ink, gouache, digital painting, book layout, lettering", "")]),
    ] {
        b.push(Block::Para(styled(head, "Heading1")));
        for (what, when) in items {
            let mut p = para(what);
            p.props.tabs = Some(vec![TabStop { pos: 468.0, align: TabAlign::Right, leader: TabLeader::None }]);
            if !when.is_empty() {
                add(&mut p, &format!("\t{when}"), italic());
            }
            b.push(Block::Para(p));
        }
    }
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    d
}

/// A report with a cover heading and sections.
pub fn report() -> Document {
    let mut d = Document::new();
    let b: Vec<Block> = vec![
        Block::Para(styled("Report Title", "Title")),
        Block::Para(styled("Subtitle or date", "Subtitle")),
        Block::Para(styled("Summary", "Heading1")),
        Block::Para(para("Summarise the findings in two or three sentences.")),
        Block::Para(styled("Background", "Heading1")),
        Block::Para(para("Describe the context and the question the report answers.")),
        Block::Para(styled("Findings", "Heading1")),
        Block::Para(styled("First finding", "Heading2")),
        Block::Para(para("Explain the evidence.")),
        Block::Para(styled("Recommendations", "Heading1")),
        Block::Para(para("List what should happen next.")),
    ];
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    d
}

/// Configura um documento A4 em Português do Brasil com margens ABNT (3 cm sup/esq, 2 cm inf/dir).
fn br_a4_document(title: &str) -> Document {
    let mut d = Document::new();
    d.core.title = title.into();
    d.core.creator = "CapiTexto".into();
    Arc::make_mut(&mut d.styles).default_chr.lang = Some("pt-BR".into());
    d.last_section.page_w = 595.28;
    d.last_section.page_h = 841.89;
    d.last_section.margin_top = 85.04;
    d.last_section.margin_left = 85.04;
    d.last_section.margin_bottom = 56.69;
    d.last_section.margin_right = 56.69;
    d
}

fn abnt_para(text: &str) -> Paragraph {
    let mut p = para(text);
    p.props.align = Some(Align::Justify);
    p.props.indent_first = Some(35.43);
    p.props.line_spacing = Some(wordcraft_doc::props::LineSpacing::Multiple(1.5));
    p.props.space_after = Some(0.0);
    p
}

/// Modelo acadêmico ABNT (NBR 14724 / NBR 6023): A4, margens 3/3/2/2 cm, espaçamento 1,5 e recuo 1,25 cm.
pub fn abnt() -> Document {
    let mut d = br_a4_document("Trabalho Acadêmico ABNT");
    Arc::make_mut(&mut d.styles).default_chr.size = Some(12.0);
    let center_bold = |text: &str| {
        let mut p = Paragraph::with_text(text, bold());
        p.props.align = Some(Align::Center);
        p
    };
    let b: Vec<Block> = vec![
        Block::Para(center_bold("NOME DA INSTITUIÇÃO DE ENSINO")),
        Block::Para(center_bold("NOME COMPLETO DO AUTOR")),
        Block::Para(para("")),
        Block::Para(center_bold("TÍTULO DO TRABALHO ACADÊMICO")),
        Block::Para(para("")),
        Block::Para(center_bold("Cidade - UF\n2026")),
        Block::Para(para("")),
        Block::Para(styled("RESUMO", "Heading1")),
        Block::Para(para("Apresente em parágrafo único, sem recuo e com espaçamento simples, a síntese do objetivo, metodologia, resultados e conclusões do trabalho (entre 150 e 500 palavras).")),
        Block::Para(para("Palavras-chave: Palavra 1. Palavra 2. Palavra 3.")),
        Block::Para(styled("1 INTRODUÇÃO", "Heading1")),
        Block::Para(abnt_para("Contextualize o tema da pesquisa, apresente a problemática central, a justificativa e os objetivos gerais e específicos do estudo conforme a norma ABNT NBR 14724.")),
        Block::Para(styled("2 DESENVOLVIMENTO", "Heading1")),
        Block::Para(abnt_para("Desenvolva a fundamentação teórica e os procedimentos metodológicos. Citações diretas com mais de três linhas devem usar recuo de 4 cm, fonte menor e espaçamento simples.")),
        Block::Para(styled("3 CONSIDERAÇÕES FINAIS", "Heading1")),
        Block::Para(abnt_para("Retome os objetivos propostos, sintetize os principais achados e indique possíveis desdobramentos para pesquisas futuras.")),
        Block::Para(styled("REFERÊNCIAS", "Heading1")),
        Block::Para(para("SOBRENOME, Nome. Título da obra: subtítulo. Edição. Local: Editora, ano.")),
    ];
    d.body = b.into_iter().map(std::sync::Arc::new).collect();

    let mut hd = Paragraph::new().styled("Header");
    hd.props.align = Some(Align::Right);
    let _ = hd.insert_object(
        0,
        InlineObject::Field { instr: "PAGE".into(), result: "1".into(), locked: false, dirty: false, code: false, form: String::new() },
        &CharProps::default(),
    );
    let hid = d.add_part(PartKind::Header, vec![para_block(hd)]);
    d.last_section.headers.default = Some(hid);
    d
}

/// Modelo de Ofício brasileiro (A4, numeração oficial e fecho formal).
pub fn oficio() -> Document {
    let mut d = br_a4_document("Ofício");
    let lines: Vec<Paragraph> = vec![
        styled("ÓRGÃO OU EMPRESA REMETENTE", "Title"),
        para("Endereço completo · CEP 00000-000 · Cidade/UF · contato@instituicao.gov.br"),
        para(""),
        para("Ofício nº 001/2026"),
        para(&format!("Cidade/UF, {}", crate::cmd::insert::format_date("dd 'de' MMMM 'de' yyyy"))),
        para(""),
        para("Ao(À) Senhor(a) Nome do Destinatário"),
        para("Cargo / Setor — Instituição de Destino"),
        para(""),
        Paragraph::with_text("Assunto: Solicitação / Comunicação Oficial", bold()),
        para(""),
        para("Prezado(a) Senhor(a),"),
        para("Cumprimentando-o(a) cordialmente, vimos por meio deste ofício apresentar de forma clara e objetiva o assunto tratado, detalhando os fatos, prazos e providências necessárias."),
        para("Colocamo-nos à disposição para quaisquer esclarecimentos adicionais."),
        para(""),
        para("Atenciosamente,"),
        para(""),
        para("________________________________________"),
        para("Nome Completo · Cargo / Matrícula"),
    ];
    d.body = lines.into_iter().map(para_block).collect();
    d
}

/// Modelo de Contrato simples / Prestação de Serviços (A4, padrão brasileiro).
pub fn contrato() -> Document {
    let mut d = br_a4_document("Contrato de Prestação de Serviços");
    let b: Vec<Block> = vec![
        Block::Para(styled("CONTRATO DE PRESTAÇÃO DE SERVIÇOS", "Title")),
        Block::Para(para("CONTRATANTE: [Nome / Razão Social], inscrito(a) no CPF/CNPJ sob o nº [000.000.000-00], residente/sediado(a) em [Endereço completo, CEP, Cidade/UF].")),
        Block::Para(para("CONTRATADO(A): [Nome / Razão Social], inscrito(a) no CPF/CNPJ sob o nº [000.000.000-00], residente/sediado(a) em [Endereço completo, CEP, Cidade/UF].")),
        Block::Para(styled("CLÁUSULA 1ª — DO OBJETO", "Heading1")),
        Block::Para(para("O presente contrato tem por objeto a prestação de serviços de [descrever detalhadamente os serviços e entregas].")),
        Block::Para(styled("CLÁUSULA 2ª — DO VALOR E FORMA DE PAGAMENTO", "Heading1")),
        Block::Para(para("Pelos serviços prestados, a CONTRATANTE pagará ao(à) CONTRATADO(A) o valor de R$ 0.000,00 (valor por extenso), mediante [Pix / transferência bancária] até o dia [XX].")),
        Block::Para(styled("CLÁUSULA 3ª — DO PRAZO E RESCISÃO", "Heading1")),
        Block::Para(para("O prazo de vigência será de [XX] dias/meses a contar da assinatura, podendo ser rescindido por qualquer das partes mediante aviso prévio de [XX] dias.")),
        Block::Para(styled("CLÁUSULA 4ª — DO FORO", "Heading1")),
        Block::Para(para("Fica eleito o foro da Comarca de [Cidade/UF] para dirimir quaisquer dúvidas oriundas deste instrumento.")),
        Block::Para(para("")),
        Block::Para(para("Cidade/UF, ____ de ____________ de 2026.")),
        Block::Para(para("")),
        Block::Para(para("______________________________          ______________________________")),
        Block::Para(para("          CONTRATANTE                                      CONTRATADO(A)")),
    ];
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    d
}

/// Currículo profissional brasileiro (A4, 1 página).
pub fn curriculo() -> Document {
    let mut d = br_a4_document("Currículo");
    let mut b: Vec<Block> = vec![
        Block::Para(styled("Maria Silva", "Title")),
        Block::Para(para("São Paulo/SP · (11) 99999-9999 · maria.silva@email.com.br · linkedin.com/in/mariasilva")),
        Block::Para(styled("Objetivo", "Heading1")),
        Block::Para(para("Atuação na área de [Sua Área], contribuindo com resultados práticos em projetos e eficiência operacional.")),
    ];
    for (head, items) in [
        (
            "Experiência Profissional",
            vec![
                ("Analista Pleno — Empresa Exemplo Ltda.", "2023 – atual"),
                ("Assistente Administrativo — Corporação Brasil S.A.", "2020 – 2023"),
            ],
        ),
        ("Formação Acadêmica", vec![("Bacharelado em Administração — Universidade Federal", "2019")]),
        ("Competências e Idiomas", vec![("Pacote Office, CapiTexto, Gestão de Projetos, Inglês Intermediário", "")]),
    ] {
        b.push(Block::Para(styled(head, "Heading1")));
        for (what, when) in items {
            let mut p = para(what);
            p.props.tabs = Some(vec![TabStop { pos: 425.0, align: TabAlign::Right, leader: TabLeader::None }]);
            if !when.is_empty() {
                add(&mut p, &format!("\t{when}"), italic());
            }
            b.push(Block::Para(p));
        }
    }
    d.body = b.into_iter().map(std::sync::Arc::new).collect();
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_are_valid() {
        assert_eq!(sample_document().word_count(), 361);
        for d in [sample_document(), letter(), resume(), report()] {
            assert!(d.word_count() > 5);
            let l = wordcraft_layout::layout(&d, &mut wordcraft_layout::LayoutCache::new(), &Default::default());
            assert!(!l.pages.is_empty());
        }
    }
}
