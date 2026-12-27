//! Intestazione comune di tutte le finestre (regola 3.8 di `97_REGOLE\REGOLE.md`), sopra le schede:
//!
//! 1. **titolo e posizione dentro la casella della ricerca** (utente, 2026-12-20), quando è vuota e non si scrive:
//!    programma, profilo e in quale menu e micro ci si trova (`RUST_PROJECT › 05_COND › 05_ANAG`); all'apertura,
//!    o dopo aver svuotato la casella del menu, vale [`BASE`] (`RUST_PROJECT`);
//! 2. **ricerca nella pagina** (utente, 2026-12-22): solo nelle tabelle della pagina aperta, su tutte le colonne, per
//!    parti di parola; i menu si cercano con la casella del menu ad albero;
//! 3. **barra dei pulsanti**: export XLS, PDF, cartella, più i pulsanti propri del micro scelto.
//!
//! I pezzi grafici vengono da `egui_custom` (in sola lettura, regola 7.4): `search_field` per la
//! ricerca, `toolbar_button` per i pulsanti.

use egui_custom::egui::{self, Color32, Id, Ui};
use egui_custom::prelude::{SEARCH_FIELD_HEIGHT, search_field, toolbar_button};
use egui_custom::style::Palette;

/// Valore della label quando non è scelto niente (apertura o casella del menu svuotata).
pub const BASE: &str = "RUST_PROJECT";
/// Separatore tra i pezzi della posizione nella label.
pub const SEPARATORE: &str = " › ";
/// Larghezza minima della casella della ricerca.
const LARGHEZZA_RICERCA: f32 = 420.0;

/// Testo della label della posizione: [`BASE`] seguito dai pezzi del percorso (`RUST_PROJECT › 05_COND › 05_ANAG`).
pub fn testo_posizione(percorso: &[&str]) -> String {
    std::iter::once(BASE)
        .chain(percorso.iter().copied())
        .collect::<Vec<_>>()
        .join(SEPARATORE)
}

/// Titolo mostrato nella casella della ricerca quando è vuota e non si sta scrivendo (utente, 2026-12-20):
/// la casella fa da titolo e da ricerca, senza una riga propria per il titolo.
#[derive(Debug, Clone, Copy)]
pub struct Titolo<'a> {
    /// Nome del programma (per esempio `PROGRAMMA GENERALE`).
    pub programma: &'a str,
    /// Profilo di compilazione: `debug` in colore di avviso, gli altri (`release`) in colore di successo.
    pub profilo: &'a str,
    /// Pezzi della posizione dopo [`BASE`] (`["04_CASA"]`); vuoto all'apertura.
    pub percorso: &'a [&'a str],
    /// Descrizione della voce scelta, accanto alla posizione.
    pub descrizione: &'a str,
    /// Colore del progetto, per il quadratino e la cornice; senza, il colore d'accento.
    pub colore: Option<Color32>,
}

/// Disegna `titolo` dentro `campo` (il rettangolo della casella), con una cornice del colore del progetto.
fn disegna_titolo(ui: &Ui, campo: egui::Rect, titolo: &Titolo) {
    let palette = Palette::of(ui);
    let colore = titolo.colore.unwrap_or(palette.accent);
    let profilo = if titolo.profilo == "debug" {
        palette.warning
    } else {
        palette.success
    };
    // pezzi del titolo: (testo, grandezza, colore)
    let pezzi = [
        ("  ".to_owned(), 14.0, palette.text),
        (format!("{} ", titolo.programma), 15.0, palette.accent),
        (format!("{}   ", titolo.profilo), 12.0, profilo),
        ("■ ".to_owned(), 16.0, colore),
        (
            format!("{}  ", testo_posizione(titolo.percorso)),
            17.0,
            palette.text,
        ),
        (titolo.descrizione.to_owned(), 13.0, palette.secondary_text),
    ];
    let mut job = egui::text::LayoutJob::default();
    for (testo, grandezza, c) in pezzi {
        job.append(
            &testo,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(grandezza),
                color: c,
                valign: egui::Align::Center,
                ..Default::default()
            },
        );
    }
    job.wrap.max_width = campo.width();
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    // dopo la lente della casella, centrato in altezza
    let inizio = egui::pos2(
        campo.left() + 34.0,
        campo.center().y - galley.size().y / 2.0,
    );
    let pittore = ui.painter().with_clip_rect(campo.shrink(2.0));
    pittore.galley(inizio, galley, palette.text);
    pittore.rect_stroke(
        campo,
        10.0,
        egui::Stroke::new(2.0, colore),
        egui::StrokeKind::Inside,
    );
}

/// Riga dell'intestazione: `prima` a sinistra (per esempio [`pulsanti_azioni`]), poi la casella della ricerca, che da
/// vuota fa da `titolo`. La ricerca vale **solo per le tabelle della pagina aperta** (utente, 2026-12-22), non per i
/// menu: `testo` è quello che si sta cercando nella pagina, `None` se la pagina non ha tabelle (la casella è spenta).
/// Restituisce il testo nuovo quando cambia; doppio clic: svuota.
pub fn ricerca_pagina(
    ui: &mut Ui,
    testo: Option<&str>,
    titolo: &Titolo,
    prima: impl FnOnce(&mut Ui),
) -> Option<String> {
    let id = Id::unique("lib_egui_ricerca_pagina");
    let attiva = testo.is_some();
    let mut scritto = testo.unwrap_or_default().to_owned();
    ui.horizontal(|ui| {
        prima(ui);
        // il titolo si vede finché non si scrive: il suggerimento serve solo con il cursore dentro
        let mostra_titolo = scritto.is_empty() && !(attiva && ui.memory(|m| m.has_focus(id)));
        let suggerimento = if mostra_titolo {
            ""
        } else {
            "Cerca nella tabella di questa pagina (anche parti di parola)"
        };
        let larghezza = ui.available_width().max(LARGHEZZA_RICERCA);
        let casella = ui
            .add_enabled_ui(attiva, |ui| {
                search_field(
                    ui,
                    &mut scritto,
                    id,
                    suggerimento,
                    larghezza,
                    SEARCH_FIELD_HEIGHT,
                )
            })
            .inner;
        if mostra_titolo {
            disegna_titolo(ui, casella.response.rect, titolo);
        }
        let risposta = casella
            .inner
            .on_hover_text(
                "Cerca in tutte le colonne della tabella aperta; per una colonna sola c'è il suo campo filtro.\nDoppio clic: svuota.",
            )
            .on_disabled_hover_text("Questa pagina non ha tabelle in cui cercare");
        if risposta.double_clicked() {
            scritto.clear();
        }
    });
    testo.filter(|t| *t != scritto).map(|_| scritto)
}

/// Pulsante della barra, proprio di un micro (si aggiunge quando quel micro è scelto).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PulsanteMicro {
    /// Chiave restituita quando si preme (la interpreta il programma).
    pub chiave: &'static str,
    /// Icona.
    pub icona: &'static str,
    /// Titolo sotto l'icona e aiuto.
    pub titolo: &'static str,
}

/// Azione scelta nella barra dei pulsanti.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Azione {
    /// Esporta in Excel i dati della scheda aperta.
    Xls,
    /// Esporta in PDF i dati della scheda aperta.
    Pdf,
    /// Apre la cartella della voce scelta.
    Cartella,
    /// Pulsante proprio del micro, con la sua chiave.
    Micro(&'static str),
}

/// Barra dei pulsanti: XLS, PDF, cartella e, dopo un separatore, i pulsanti del micro scelto.
/// `pdf_pronto = false` mostra il PDF spento, con l'aiuto che dice perché.
pub fn barra_azioni(ui: &mut Ui, del_micro: &[PulsanteMicro], pdf_pronto: bool) -> Option<Azione> {
    ui.horizontal_wrapped(|ui| pulsanti_azioni(ui, del_micro, pdf_pronto))
        .inner
}

/// I pulsanti di [`barra_azioni`] disegnati nella riga in corso, senza una riga propria (si usano con
/// [`ricerca_pagina`], a sinistra della ricerca).
pub fn pulsanti_azioni(
    ui: &mut Ui,
    del_micro: &[PulsanteMicro],
    pdf_pronto: bool,
) -> Option<Azione> {
    let palette = Palette::of(ui);
    let mut azione = None;
    if toolbar_button(ui, "▦", "XLS", palette.success, false)
        .on_hover_text("Esporta in Excel i dati della scheda aperta")
        .clicked()
    {
        azione = Some(Azione::Xls);
    }
    let pdf = ui
        .add_enabled_ui(pdf_pronto, |ui| {
            toolbar_button(ui, "📄", "PDF", palette.error, false)
        })
        .inner;
    let pdf = if pdf_pronto {
        pdf.on_hover_text("Esporta in PDF i dati della scheda aperta")
    } else {
        pdf.on_disabled_hover_text("PDF da fare: manca ancora la libreria per scriverlo")
    };
    if pdf.clicked() {
        azione = Some(Azione::Pdf);
    }
    if toolbar_button(ui, "📁", "Cartella", palette.warning, false)
        .on_hover_text("Apri la cartella della voce scelta")
        .clicked()
    {
        azione = Some(Azione::Cartella);
    }
    if !del_micro.is_empty() {
        ui.separator();
        for p in del_micro {
            if toolbar_button(ui, p.icona, p.titolo, palette.accent, false)
                .on_hover_text(p.titolo)
                .clicked()
            {
                azione = Some(Azione::Micro(p.chiave));
            }
        }
    }
    azione
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn posizione_parte_da_rust_project() {
        assert_eq!(testo_posizione(&[]), "RUST_PROJECT");
        assert_eq!(
            testo_posizione(&["05_COND", "05_ANAG"]),
            "RUST_PROJECT › 05_COND › 05_ANAG"
        );
    }

    /// Clic nella casella e testo scritto: restituisce l'ultimo testo cercato nella pagina.
    fn clic_e_scrivi(partenza: Option<&str>, testo: &str) -> Option<String> {
        let ctx = egui::Context::default();
        let titolo = Titolo {
            programma: "PROVA",
            profilo: "debug",
            percorso: &[],
            descrizione: "",
            colore: None,
        };
        let mut cercato = partenza.map(str::to_owned);
        let p = egui::pos2(300.0, 20.0);
        let premi = |pressed| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for eventi in [
            vec![],
            vec![egui::Event::PointerMoved(p), premi(true)],
            vec![premi(false)],
            vec![egui::Event::Text(testo.to_owned())],
            vec![],
        ] {
            let ingresso = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1200.0, 400.0),
                )),
                events: eventi,
                ..Default::default()
            };
            let uscita = ctx.run_ui(ingresso, |ui| {
                if let Some(nuovo) = ricerca_pagina(ui, cercato.as_deref(), &titolo, |_| {}) {
                    cercato = Some(nuovo);
                }
            });
            uscita.drop_without_applying_deltas();
        }
        cercato
    }

    #[test]
    fn la_ricerca_vale_solo_per_una_pagina_con_tabelle() {
        assert_eq!(clic_e_scrivi(Some(""), "roma").as_deref(), Some("roma"));
        assert_eq!(clic_e_scrivi(None, "roma"), None, "senza tabelle è spenta");
    }
}
