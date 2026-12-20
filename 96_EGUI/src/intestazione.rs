//! Intestazione comune di tutte le finestre (regola 3.8 di `97_REGOLE\REGOLE.md`), sopra le schede:
//!
//! 1. **titolo e posizione dentro la casella della ricerca** (utente, 2026-12-20), quando è vuota e non si scrive:
//!    programma, profilo e in quale menu e micro ci si trova (`RUST_PROJECT › 05_COND › 05_ANAG`); all'apertura,
//!    o dopo aver svuotato la casella del menu, vale [`BASE`] (`RUST_PROJECT`);
//! 2. **ricerca generale** su tutti i campi delle voci (codice, titolo, descrizione, cartella, ...), per parti di
//!    parola, combinata con la categoria: TUTTO, MENU, FUNZIONI, STAMPE;
//! 3. **barra dei pulsanti**: export XLS, PDF, cartella, più i pulsanti propri del micro scelto.
//!
//! I pezzi grafici vengono da `egui_custom` (in sola lettura, regola 7.4): `search_field` e `SearchWords` per la
//! ricerca, `segmented_control` per la categoria, `toolbar_button` per i pulsanti.

use egui_custom::egui::{self, Color32, Id, RichText, ScrollArea, Ui};
use egui_custom::prelude::{
    SEARCH_FIELD_HEIGHT, SearchWords, normalize_for_search, search_field, segmented_control,
    toolbar_button,
};
use egui_custom::style::Palette;

/// Valore della label quando non è scelto niente (apertura o casella del menu svuotata).
pub const BASE: &str = "RUST_PROJECT";
/// Separatore tra i pezzi della posizione nella label.
pub const SEPARATORE: &str = " › ";
/// Massimo di risultati mostrati sotto la ricerca generale.
const MAX_RISULTATI: usize = 15;
/// Larghezza minima della casella della ricerca generale.
const LARGHEZZA_RICERCA: f32 = 420.0;
/// Spazio lasciato a destra della casella con il titolo, per il selettore TUTTO, MENU, FUNZIONI, STAMPE.
const LARGHEZZA_CATEGORIE: f32 = 340.0;

/// Categoria di una voce della ricerca generale (e filtro scelto dall'utente).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Categoria {
    /// Nessun filtro: tutte le categorie.
    #[default]
    Tutto,
    /// Voci del menu ad albero: livelli, micro, documenti.
    Menu,
    /// Funzioni che si avviano (script, operazioni dei micro).
    Funzioni,
    /// Stampe dei micro.
    Stampe,
}

impl Categoria {
    /// Le scelte del selettore, nell'ordine in cui si vedono.
    pub const SCELTE: [(Self, &'static str); 4] = [
        (Self::Tutto, "TUTTO"),
        (Self::Menu, "MENU"),
        (Self::Funzioni, "FUNZIONI"),
        (Self::Stampe, "STAMPE"),
    ];

    /// Il filtro `self` lascia passare una voce della categoria `voce` (TUTTO lascia passare tutto).
    pub fn comprende(self, voce: Self) -> bool {
        self == Self::Tutto || self == voce
    }

    /// Icona della categoria, davanti a ogni risultato.
    pub const fn icona(self) -> &'static str {
        match self {
            Self::Tutto => "★",
            Self::Menu => "☰",
            Self::Funzioni => "⚙",
            Self::Stampe => "🖶",
        }
    }
}

/// Una voce che la ricerca generale può trovare.
#[derive(Debug, Clone, PartialEq)]
pub struct Voce {
    /// Identificativo restituito quando la voce si sceglie (per il menu: l'id del nodo).
    pub id: String,
    /// Titolo mostrato.
    pub titolo: String,
    /// Descrizione mostrata accanto al titolo.
    pub descrizione: String,
    /// Categoria della voce.
    pub categoria: Categoria,
    /// Tutti i campi uniti e normalizzati (minuscole, senza accenti): qui cerca la ricerca.
    ricerca: String,
}

impl Voce {
    /// Voce con i suoi campi; `altri_campi` (cartella, crate, stato, ...) servono solo alla ricerca.
    pub fn nuova(
        id: &str,
        titolo: &str,
        descrizione: &str,
        categoria: Categoria,
        altri_campi: &[&str],
    ) -> Self {
        // un campo per riga: una parola non si trova mai a cavallo di due campi
        let mut tutti = vec![id, titolo, descrizione];
        tutti.extend_from_slice(altri_campi);
        Self {
            id: id.to_owned(),
            titolo: titolo.to_owned(),
            descrizione: descrizione.to_owned(),
            categoria,
            ricerca: normalize_for_search(&tutti.join("\n")),
        }
    }
}

/// Stato della ricerca generale: testo, categoria scelta, riga evidenziata.
#[derive(Debug, Default)]
pub struct StatoRicerca {
    /// Testo cercato.
    pub testo: String,
    /// Categoria scelta nel selettore.
    pub categoria: Categoria,
    /// Riga evidenziata nell'elenco dei risultati (frecce su e giù, Invio la sceglie).
    pub evidenziato: usize,
}

/// Le voci che corrispondono a testo e categoria (tutte le parole, in qualunque campo, in qualunque ordine).
/// Con il testo vuoto non trova niente: l'elenco dei risultati compare solo quando si scrive.
pub fn cerca<'a>(voci: &'a [Voce], testo: &str, categoria: Categoria) -> Vec<&'a Voce> {
    let parole = SearchWords::new(testo);
    if parole.is_empty() {
        return Vec::new();
    }
    voci.iter()
        .filter(|v| categoria.comprende(v.categoria) && parole.matches_normalized(&v.ricerca))
        .collect()
}

/// Testo della label della posizione: [`BASE`] seguito dai pezzi del percorso (`RUST_PROJECT › 05_COND › 05_ANAG`).
pub fn testo_posizione(percorso: &[&str]) -> String {
    std::iter::once(BASE)
        .chain(percorso.iter().copied())
        .collect::<Vec<_>>()
        .join(SEPARATORE)
}

/// Titolo mostrato nella casella della ricerca generale quando è vuota e non si sta scrivendo (utente, 2026-12-20):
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

/// Ricerca generale: casella e selettore della categoria sulla stessa riga, sotto l'elenco dei risultati.
/// Restituisce la voce scelta (clic su un risultato, o Invio sulla riga evidenziata). Doppio clic nella casella:
/// la svuota.
pub fn ricerca_generale<'a>(
    ui: &mut Ui,
    stato: &mut StatoRicerca,
    voci: &'a [Voce],
) -> Option<&'a Voce> {
    ricerca_generale_con(ui, stato, voci, None, |_| {})
}

/// Come [`ricerca_generale`], con `prima` disegnato all'inizio della stessa riga (per esempio i pulsanti di
/// [`pulsanti_azioni`]) e, se c'è, `titolo` dentro la casella quando è vuota e non si scrive: una riga sola per
/// pulsanti, titolo, ricerca e categoria, più spazio per schede e griglia. La casella si allarga fino alle categorie.
pub fn ricerca_generale_con<'a>(
    ui: &mut Ui,
    stato: &mut StatoRicerca,
    voci: &'a [Voce],
    titolo: Option<&Titolo>,
    prima: impl FnOnce(&mut Ui),
) -> Option<&'a Voce> {
    let palette = Palette::of(ui);
    let mut categoria_cambiata = false;
    let id = Id::unique("lib_egui_ricerca_generale");
    let testo = ui
        .horizontal(|ui| {
            prima(ui);
            // con il titolo la casella è vuota finché non si scrive: il suggerimento serve solo con il cursore dentro
            let mostra_titolo = titolo.is_some()
                && stato.testo.is_empty()
                && !ui.memory(|m| m.has_focus(id));
            let suggerimento = if mostra_titolo {
                ""
            } else {
                "Cerca in tutti i campi (anche parti di parola)"
            };
            let larghezza = if titolo.is_some() {
                (ui.available_width() - LARGHEZZA_CATEGORIE).max(LARGHEZZA_RICERCA)
            } else {
                LARGHEZZA_RICERCA
            };
            let risposta = search_field(
                ui,
                &mut stato.testo,
                id,
                suggerimento,
                larghezza,
                SEARCH_FIELD_HEIGHT,
            );
            if let Some(t) = titolo.filter(|_| mostra_titolo) {
                disegna_titolo(ui, risposta.response.rect, t);
            }
            categoria_cambiata = segmented_control(ui, &mut stato.categoria, &Categoria::SCELTE);
            risposta.inner
        })
        .inner
        .on_hover_text("Cerca in codice, titolo, descrizione, cartella e stato di ogni voce.\nDoppio clic: svuota.");
    if testo.double_clicked() {
        stato.testo.clear();
        return None;
    }
    if testo.changed() || categoria_cambiata {
        stato.evidenziato = 0;
    }
    if SearchWords::new(&stato.testo).is_empty() {
        return None;
    }
    let trovati = cerca(voci, &stato.testo, stato.categoria);
    let righe = trovati.len().min(MAX_RISULTATI);
    if testo.has_focus() {
        let (giu, su) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::ArrowUp),
            )
        });
        if giu {
            stato.evidenziato += 1;
        }
        if su {
            stato.evidenziato = stato.evidenziato.saturating_sub(1);
        }
    }
    stato.evidenziato = stato.evidenziato.min(righe.saturating_sub(1));
    if testo.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
        return trovati.get(stato.evidenziato).copied();
    }
    let mut scelta = None;
    egui::Frame::group(ui.style())
        .fill(palette.section)
        .show(ui, |ui| {
            if trovati.is_empty() {
                let motivo = if stato.categoria == Categoria::Stampe {
                    "nessuna stampa: si aggiungono con i micro"
                } else {
                    "nessun risultato"
                };
                ui.label(RichText::new(motivo).color(palette.secondary_text));
                return;
            }
            ui.label(
                RichText::new(format!("{} risultati", trovati.len()))
                    .small()
                    .color(palette.secondary_text),
            );
            ScrollArea::vertical()
                .id_salt("lib_egui_risultati_generali")
                .max_height(200.0)
                .show(ui, |ui| {
                    for (i, voce) in trovati.iter().take(MAX_RISULTATI).enumerate() {
                        let etichetta = format!(
                            "{}  {}  —  {}",
                            voce.categoria.icona(),
                            voce.titolo,
                            voce.descrizione
                        );
                        let riga = ui
                            .add(egui::Button::selectable(i == stato.evidenziato, etichetta).wrap())
                            .on_hover_text(&voce.id);
                        if riga.clicked() {
                            scelta = Some(*voce);
                        }
                    }
                    if trovati.len() > MAX_RISULTATI {
                        ui.label(
                            RichText::new("... scrivi di più per restringere")
                                .small()
                                .color(palette.secondary_text),
                        );
                    }
                });
        });
    scelta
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
/// [`ricerca_generale_con`], a sinistra della ricerca).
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

    fn voci() -> Vec<Voce> {
        vec![
            Voce::nuova(
                "05_COND/05_ANAG",
                "05_ANAG",
                "Anagrafica: condomini, soggetti",
                Categoria::Menu,
                &["cond_anag"],
            ),
            Voce::nuova(
                "_s_aggiorna",
                "AGGIORNA ACCESS → SQLITE",
                "copia i dati",
                Categoria::Funzioni,
                &[],
            ),
            Voce::nuova(
                "04_CASA/04_TARI",
                "04_TARI",
                "Rate TARI",
                Categoria::Menu,
                &["casa_tari"],
            ),
        ]
    }

    #[test]
    fn parti_di_parola_in_tutti_i_campi() {
        let v = voci();
        assert_eq!(cerca(&v, "anag", Categoria::Tutto).len(), 1, "nel titolo");
        assert_eq!(
            cerca(&v, "sogg cond", Categoria::Tutto).len(),
            1,
            "due parole, qualunque ordine"
        );
        assert_eq!(
            cerca(&v, "casa_tari", Categoria::Tutto).len(),
            1,
            "in un altro campo"
        );
        assert_eq!(
            cerca(&v, "SQLITE", Categoria::Tutto).len(),
            1,
            "senza maiuscole"
        );
    }

    #[test]
    fn la_categoria_restringe() {
        let v = voci();
        assert_eq!(cerca(&v, "a", Categoria::Tutto).len(), 3);
        assert_eq!(cerca(&v, "a", Categoria::Menu).len(), 2);
        assert_eq!(cerca(&v, "a", Categoria::Funzioni).len(), 1);
        assert!(cerca(&v, "a", Categoria::Stampe).is_empty());
    }

    #[test]
    fn testo_vuoto_nessun_risultato() {
        assert!(cerca(&voci(), "   ", Categoria::Tutto).is_empty());
    }

    #[test]
    fn posizione_parte_da_rust_project() {
        assert_eq!(testo_posizione(&[]), "RUST_PROJECT");
        assert_eq!(
            testo_posizione(&["05_COND", "05_ANAG"]),
            "RUST_PROJECT › 05_COND › 05_ANAG"
        );
    }
}
