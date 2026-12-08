# CapiTexto

Processador de textos gratuito, leve, 100% offline e em Rust feito para o Brasil — compatível com `.docx`, `.odt`, `.rtf`, `.md` e exportação nativa em PDF.

Baseado no projeto open-source [storytold/wordcraft](https://github.com/storytold/wordcraft) (licenciado sob MIT OR Apache-2.0), o **CapiTexto** traz identidade brasileira (com a capivara como mascote) e ferramentas nativas para estudantes, escritórios e concurseiros.

## Diferenciais Brasileiros

* **Padrão Brasil de fábrica:** interface e correção em `pt-BR` (via `craft-i18n`) e papel **A4**.
* **Aba exclusiva `Brasil & ABNT` no Ribbon:**
  * **Aplicar ABNT (NBR 14724)** com 1 clique: margens 3/3/2/2 cm, A4, fonte 12 pt, espaçamento 1,5, recuo de parágrafo 1,25 cm e numeração superior direita.
  * **Citação Direta > 3 linhas (NBR 10520):** recuo esquerdo de 4 cm, espaçamento simples e alinhamento justificado.
  * **Citação NBR 10520 & Referência NBR 6023:** inserção rápida no padrão acadêmico brasileiro.
  * **Valor por Extenso (`R$`):** converte automaticamente valores selecionados (ex.: `R$ 1.500,50` → `R$ 1.500,50 (um mil e quinhentos reais e cinquenta centavos)`).
  * **CPF / CNPJ / CEP:** formata e valida dígitos verificadores oficiais (módulo 11).
  * **Modo Redação ENEM / Concursos:** contador real de linhas do layout com limite de **30 linhas**.
* **4 Templates Nativos Brasileiros:** Trabalho Acadêmico ABNT, Ofício, Contrato de Prestação de Serviços e Currículo BR.
* **Atalhos do Word Brasil:** `Ctrl+N` (negrito), `Ctrl+S` (sublinhado), `Ctrl+B` (salvar), `Ctrl+T` (selecionar tudo), `Ctrl+L` (localizar), `Ctrl+U` (substituir), `Ctrl+O` (novo) e `Ctrl+A` (abrir).

## Como compilar localmente

```powershell
# 1. Clone também o catálogo de traduções na revisão de craft-i18n.rev
git clone https://github.com/storytold/craft-i18n.git ..\craft-i18n
git -C ..\craft-i18n checkout (Get-Content craft-i18n.rev -Raw).Trim()

# 2. Compile e execute
$env:CRAFT_I18N_DIR = (Resolve-Path ..\craft-i18n).Path
cargo run --release -p wordcraft
```

> **Build automático na nuvem:** o workflow [build-capitexto.yml](.github/workflows/build-capitexto.yml) compila `CapiTexto.exe` automaticamente no GitHub Actions.

## Licença e Créditos

Licenciado sob **MIT OR Apache-2.0**, preservando integralmente os créditos e avisos do projeto upstream [storytold/wordcraft](https://github.com/storytold/wordcraft) (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ATTRIBUTION.md`).
