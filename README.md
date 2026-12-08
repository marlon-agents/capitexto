# CapiTexto

<p align="center">
  <img src="assets/app-icon/wordcraft.svg" alt="Ícone do CapiTexto" width="92" />
</p>

<p align="center">
  <strong>O processador de textos brasileiro em Rust — gratuito, 100% offline, compatível com <code>.docx</code> e pronto para ABNT.</strong>
</p>

<p align="center">
  <a href="https://marlon-agents.github.io/capitexto/"><strong>🌐 Landing Page Oficial</strong></a> ·
  <a href="https://github.com/marlon-agents/capitexto/releases/latest"><strong>⬇ Baixar CapiTexto Desktop (Windows .exe)</strong></a> ·
  <a href="https://github.com/marlon-agents/capitexto/actions"><strong>⚙️ Builds (GitHub Actions)</strong></a>
</p>

## 🖥️ Visão Geral Desktop (Interface + Vídeo ao Vivo)

<table>
  <tr>
    <th align="center" width="50%">📸 Interface Desktop (Aba Brasil &amp; ABNT)</th>
    <th align="center" width="50%">🎬 Demonstração ao Vivo (Clique para 60 FPS + Áudio PT-BR)</th>
  </tr>
  <tr>
    <td align="center">
      <a href="https://marlon-agents.github.io/capitexto/">
        <img src="site/preview.jpg" alt="Interface Desktop do CapiTexto com aba Brasil & ABNT" width="100%" />
      </a>
    </td>
    <td align="center">
      <a href="https://marlon-agents.github.io/capitexto/#video-demo">
        <img src="site/demo-capitexto-preview.gif" alt="Demonstração ao vivo do CapiTexto Desktop aplicando ABNT, Citação 4 cm, R$ por Extenso, CPF e ENEM" width="100%" />
      </a>
    </td>
  </tr>
  <tr>
    <td align="center">
      <sub>Aba exclusiva <strong>Brasil &amp; ABNT</strong>, régua em cm, papel A4 e barra de status PT-BR.</sub>
    </td>
    <td align="center">
      <sub>
        <a href="https://marlon-agents.github.io/capitexto/#video-demo"><strong>▶ Assistir com Áudio PT-BR</strong></a> ·
        <a href="site/demo-capitexto.mp4"><strong>⬇ MP4 16:9 (60 FPS)</strong></a> ·
        <a href="site/demo-capitexto-vertical.mp4"><strong>📱 MP4 9:16 Vertical</strong></a>
      </sub>
    </td>
  </tr>
</table>

---

Baseado no projeto open-source [storytold/wordcraft](https://github.com/storytold/wordcraft) (licenciado sob MIT OR Apache-2.0), o **CapiTexto** traz identidade brasileira (com a capivara como mascote) e ferramentas nativas para estudantes, escritórios, advogados e concurseiros.

## Diferenciais Brasileiros

* **Padrão Brasil de fábrica:** interface e correção em `pt-BR` (via `craft-i18n`) e papel **A4**.
* **Aba exclusiva `Brasil & ABNT` no Ribbon:**
  * **Aplicar ABNT (NBR 14724)** com 1 clique: margens 3/3/2/2 cm, A4, fonte 12 pt, espaçamento 1,5, recuo de parágrafo 1,25 cm e numeração superior direita.
  * **Citação Direta > 3 linhas (NBR 10520):** recuo esquerdo de 4 cm, espaçamento simples e alinhamento justificado.
  * **Citação NBR 10520 & Referência NBR 6023:** inserção rápida no padrão acadêmico brasileiro.
  * **Valor por Extenso (`R$`):** converte automaticamente valores selecionados (ex.: `R$ 1.500,50` → `R$ 1.500,50 (um mil e quinhentos reais e cinquenta centavos)`).
  * **CPF / CNPJ / CEP:** formata e valida dígitos verificadores oficiais (módulo 11).
  * **Modo Redação ENEM / Concursos:** contador real de linhas do layout com limite de **30 linhas**.
* **4 Templates Nativos Brasileiros (A4):** Trabalho Acadêmico ABNT, Ofício, Contrato de Prestação de Serviços e Currículo BR.
* **Atalhos do Word Brasil por padrão:** `Ctrl+N` (negrito), `Ctrl+S` (sublinhado), `Ctrl+B` (salvar), `Ctrl+T` (selecionar tudo), `Ctrl+L` (localizar), `Ctrl+U` (substituir), `Ctrl+O` (novo) e `Ctrl+A` (abrir).

## Download Desktop (Windows)

Acesse a página de [**Releases**](https://github.com/marlon-agents/capitexto/releases/latest) e baixe **`CapiTexto.exe`** (ou `CapiTexto-Windows-x64.zip`). Não precisa de instalador, conta ou internet.

## Como compilar localmente

```powershell
# 1. Clone o catálogo de traduções na revisão de craft-i18n.rev
git clone https://github.com/storytold/craft-i18n.git ..\craft-i18n
git -C ..\craft-i18n checkout (Get-Content craft-i18n.rev -Raw).Trim()

# 2. Compile e execute
$env:CRAFT_I18N_DIR = (Resolve-Path ..\craft-i18n).Path
cargo run --release -p wordcraft
```

## Licença e Créditos

Licenciado sob **MIT OR Apache-2.0**, preservando integralmente os créditos e avisos do projeto upstream [storytold/wordcraft](https://github.com/storytold/wordcraft) (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ATTRIBUTION.md`).
