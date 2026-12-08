use craft::keymap::CommandRef;
use craft::menu::ribbon::{RibbonGroup, RibbonRow};
use craft::ui::buttons::{Arrangement, Button};
use craft::ui::contract::{Gap, Props as _, Show as _, ShowContainer as _};
use craft::ui::layout_components::Stack;

use super::{WordApp, json};

/// Aba exclusiva do CapiTexto: "Brasil & ABNT".
pub(super) fn br(row: &mut RibbonRow<'_>, _app: &mut WordApp) {
    row.group(RibbonGroup::new("br.abnt", "ABNT NBR 14724".to_string(), crate::icons::spec("spelling")), |ui| {
        Button::command(CommandRef::new("br.applyAbnt"))
            .label("Aplicar\nABNT".to_string())
            .icon(crate::icons::spec("spelling"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            Button::command(CommandRef::new("br.abntLongQuote"))
                .label("Citação 4 cm".to_string())
                .icon(crate::icons::spec("thesaurus"))
                .show(ui);
            Button::command(CommandRef::new("br.insertAbntCitation"))
                .label("Citação NBR 10520".to_string())
                .icon(crate::icons::spec("wordCount"))
                .show(ui);
            Button::command(CommandRef::new("br.insertAbntReference"))
                .label("Referência NBR 6023".to_string())
                .icon(crate::icons::spec("language"))
                .show(ui);
        });
    });

    row.group(RibbonGroup::new("br.office", "Escritório BR".to_string(), crate::icons::spec("wordCount")), |ui| {
        Button::command(CommandRef::new("br.valorPorExtenso"))
            .label("R$ por\nExtenso".to_string())
            .icon(crate::icons::spec("wordCount"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        Button::command(CommandRef::new("br.formatBrId"))
            .label("CPF / CNPJ\n/ CEP".to_string())
            .icon(crate::icons::spec("spelling"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            Button::command(CommandRef::with_params("file.new", json!({"template": "abnt"})))
                .label("Novo Trabalho ABNT".to_string())
                .icon(crate::icons::spec("language"))
                .show(ui);
            Button::command(CommandRef::with_params("file.new", json!({"template": "oficio"})))
                .label("Novo Ofício".to_string())
                .icon(crate::icons::spec("language"))
                .show(ui);
            Button::command(CommandRef::with_params("file.new", json!({"template": "contrato"})))
                .label("Novo Contrato".to_string())
                .icon(crate::icons::spec("language"))
                .show(ui);
        });
    });

    row.group(RibbonGroup::new("br.concursos", "Concursos".to_string(), crate::icons::spec("wordCount")), |ui| {
        Button::command(CommandRef::new("br.enemStatus"))
            .label("Modo Redação\n(30 linhas)".to_string())
            .icon(crate::icons::spec("wordCount"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
}
