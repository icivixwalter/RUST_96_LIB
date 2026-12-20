//! Tabella a griglia **valida per tutti i progetti**, come il foglio dati di Access (regola 3.8.10):
//!
//! ```text
//!  [ Record: << < [ 34 ] di 209 > >| >>   Nessun filtro   -  14  +   ☰ Colonne  VISUALIZZA_TUTTO   🔒 ]
//!  ◢ | ID ▾ | NOME ▲ ▾ | NOTE ▾ |                       <- clic sul titolo: colonna; ▾ ordina e filtra
//!  ▮ | 1    | ...       |        |                       <- righe bianche e grigie, selettore giallo
//!  ✱ | (Nuovo)                                          <- riga del record nuovo
//!  [ Record: << < [ 34 ] di 209 > >| >> ]
//! ```
//!
//! - Navigatore in alto e in basso, nel margine grigio: `<<` primo, `<` precedente, contatore, `>` successivo, `>|`
//!   ultimo, `>>` **record nuovo vuoto**.
//! - Clic su una cella: diventa la cella attiva (colore diverso, bordo rosso) e il record corrente (azzurro); se i dati
//!   si modificano entra in modifica con il testo tutto selezionato (Invio conferma, Esc annulla). Frecce su e giù:
//!   record precedente e successivo, nella stessa colonna. **Frecce destra e sinistra: campo successivo e precedente
//!   dello stesso record** (dopo l'ultimo campo il record successivo), che resta pronto per la modifica con il testo
//!   tutto selezionato; dopo che si è scritto nel campo muovono il cursore nel testo (come Access, regola 3.8.10).
//!   **Fine e Home:** ultimo e primo campo del record; **Ctrl+Fine e Ctrl+Home:** ultimo campo dell'ultimo record e
//!   primo campo del primo record (stesse condizioni delle frecce).
//! - Clic sul titolo di una colonna: seleziona la colonna; si trascina su un altro titolo per spostarla.
//!   Angolo in alto a sinistra: seleziona tutto. Ctrl+C copia la selezione (si incolla in Excel).
//! - Menu ▾ di ogni colonna: ordina dalla A alla Z e dalla Z alla A (segno rosso sul titolo), filtro di testo anche
//!   parziale, elenco dei valori con le spunte, sposta a sinistra o a destra, nascondi, larghezza automatica.
//! - Bordo destro del titolo: si trascina per la larghezza; doppio clic = larghezza automatica.
//! - Testata: `-` e `+` per il carattere (con un minimo), ☰ Colonne apre la finestra delle viste (`viste`).
//! - **Sola lettura:** se i dati dicono [`DatiGriglia::sola_lettura`] (per esempio le tabelle copiate da Access,
//!   regola 6.2.1) la griglia non modifica e non aggiunge: il lucchetto 🔒 nella testata dice perché.
//! - Anche con molte righe (decine di migliaia) si disegnano solo quelle visibili (`show_rows`).
//!
//! Ogni progetto dà i suoi dati implementando [`DatiGriglia`] (in memoria, SQLite, ...): navigatore, filtri,
//! ordinamento, viste e disegno sono scritti una volta sola, qui. Per le prove c'è [`GrigliaInMemoria`].

mod stato;
mod viste;

pub use stato::{
    CARATTERE_INIZIALE, CARATTERE_MASSIMO, CARATTERE_MINIMO, Filtro, Selezione, Spostamento,
    StatoGriglia, VISTA_TUTTO, Verso, Vista,
};
pub use viste::imposta_file_viste;

use crate::colori::ColoriForm as Colori;
use base_err::{Errore, Risultato};
use egui_custom::egui::{
    self, Align2, CursorIcon, FontId, Id, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind,
    Ui, pos2, vec2,
};
use stato::LARGHEZZA_MINIMA;

/// Larghezza della colonna del selettore dei record (a sinistra).
const LARGHEZZA_SELETTORE: f32 = 24.0;
/// Larghezza della zona ▾ del titolo di una colonna.
const LARGHEZZA_MENU: f32 = 16.0;
/// Larghezza della zona del bordo destro del titolo che si trascina.
const LARGHEZZA_BORDO: f32 = 6.0;
/// Valori diversi al massimo nell'elenco a spunte del filtro.
const MAX_VALORI_FILTRO: usize = 2000;
/// Righe al massimo misurate per la larghezza automatica.
const MAX_RIGHE_MISURATE: usize = 3000;

/// Una colonna della griglia: titolo nell'intestazione e larghezza in pixel.
#[derive(Debug, Clone, PartialEq)]
pub struct Colonna {
    /// Titolo mostrato nell'intestazione.
    pub titolo: String,
    /// Larghezza in pixel.
    pub larghezza: f32,
}

impl Colonna {
    /// Colonna con titolo e larghezza.
    pub fn nuova(titolo: &str, larghezza: f32) -> Self {
        Self {
            titolo: titolo.to_owned(),
            larghezza,
        }
    }
}

/// I dati di una griglia: ogni progetto li implementa sulla sua fonte (memoria, SQLite, ...).
pub trait DatiGriglia {
    /// Le colonne, nell'ordine della tabella.
    fn colonne(&self) -> Vec<Colonna>;
    /// Quanti record ci sono.
    fn righe(&self) -> usize;
    /// Il testo della cella (`riga` e `colonna` partono da 0); vuoto se fuori dai limiti.
    fn cella(&self, riga: usize, colonna: usize) -> String;
    /// Aggiunge un record vuoto e restituisce la sua posizione.
    fn aggiungi(&mut self) -> Risultato<usize>;
    /// Elimina il record in posizione `riga`.
    fn elimina(&mut self, riga: usize) -> Risultato<()>;
    /// Nome della tabella: le viste delle colonne si salvano con questo nome (vuoto = viste non distinte).
    fn nome(&self) -> String {
        String::new()
    }
    /// `None` se i dati si modificano; altrimenti il motivo per cui la griglia è in sola lettura.
    fn sola_lettura(&self) -> Option<String> {
        Some("questa griglia non si modifica".to_owned())
    }
    /// Scrive il testo nella cella. Di base: errore (sola lettura).
    fn scrivi(&mut self, _riga: usize, _colonna: usize, _testo: &str) -> Risultato<()> {
        Err(Errore::nuovo(
            "lib_egui::griglia::scrivi #01#",
            "questa griglia non si modifica",
        ))
    }
    /// Numero che cambia quando cambiano i valori (non solo il numero di righe): la griglia ricalcola filtri e ordine.
    fn versione(&self) -> u64 {
        0
    }
}

/// Tutta la griglia (intestazione e righe) come file CSV per Excel: separatore `;`, BOM UTF-8, celle che sembrano
/// formule rese innocue (`excel_csv` di `egui_custom`). Excel lo apre con un doppio clic (pulsante XLS).
pub fn in_excel(dati: &dyn DatiGriglia) -> Vec<u8> {
    let colonne = dati.colonne();
    let mut righe = vec![colonne.iter().map(|c| c.titolo.clone()).collect::<Vec<_>>()];
    righe.extend((0..dati.righe()).map(|r| (0..colonne.len()).map(|c| dati.cella(r, c)).collect()));
    egui_custom::prelude::excel_csv(righe.iter().map(Vec::as_slice))
}

/// Come [`in_excel`], ma con quello che si vede: colonne della vista nel loro ordine, righe filtrate e ordinate.
pub fn in_excel_come_si_vede(dati: &dyn DatiGriglia, stato: &StatoGriglia) -> Vec<u8> {
    let colonne = dati.colonne();
    let mostrate = stato.vista.mostrate();
    let mut righe = vec![
        mostrate
            .iter()
            .map(|c| {
                colonne
                    .get(*c)
                    .map(|c| c.titolo.clone())
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>(),
    ];
    righe.extend(
        stato
            .indice()
            .iter()
            .map(|r| mostrate.iter().map(|c| dati.cella(*r, *c)).collect()),
    );
    egui_custom::prelude::excel_csv(righe.iter().map(Vec::as_slice))
}

/// Griglia con i dati in memoria: righe di testi. Per le prove e per i dati piccoli.
#[derive(Debug, Clone, Default)]
pub struct GrigliaInMemoria {
    /// Nome della tabella (per le viste).
    nome: String,
    /// Le colonne.
    colonne: Vec<Colonna>,
    /// Le righe: un testo per colonna.
    dati: Vec<Vec<String>>,
    /// Motivo della sola lettura; `None` = si modifica.
    bloccata: Option<String>,
    /// Cresce a ogni modifica di un valore.
    versione: u64,
}

impl GrigliaInMemoria {
    /// Griglia vuota con il nome e le colonne date.
    pub fn nuova(nome: &str, colonne: Vec<Colonna>) -> Self {
        Self {
            nome: nome.to_owned(),
            colonne,
            ..Self::default()
        }
    }

    /// Griglia con le righe date (un testo per colonna).
    pub fn con_righe(nome: &str, colonne: Vec<Colonna>, righe: &[&[&str]]) -> Self {
        let mut g = Self::nuova(nome, colonne);
        g.dati = righe
            .iter()
            .map(|r| r.iter().map(|c| (*c).to_owned()).collect())
            .collect();
        g
    }

    /// Mette la griglia in sola lettura, con il motivo.
    pub fn blocca(&mut self, motivo: &str) {
        self.bloccata = Some(motivo.to_owned());
    }

    /// Griglia di prova con `quante` righe numerate (codice, descrizione, importo, data), per provare navigatore,
    /// filtri e ordinamento con molti record.
    pub fn esempio(quante: usize) -> Self {
        let mut g = Self::nuova(
            "GRIGLIA_PROVA",
            vec![
                Colonna::nuova("Codice", 80.0),
                Colonna::nuova("Descrizione", 260.0),
                Colonna::nuova("Importo", 100.0),
                Colonna::nuova("Data", 100.0),
            ],
        );
        g.dati = (1..=quante)
            .map(|n| {
                vec![
                    format!("R{n:05}"),
                    format!("Record di prova numero {n}"),
                    format!("{},{:02}", n % 1000, n % 100),
                    format!("{:02}/{:02}/2026", n % 28 + 1, n % 12 + 1),
                ]
            })
            .collect();
        g
    }
}

impl DatiGriglia for GrigliaInMemoria {
    fn colonne(&self) -> Vec<Colonna> {
        self.colonne.clone()
    }

    fn righe(&self) -> usize {
        self.dati.len()
    }

    fn cella(&self, riga: usize, colonna: usize) -> String {
        self.dati
            .get(riga)
            .and_then(|r| r.get(colonna))
            .cloned()
            .unwrap_or_default()
    }

    fn aggiungi(&mut self) -> Risultato<usize> {
        self.dati.push(vec![String::new(); self.colonne.len()]);
        self.versione += 1;
        Ok(self.dati.len() - 1)
    }

    fn elimina(&mut self, riga: usize) -> Risultato<()> {
        if riga >= self.dati.len() {
            return Err(Errore::nuovo(
                "lib_egui::griglia::elimina #01#",
                format!("record {} non esiste (sono {})", riga + 1, self.dati.len()),
            ));
        }
        self.dati.remove(riga);
        self.versione += 1;
        Ok(())
    }

    fn nome(&self) -> String {
        self.nome.clone()
    }

    fn sola_lettura(&self) -> Option<String> {
        self.bloccata.clone()
    }

    fn scrivi(&mut self, riga: usize, colonna: usize, testo: &str) -> Risultato<()> {
        let cella = self
            .dati
            .get_mut(riga)
            .and_then(|r| r.get_mut(colonna))
            .ok_or_else(|| {
                Errore::nuovo(
                    "lib_egui::griglia::scrivi #02#",
                    "cella fuori dalla griglia",
                )
            })?;
        testo.clone_into(cella);
        self.versione += 1;
        Ok(())
    }

    fn versione(&self) -> u64 {
        self.versione
    }
}

/// Le sole righe di un'altra griglia in cui una colonna vale un certo valore: la griglia **figlia** di una form
/// (per esempio gli esercizi del condominio scelto nella griglia padre). Sola lettura.
pub struct Sottoinsieme<'a> {
    /// La griglia completa.
    dati: &'a dyn DatiGriglia,
    /// Le righe della griglia completa che passano, in ordine.
    righe: Vec<usize>,
    /// Cambia con il valore cercato: la griglia ricalcola filtri e ordine quando cambia il padre.
    versione: u64,
}

impl<'a> Sottoinsieme<'a> {
    /// Le righe di `dati` in cui la colonna intitolata `colonna` vale `valore` (nessuna se la colonna non c'è).
    #[must_use]
    pub fn dove(dati: &'a dyn DatiGriglia, colonna: &str, valore: &str) -> Self {
        use std::hash::{Hash, Hasher};
        let indice = dati.colonne().iter().position(|c| c.titolo == colonna);
        let righe = indice.map_or_else(Vec::new, |c| {
            (0..dati.righe())
                .filter(|r| dati.cella(*r, c) == valore)
                .collect()
        });
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (colonna, valore, dati.versione()).hash(&mut h);
        Self {
            dati,
            righe,
            versione: h.finish(),
        }
    }
}

impl DatiGriglia for Sottoinsieme<'_> {
    fn colonne(&self) -> Vec<Colonna> {
        self.dati.colonne()
    }

    fn righe(&self) -> usize {
        self.righe.len()
    }

    fn cella(&self, riga: usize, colonna: usize) -> String {
        self.righe
            .get(riga)
            .map(|r| self.dati.cella(*r, colonna))
            .unwrap_or_default()
    }

    fn aggiungi(&mut self) -> Risultato<usize> {
        Err(Errore::nuovo(
            "lib_egui::griglia::Sottoinsieme::aggiungi #01#",
            "griglia collegata in sola lettura",
        ))
    }

    fn elimina(&mut self, _riga: usize) -> Risultato<()> {
        Err(Errore::nuovo(
            "lib_egui::griglia::Sottoinsieme::elimina #01#",
            "griglia collegata in sola lettura",
        ))
    }

    fn nome(&self) -> String {
        self.dati.nome()
    }

    fn sola_lettura(&self) -> Option<String> {
        self.dati.sola_lettura()
    }

    fn versione(&self) -> u64 {
        self.versione
    }
}
/// Cosa la griglia deve fare dopo il disegno (si raccoglie durante il disegno, si esegue alla fine).
#[derive(Debug, Default)]
struct Azioni {
    /// Spostamento del navigatore.
    sposta: Option<Spostamento>,
    /// `>>`: record nuovo.
    nuovo: bool,
    /// Elimina il record corrente.
    elimina: bool,
    /// Clic su una cella: (posizione fra le righe visibili, colonna dei dati).
    cella: Option<(usize, usize)>,
    /// Clic sul selettore di un record.
    selettore: Option<usize>,
    /// Conferma della modifica in corso.
    conferma: bool,
    /// Frecce ⇨ (`true`) e ⇦ (`false`): campo successivo o precedente del record.
    campo: Option<bool>,
    /// Tasti Fine e Home: (fine, con Ctrl = anche ultimo o primo record).
    estremo: Option<(bool, bool)>,
    /// Colonna da portare prima di un'altra (trascinamento del titolo): (colonna, davanti a).
    porta: Option<(usize, usize)>,
}

/// Colonna trascinata per il suo titolo (tipo a parte, per non confonderla con altri trascinamenti).
#[derive(Debug, Clone, Copy)]
struct ColonnaTrascinata(usize);

/// Disegna la griglia in tutto lo spazio disponibile. Restituisce l'errore di una modifica, di `>>` o
/// dell'eliminazione, se c'è, da mostrare a chi chiama (barra di stato, log).
pub fn mostra(
    ui: &mut Ui,
    id: &str,
    stato: &mut StatoGriglia,
    dati: &mut dyn DatiGriglia,
) -> Option<Errore> {
    stato.aggiorna(dati);
    let colori = Colori::di(ui);
    let colonne = dati.colonne();
    let titoli: Vec<String> = colonne.iter().map(|c| c.titolo.clone()).collect();
    let font = FontId::proportional(stato.carattere);
    let altezza = (stato.carattere + 10.0).round();
    let mut azioni = Azioni::default();
    let mut errore = None;

    // testata grigia: navigatore e comandi
    margine(ui, &colori, |ui| testata(ui, stato, dati, &mut azioni));
    let altezza_navigatore = ui.spacing().interact_size.y + 14.0;
    let altezza_righe = (ui.available_height() - altezza_navigatore).max(altezza * 4.0);
    let mostrate = stato.vista.mostrate();
    let larghezza_totale = LARGHEZZA_SELETTORE
        + mostrate
            .iter()
            .map(|c| stato.vista.larghezza(*c))
            .sum::<f32>();
    let mut orizzontale = ScrollArea::horizontal()
        .id_salt((id, "orizzontale"))
        .max_height(altezza_righe)
        .auto_shrink([false, true]);
    // dopo ⇦ ⇨ Fine Home la barra orizzontale segue il campo attivo (come la verticale segue il record)
    if std::mem::take(&mut stato.scorri_cella) {
        // parte visibile: la larghezza meno la barra verticale, che copre il bordo destro delle celle
        let vista = ui.available_width() - ui.spacing().scroll.bar_width;
        let x = stato.scorrimento_per_cella(LARGHEZZA_SELETTORE, vista);
        orizzontale = orizzontale.horizontal_scroll_offset(x);
        ui.ctx().request_repaint();
    }
    let uscita = orizzontale.show(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        intestazione(
            ui,
            id,
            stato,
            dati,
            &titoli,
            &mostrate,
            &colori,
            &font,
            altezza,
            &mut azioni,
        );
        let mut verticale = ScrollArea::vertical()
            .id_salt((id, "verticale"))
            .auto_shrink([false, false])
            .max_height(altezza_righe - altezza);
        if stato.scorri {
            let posizione = if stato.nuovo {
                stato.visibili()
            } else {
                stato.corrente
            };
            #[allow(clippy::cast_precision_loss)]
            let offset = posizione as f32 * altezza - altezza_righe / 2.0;
            verticale = verticale.vertical_scroll_offset(offset.max(0.0));
            stato.scorri = false;
        }
        verticale.show_rows(ui, altezza, stato.visibili() + 1, |ui, intervallo| {
            ui.set_min_width(larghezza_totale);
            for posizione in intervallo {
                riga(
                    ui,
                    id,
                    stato,
                    dati,
                    &mostrate,
                    &colori,
                    &font,
                    altezza,
                    posizione,
                    &mut azioni,
                );
            }
        });
    });
    stato.scorrimento_x = uscita.state.clamped_offset().x;
    margine(ui, &colori, |ui| {
        ui.push_id((id, "navigatore_basso"), |ui| {
            navigatore(ui, stato, &mut azioni)
        });
    });
    tastiera(ui, id, stato, dati, &mut azioni);
    if stato.finestra_colonne
        && let Some(e) = viste::finestra_colonne(ui.ctx(), id, stato, &dati.nome(), &titoli)
    {
        errore = Some(Errore::nuovo(
            "lib_egui::griglia::mostra #01#",
            format!("viste delle colonne non salvate: {e}"),
        ));
    }
    if let Some(e) = esegui(stato, dati, azioni) {
        errore = Some(e);
    }
    errore
}

/// Fascia grigia larga quanto la griglia, con dentro una riga di comandi.
fn margine(ui: &mut Ui, colori: &Colori, contenuto: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(colori.margine)
        .inner_margin(egui::Margin::symmetric(6, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(contenuto);
        });
}

/// Navigatore dei record: `Record: << < [n] di N > >| >>`.
fn navigatore(ui: &mut Ui, stato: &StatoGriglia, azioni: &mut Azioni) {
    let totale = stato.visibili();
    ui.label("Record:");
    for (testo, aiuto, s) in [
        ("<<", "Primo record", Spostamento::Primo),
        ("<", "Record precedente", Spostamento::Precedente),
    ] {
        if ui.button(testo).on_hover_text(aiuto).clicked() {
            azioni.sposta = Some(s);
        }
    }
    let mut numero = if totale == 0 || stato.nuovo {
        totale + usize::from(stato.nuovo)
    } else {
        stato.corrente + 1
    };
    if ui
        .add(
            egui::DragValue::new(&mut numero)
                .range(usize::from(totale > 0)..=totale.max(1))
                .speed(1.0),
        )
        .on_hover_text("Numero del record corrente: scrivi un numero e premi Invio per andarci")
        .changed()
        && numero > 0
    {
        azioni.sposta = Some(Spostamento::Vai(numero - 1));
    }
    ui.label(format!("di {totale}"));
    for (testo, aiuto, s) in [
        (">", "Record successivo", Spostamento::Successivo),
        (">|", "Ultimo record", Spostamento::Ultimo),
    ] {
        if ui.button(testo).on_hover_text(aiuto).clicked() {
            azioni.sposta = Some(s);
        }
    }
    if ui
        .button(RichText::new(">>").strong())
        .on_hover_text("Record nuovo vuoto")
        .clicked()
    {
        azioni.nuovo = true;
    }
}

/// Testata: navigatore, filtri, carattere, colonne e viste, eliminazione, sola lettura e avvisi.
fn testata(ui: &mut Ui, stato: &mut StatoGriglia, dati: &dyn DatiGriglia, azioni: &mut Azioni) {
    let rosso = Colori::di(ui).segnale;
    navigatore(ui, stato, azioni);
    ui.separator();
    if stato.filtrata() {
        if ui
            .button(RichText::new("⏷ Filtrato  ✖").color(rosso))
            .on_hover_text("Ci sono filtri attivi: clic per toglierli tutti")
            .clicked()
        {
            stato.togli_filtri();
        }
    } else {
        ui.label(RichText::new("Nessun filtro").weak());
    }
    ui.separator();
    // grandezza del carattere: - 14 +, con un minimo e un massimo
    if ui
        .add_enabled(stato.carattere > CARATTERE_MINIMO, egui::Button::new(" - "))
        .on_hover_text("Carattere più piccolo (righe più strette)")
        .clicked()
    {
        stato.carattere = (stato.carattere - 1.0).max(CARATTERE_MINIMO);
    }
    ui.label(RichText::new(format!("{:.0}", stato.carattere)).strong())
        .on_hover_text("Grandezza del carattere");
    if ui
        .add_enabled(
            stato.carattere < CARATTERE_MASSIMO,
            egui::Button::new(" + "),
        )
        .on_hover_text("Carattere più grande (righe più larghe)")
        .clicked()
    {
        stato.carattere = (stato.carattere + 1.0).min(CARATTERE_MASSIMO);
    }
    ui.separator();
    if ui
        .button("☰ Colonne")
        .on_hover_text("Colonne e viste: ordine, colonne mostrate, larghezze, viste salvate")
        .clicked()
    {
        stato.finestra_colonne = !stato.finestra_colonne;
    }
    ui.label(RichText::new(&stato.vista.nome).strong());
    ui.separator();
    let bloccata = dati.sola_lettura();
    if ui
        .add_enabled(
            bloccata.is_none() && stato.riga_corrente().is_some(),
            egui::Button::new("🗑"),
        )
        .on_hover_text("Elimina il record corrente")
        .clicked()
    {
        azioni.elimina = true;
    }
    if let Some(motivo) = &bloccata {
        ui.label(RichText::new("🔒 sola lettura").color(rosso))
            .on_hover_text(motivo);
    }
    if let Some(avviso) = stato.avviso.clone()
        && ui
            .button(RichText::new(format!("⚠ {avviso}  ✖")).color(rosso))
            .on_hover_text("Clic per togliere l'avviso")
            .clicked()
    {
        stato.avviso = None;
    }
}

/// Riga dei titoli: angolo (seleziona tutto), poi per ogni colonna titolo, segno di ordinamento, menu ▾ e bordo.
#[allow(clippy::too_many_arguments)]
fn intestazione(
    ui: &mut Ui,
    id: &str,
    stato: &mut StatoGriglia,
    dati: &dyn DatiGriglia,
    titoli: &[String],
    mostrate: &[usize],
    colori: &Colori,
    font: &FontId,
    altezza: f32,
    azioni: &mut Azioni,
) {
    let larghezza = LARGHEZZA_SELETTORE
        + mostrate
            .iter()
            .map(|c| stato.vista.larghezza(*c))
            .sum::<f32>();
    let (riga, _) = ui.allocate_exact_size(vec2(larghezza, altezza), Sense::hover());
    let pittore = ui.painter_at(riga);
    pittore.rect_filled(riga, 0.0, colori.margine);
    // angolo: seleziona tutto
    let angolo = Rect::from_min_size(riga.min, vec2(LARGHEZZA_SELETTORE, altezza));
    let tutto = stato.selezione == Selezione::Tutto;
    pittore.text(
        angolo.center(),
        Align2::CENTER_CENTER,
        "◢",
        font.clone(),
        if tutto { colori.segnale } else { colori.linea },
    );
    if ui
        .interact(angolo, Id::unique((id, "angolo")), Sense::click())
        .on_hover_text("Seleziona tutto (Ctrl+C copia)")
        .clicked()
    {
        stato.selezione = if tutto {
            Selezione::Nessuna
        } else {
            Selezione::Tutto
        };
    }
    let mut x = angolo.right();
    for &c in mostrate {
        let w = stato.vista.larghezza(c);
        let cella = Rect::from_min_size(pos2(x, riga.top()), vec2(w, altezza));
        x += w;
        let scelta = stato.selezione == Selezione::Colonna(c);
        if scelta {
            pittore.rect_filled(cella, 0.0, colori.selettore);
        }
        pittore.line_segment(
            [cella.right_top(), cella.right_bottom()],
            Stroke::new(1.0, colori.linea),
        );
        let ordinata = stato.ordine.filter(|(o, _)| *o == c).map(|(_, v)| v);
        let segno = match ordinata {
            Some(Verso::Crescente) => " ▲",
            Some(Verso::Decrescente) => " ▼",
            None => "",
        };
        let zona_titolo = Rect::from_min_max(
            cella.min,
            pos2(cella.right() - LARGHEZZA_MENU, cella.bottom()),
        );
        let testo = titoli.get(c).map_or("", String::as_str);
        let pittore_titolo = pittore.with_clip_rect(zona_titolo);
        let galleria = pittore_titolo.layout_no_wrap(testo.to_owned(), font.clone(), colori.testo);
        let inizio = pos2(
            zona_titolo.left() + 4.0,
            zona_titolo.center().y - galleria.size().y / 2.0,
        );
        let fine_testo = inizio.x + galleria.size().x;
        pittore_titolo.galley(inizio, galleria, colori.testo);
        if ordinata.is_some() {
            pittore_titolo.text(
                pos2(fine_testo, zona_titolo.center().y),
                Align2::LEFT_CENTER,
                segno,
                font.clone(),
                colori.segnale,
            );
        }
        // titolo: clic = seleziona la colonna; trascinato su un altro titolo = sposta la colonna lì
        let risposta = ui
            .interact(
                zona_titolo,
                Id::unique((id, "titolo", c)),
                Sense::click_and_drag(),
            )
            .on_hover_text(format!(
                "{testo}: clic seleziona la colonna, trascina per spostarla"
            ));
        risposta.dnd_set_drag_payload(ColonnaTrascinata(c));
        if let Some(trascinata) = risposta.dnd_release_payload::<ColonnaTrascinata>() {
            azioni.porta = Some((trascinata.0, c));
        }
        if risposta.clicked() {
            stato.selezione = if scelta {
                Selezione::Nessuna
            } else {
                Selezione::Colonna(c)
            };
        }
        // menu ▾: ordina, filtra, sposta, nascondi
        let zona_menu =
            Rect::from_min_max(pos2(cella.right() - LARGHEZZA_MENU, cella.top()), cella.max);
        let filtrata = stato.filtri.get(&c).is_some_and(Filtro::attivo);
        pittore.text(
            zona_menu.center(),
            Align2::CENTER_CENTER,
            if filtrata { "⏷" } else { "▾" },
            FontId::proportional(14.0),
            if filtrata {
                colori.segnale
            } else {
                colori.testo
            },
        );
        let menu = ui
            .interact(zona_menu, Id::unique((id, "menu", c)), Sense::click())
            .on_hover_text("Ordina e filtra");
        egui::Popup::menu(&menu)
            .id(Id::unique((id, "popup", c)))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| menu_colonna(ui, stato, dati, c, testo, font));
        // bordo destro: trascina = larghezza; doppio clic = larghezza automatica
        let zona_bordo =
            Rect::from_center_size(cella.right_center(), vec2(LARGHEZZA_BORDO, altezza));
        let bordo = ui
            .interact(
                zona_bordo,
                Id::unique((id, "bordo", c)),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(CursorIcon::ResizeHorizontal);
        if bordo.dragged()
            && let Some(l) = stato.vista.larghezze.get_mut(c)
        {
            *l = (*l + bordo.drag_delta().x).max(LARGHEZZA_MINIMA);
        }
        if bordo.double_clicked() {
            larghezza_automatica(ui, stato, dati, c, testo, font);
        }
    }
    pittore.line_segment(
        [riga.left_bottom(), riga.right_bottom()],
        Stroke::new(1.0, colori.linea),
    );
}

/// Larghezza automatica della colonna `c`: la più larga fra titolo e valori (al massimo [`MAX_RIGHE_MISURATE`]).
fn larghezza_automatica(
    ui: &Ui,
    stato: &mut StatoGriglia,
    dati: &dyn DatiGriglia,
    c: usize,
    titolo: &str,
    font: &FontId,
) {
    let testi: Vec<String> = std::iter::once(titolo.to_owned())
        .chain(
            stato
                .indice()
                .iter()
                .take(MAX_RIGHE_MISURATE)
                .map(|r| dati.cella(*r, c)),
        )
        .collect();
    let colore = ui.visuals().text_color();
    let massima = ui.ctx().fonts_mut(|f| {
        testi
            .into_iter()
            .map(|t| f.layout_no_wrap(t, font.clone(), colore).size().x)
            .fold(0.0_f32, f32::max)
    });
    if let Some(l) = stato.vista.larghezze.get_mut(c) {
        *l = (massima + LARGHEZZA_MENU + 16.0).max(LARGHEZZA_MINIMA);
    }
}

/// Menu ▾ di una colonna: ordinamento, filtro di testo, elenco dei valori con le spunte, spostamenti, nascondi.
fn menu_colonna(
    ui: &mut Ui,
    stato: &mut StatoGriglia,
    dati: &dyn DatiGriglia,
    c: usize,
    titolo: &str,
    font: &FontId,
) {
    ui.set_min_width(260.0);
    if ui.button("A→Z  Ordina dalla A alla Z").clicked() {
        stato.ordina(Some((c, Verso::Crescente)));
    }
    if ui.button("Z→A  Ordina dalla Z alla A").clicked() {
        stato.ordina(Some((c, Verso::Decrescente)));
    }
    if ui
        .add_enabled(
            stato.ordine.is_some(),
            egui::Button::new("Togli l'ordinamento"),
        )
        .clicked()
    {
        stato.ordina(None);
    }
    ui.separator();
    let filtro_attivo = stato.filtri.get(&c).is_some_and(Filtro::attivo);
    if ui
        .add_enabled(
            filtro_attivo,
            egui::Button::new(format!("✖ Cancella filtro da {titolo}")),
        )
        .clicked()
    {
        stato.filtri.remove(&c);
        stato.cambiato();
    }
    ui.label("Filtro di testo (anche parte di parola):");
    let filtro = stato.filtri.entry(c).or_default();
    let testo = ui.add(
        egui::TextEdit::singleline(&mut filtro.testo)
            .hint_text("cerca...")
            .desired_width(240.0),
    );
    let mut cambiato = testo.changed();
    ui.separator();
    // elenco dei valori con le spunte; il filtro di testo restringe anche l'elenco
    let valori = StatoGriglia::valori_distinti(dati, c, MAX_VALORI_FILTRO);
    let parole = egui_custom::prelude::SearchWords::new(&filtro.testo);
    let mut tutti = filtro.esclusi.is_empty();
    if ui.checkbox(&mut tutti, "(Seleziona tutto)").changed() {
        if tutti {
            filtro.esclusi.clear();
        } else {
            filtro.esclusi = valori.iter().cloned().collect();
        }
        cambiato = true;
    }
    ScrollArea::vertical()
        .max_height(240.0)
        .id_salt("valori")
        .show(ui, |ui| {
            for v in valori.iter().filter(|v| parole.matches(v)) {
                let mut acceso = !filtro.esclusi.contains(v);
                let etichetta = if v.is_empty() {
                    "(Vuoti)".to_owned()
                } else {
                    v.clone()
                };
                if ui
                    .checkbox(&mut acceso, RichText::new(etichetta).font(font.clone()))
                    .changed()
                {
                    if acceso {
                        filtro.esclusi.remove(v);
                    } else {
                        filtro.esclusi.insert(v.clone());
                    }
                    cambiato = true;
                }
            }
        });
    if cambiato {
        stato.cambiato();
    }
    ui.separator();
    ui.horizontal(|ui| {
        if ui.button("◀ Sposta a sinistra").clicked() {
            stato.vista.sposta_di_uno(c, false);
        }
        if ui.button("Sposta a destra ▶").clicked() {
            stato.vista.sposta_di_uno(c, true);
        }
    });
    ui.horizontal(|ui| {
        if ui.button("Nascondi la colonna").clicked() {
            if let Some(v) = stato.vista.visibili.get_mut(c) {
                *v = false;
            }
            egui::Popup::close_all(ui.ctx());
        }
        if ui.button("Larghezza automatica").clicked() {
            larghezza_automatica(ui, stato, dati, c, titolo, font);
        }
    });
}

/// Una riga: selettore e celle (righe bianche e grigie, record corrente azzurro, cella attiva con il bordo rosso).
/// L'ultima posizione è la riga "(Nuovo)".
#[allow(clippy::too_many_arguments)]
fn riga(
    ui: &mut Ui,
    id: &str,
    stato: &mut StatoGriglia,
    dati: &dyn DatiGriglia,
    mostrate: &[usize],
    colori: &Colori,
    font: &FontId,
    altezza: f32,
    posizione: usize,
    azioni: &mut Azioni,
) {
    let larghezza = LARGHEZZA_SELETTORE
        + mostrate
            .iter()
            .map(|c| stato.vista.larghezza(*c))
            .sum::<f32>();
    let (rettangolo, _) = ui.allocate_exact_size(vec2(larghezza, altezza), Sense::hover());
    let pittore = ui.painter_at(rettangolo);
    let nuova = posizione == stato.visibili();
    let corrente = if nuova {
        stato.nuovo
    } else {
        !stato.nuovo && posizione == stato.corrente
    };
    let fondo = if corrente {
        colori.selezionata
    } else if posizione.is_multiple_of(2) {
        colori.riga_chiara
    } else {
        colori.riga_grigia
    };
    pittore.rect_filled(rettangolo, 0.0, fondo);
    // selettore del record: giallo sul corrente, ✱ sulla riga nuova, ✎ in modifica
    let selettore = Rect::from_min_size(rettangolo.min, vec2(LARGHEZZA_SELETTORE, altezza));
    pittore.rect_filled(
        selettore,
        0.0,
        if corrente {
            colori.selettore
        } else {
            colori.margine
        },
    );
    let segno = if nuova {
        "✱"
    } else if corrente && stato.modifica.is_some() {
        "✎"
    } else {
        ""
    };
    pittore.text(
        selettore.center(),
        Align2::CENTER_CENTER,
        segno,
        font.clone(),
        colori.testo,
    );
    if ui
        .interact(
            selettore,
            Id::unique((id, "selettore", posizione)),
            Sense::click(),
        )
        .clicked()
    {
        if nuova {
            azioni.nuovo = true;
        } else {
            azioni.selettore = Some(posizione);
        }
    }
    let riga_dati = stato.indice().get(posizione).copied();
    let mut x = selettore.right();
    for &c in mostrate {
        let w = stato.vista.larghezza(c);
        let cella = Rect::from_min_size(pos2(x, rettangolo.top()), vec2(w, altezza));
        x += w;
        let selezionata =
            matches!(stato.selezione, Selezione::Tutto) || stato.selezione == Selezione::Colonna(c);
        if selezionata && !nuova {
            pittore.rect_filled(cella, 0.0, colori.selezionata);
        }
        let attiva = corrente && !nuova && stato.cella == Some(c);
        if attiva {
            pittore.rect_filled(cella.shrink(1.0), 0.0, colori.attiva);
            pittore.rect_stroke(
                cella.shrink(1.0),
                0.0,
                Stroke::new(1.5, colori.segnale),
                StrokeKind::Inside,
            );
        }
        pittore.line_segment(
            [cella.right_top(), cella.right_bottom()],
            Stroke::new(1.0, colori.linea),
        );
        let in_modifica = attiva && stato.modifica.is_some();
        if in_modifica {
            casella_modifica(ui, id, stato, cella, font, azioni);
        } else {
            let testo = match riga_dati {
                Some(r) => dati.cella(r, c),
                None if nuova && Some(&c) == mostrate.first() => "(Nuovo)".to_owned(),
                None => String::new(),
            };
            let pittore_cella = pittore.with_clip_rect(cella.shrink(2.0));
            pittore_cella.text(
                pos2(cella.left() + 4.0, cella.center().y),
                Align2::LEFT_CENTER,
                testo,
                font.clone(),
                colori.testo,
            );
            if ui
                .interact(
                    cella,
                    Id::unique((id, "cella", posizione, c)),
                    Sense::click(),
                )
                .clicked()
            {
                if nuova {
                    azioni.nuovo = true;
                } else {
                    azioni.cella = Some((posizione, c));
                }
            }
        }
    }
    pittore.line_segment(
        [rettangolo.left_bottom(), rettangolo.right_bottom()],
        Stroke::new(1.0, colori.linea),
    );
}

/// Casella di modifica dentro la cella attiva: al primo disegno prende il fuoco e seleziona tutto il testo.
/// Invio o clic altrove confermano; Esc annulla.
fn casella_modifica(
    ui: &mut Ui,
    id: &str,
    stato: &mut StatoGriglia,
    cella: Rect,
    font: &FontId,
    azioni: &mut Azioni,
) {
    let id_modifica = Id::unique((id, "modifica"));
    let Some(mut testo) = stato.modifica.take() else {
        return;
    };
    let risposta = ui.put(
        cella.shrink(2.0),
        egui::TextEdit::singleline(&mut testo)
            .id(id_modifica)
            .font(font.clone())
            .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(2, 0))),
    );
    if stato.seleziona_testo {
        risposta.request_focus();
        if let Some(mut st) = egui::text_edit::TextEditState::load(ui.ctx(), id_modifica) {
            let n = testo.chars().count();
            st.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                egui::text::CCursor::new(0),
                egui::text::CCursor::new(n),
            )));
            st.store(ui.ctx(), id_modifica);
            stato.seleziona_testo = false;
        }
    }
    let annulla = ui.input(|i| i.key_pressed(egui::Key::Escape));
    if annulla {
        return; // il testo modificato non si rimette: modifica annullata
    }
    stato.modifica = Some(testo);
    if risposta.lost_focus() {
        azioni.conferma = true;
    }
}

/// Tasti della griglia, quando nessun'altra casella ha il fuoco e nessun menu è aperto: frecce su e giù (record
/// precedente e successivo nella stessa colonna), frecce destra e sinistra (campo successivo e precedente del
/// record, finché nel campo non si è scritto), Fine e Home (ultimo e primo campo del record; con Ctrl della tabella),
/// Invio (modifica la cella attiva), Ctrl+C (copia la selezione).
fn tastiera(
    ui: &Ui,
    id: &str,
    stato: &mut StatoGriglia,
    dati: &dyn DatiGriglia,
    azioni: &mut Azioni,
) {
    let id_modifica = Id::unique((id, "modifica"));
    let fuoco = ui.memory(egui::Memory::focused);
    if fuoco.is_some_and(|f| f != id_modifica) || egui::Popup::is_any_open(ui.ctx()) {
        return;
    }
    if stato.cella.is_none() && stato.selezione == Selezione::Nessuna {
        return;
    }
    let (su, giu, destra, sinistra, invio, copia) = ui.input(|i| {
        (
            i.key_pressed(egui::Key::ArrowUp),
            i.key_pressed(egui::Key::ArrowDown),
            i.key_pressed(egui::Key::ArrowRight),
            i.key_pressed(egui::Key::ArrowLeft),
            i.key_pressed(egui::Key::Enter),
            i.events.iter().any(|e| matches!(e, egui::Event::Copy)),
        )
    });
    let (fine, inizio, ctrl) = ui.input(|i| {
        (
            i.key_pressed(egui::Key::End),
            i.key_pressed(egui::Key::Home),
            i.modifiers.command,
        )
    });
    // ⇦ ⇨ Fine Home cambiano campo se c'è una cella attiva e nel campo non si è scritto (altrimenti muovono il
    // cursore nel testo)
    if stato.cella.is_some() && !stato.scritto() {
        if destra || sinistra {
            azioni.conferma = stato.modifica.is_some();
            azioni.campo = Some(destra);
            return;
        }
        if fine || inizio {
            azioni.conferma = stato.modifica.is_some();
            azioni.estremo = Some((fine, ctrl));
            return;
        }
    }
    if copia && stato.modifica.is_none() {
        ui.ctx().copy_text(stato.testo_da_copiare(dati));
    }
    if su || giu {
        azioni.conferma = stato.modifica.is_some();
        azioni.sposta = Some(if su {
            Spostamento::Precedente
        } else {
            Spostamento::Successivo
        });
    } else if invio && stato.modifica.is_none() && fuoco.is_none() {
        stato.comincia_modifica(dati);
    }
}

/// Esegue le azioni raccolte durante il disegno; restituisce l'errore, se c'è.
fn esegui(stato: &mut StatoGriglia, dati: &mut dyn DatiGriglia, azioni: Azioni) -> Option<Errore> {
    let mut errore = None;
    // prima si conferma la modifica in corso (anche quando si clicca un'altra cella o si cambia record)
    let cambia_cella = azioni.cella.is_some()
        || azioni.selettore.is_some()
        || azioni.sposta.is_some()
        || azioni.campo.is_some()
        || azioni.estremo.is_some()
        || azioni.nuovo;
    if (azioni.conferma || cambia_cella)
        && let Err(e) = stato.conferma_modifica(dati)
    {
        stato.avviso = Some(e.to_string());
        errore = Some(e);
    }
    if cambia_cella {
        stato.avviso = None;
    }
    let resta_in_modifica =
        azioni.sposta.is_some() && stato.cella.is_some() && dati.sola_lettura().is_none();
    stato.aggiorna(dati);
    // ⇦ ⇨: il campo raggiunto resta pronto per la modifica, con il testo tutto selezionato (in sola lettura no)
    if let Some(avanti) = azioni.campo {
        stato.campo(avanti);
        if dati.sola_lettura().is_none() {
            stato.comincia_modifica(dati);
        }
    }
    // Fine e Home (con Ctrl anche ultimo e primo record): come le frecce, il campo resta pronto per la modifica
    if let Some((fine, tabella)) = azioni.estremo {
        stato.campo_estremo(fine, tabella);
        if dati.sola_lettura().is_none() {
            stato.comincia_modifica(dati);
        }
    }
    if let Some(s) = azioni.sposta {
        stato.sposta(s, stato.visibili());
        if resta_in_modifica && azioni.conferma {
            stato.comincia_modifica(dati);
        }
    }
    if let Some(posizione) = azioni.selettore {
        stato.sposta(Spostamento::Vai(posizione), stato.visibili());
        stato.scorri = false;
        stato.cella = None;
        stato.selezione = Selezione::Nessuna;
    }
    if let Some((posizione, c)) = azioni.cella {
        stato.sposta(Spostamento::Vai(posizione), stato.visibili());
        stato.scorri = false;
        stato.cella = Some(c);
        stato.selezione = Selezione::Nessuna;
        if dati.sola_lettura().is_none() {
            stato.comincia_modifica(dati);
        }
    }
    if let Some((colonna, davanti_a)) = azioni.porta
        && colonna != davanti_a
        && let Some(posizione) = stato.vista.ordine.iter().position(|c| *c == davanti_a)
    {
        stato.vista.sposta(colonna, posizione);
    }
    if azioni.nuovo
        && let Err(e) = stato.nuovo_record(dati)
    {
        errore = Some(e);
    }
    if azioni.elimina
        && let Err(e) = stato.elimina(dati)
    {
        errore = Some(e);
    }
    errore
}

#[cfg(test)]
mod test {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn excel_come_si_vede() {
        let d = GrigliaInMemoria::con_righe(
            "PROVA_EXCEL",
            vec![Colonna::nuova("A", 50.0), Colonna::nuova("B", 50.0)],
            &[&["2", "y"], &["1", "x"]],
        );
        let mut s = StatoGriglia::default();
        s.aggiorna(&d);
        s.ordina(Some((0, Verso::Crescente)));
        s.vista.visibili[1] = false;
        s.aggiorna(&d);
        let testo = String::from_utf8(in_excel_come_si_vede(&d, &s)).unwrap();
        assert_eq!(
            testo.trim_start_matches('\u{feff}').replace("\r\n", "\n"),
            "A\n1\n2\n"
        );
    }

    #[test]
    fn sottoinsieme_del_padre() {
        let d = GrigliaInMemoria::con_righe(
            "ESERCIZI",
            vec![
                Colonna::nuova("ID_COND", 50.0),
                Colonna::nuova("ANNO", 50.0),
            ],
            &[&["1", "2009"], &["2", "2010"], &["1", "2011"]],
        );
        let s = Sottoinsieme::dove(&d, "ID_COND", "1");
        assert_eq!(s.righe(), 2);
        assert_eq!(s.cella(1, 1), "2011");
        assert_eq!(Sottoinsieme::dove(&d, "MANCA", "1").righe(), 0);
        assert_ne!(
            s.versione(),
            Sottoinsieme::dove(&d, "ID_COND", "2").versione()
        );
    }

    #[test]
    fn esempio_con_molti_record() {
        let g = GrigliaInMemoria::esempio(8000);
        assert_eq!(g.righe(), 8000);
        assert_eq!(g.cella(7999, 0), "R08000");
        assert_eq!(g.cella(9000, 0), "", "fuori dai limiti: cella vuota");
        assert!(
            g.sola_lettura().is_none(),
            "la griglia di prova si modifica"
        );
    }

    /// Disegna una griglia senza finestra per `fotogrammi` volte: non deve bloccarsi né dare errori.
    #[test]
    fn si_disegna_senza_finestra() {
        let ctx = egui::Context::default();
        let mut g = GrigliaInMemoria::esempio(50);
        let mut s = StatoGriglia::default();
        s.cella = Some(1);
        for _ in 0..3 {
            let ingresso = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0))),
                ..Default::default()
            };
            let uscita = ctx.run_ui(ingresso, |ui| {
                assert!(mostra(ui, "prova", &mut s, &mut g).is_none());
            });
            uscita.drop_without_applying_deltas();
        }
        assert_eq!(s.visibili(), 50);
    }
}
