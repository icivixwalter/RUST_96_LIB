//! Tabella a griglia **valida per tutti i progetti**, come il foglio dati di Access (regola 3.8.10):
//!
//! ```text
//!  [ Record: << < [ 34 ] di 209 > >| >>   Nessun filtro   -  14  +   ☰ Colonne  VISUALIZZA_TUTTO   🔒 ]
//!  ◢ | ID ▾ | NOME ▲ ▾ | NOTE ▾ |                       <- clic sul titolo: colonna; ▾ ordina e filtra
//!  ⏷ | filtra | filtra  | filtra |                       <- campo filtro di ogni colonna, anche parti di parola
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
//!   Angolo in alto a sinistra: seleziona tutto; selettore a sinistra: seleziona il record. **Ctrl+C** copia la colonna,
//!   tutto, il record o la cella attiva (si incolla in Excel) e la testata dice che cosa ha copiato; la colonna si
//!   copia anche dal suo menu ▾. Una colonna nascosta (password) copia il valore vero, non i pallini.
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
    /// `true` se la colonna è un collegamento (per esempio un indirizzo web): la griglia la scrive in blu e, al
    /// doppio clic su una sua cella, segnala la riga in [`StatoGriglia::link_attivato`]. Di base nessuna colonna.
    fn link(&self, _colonna: usize) -> bool {
        false
    }
    /// Il valore vero della cella, per la modifica e per Ctrl+C. Di base quello che si vede ([`Self::cella`]); è
    /// diverso dove a video c'è altro (per esempio i pallini di una password).
    fn valore(&self, riga: usize, colonna: usize) -> String {
        self.cella(riga, colonna)
    }
    /// `true` se la cella a video è nascosta (password): anche la casella di modifica mostra i pallini.
    fn nascosta(&self, _riga: usize, _colonna: usize) -> bool {
        false
    }
    /// `true` se la colonna non si modifica mai (per esempio il numero progressivo), anche quando le altre sì.
    fn colonna_fissa(&self, _colonna: usize) -> bool {
        false
    }
    /// `Some(spuntata)` se la cella è un campo Sì/No: la griglia disegna una **casella di spunta** al posto del testo e,
    /// con un clic sulla casella o con Spazio, chiama [`Self::scrivi`] con `True` o `False`. Il testo di
    /// [`Self::cella`] resta per filtri, copia ed esportazioni. Di base nessuna.
    fn casella(&self, _riga: usize, _colonna: usize) -> Option<bool> {
        None
    }
    /// `true` se la colonna è fatta di caselle di spunta: sotto il titolo, al posto del filtro, c'è la casella che le
    /// cambia tutte. Di base lo dice la prima riga; chi può restare senza righe lo dichiara.
    fn colonna_spunta(&self, colonna: usize) -> bool {
        self.casella(0, colonna).is_some()
    }
    /// Mette o toglie la spunta a tutte le `righe` date. Di base una alla volta, dall'ultima (una riga cambiata può
    /// uscire dall'elenco); chi scrive in un database lo fa in un colpo solo.
    fn spunta_tutte(&mut self, righe: &[usize], colonna: usize, si: bool) -> Risultato<()> {
        let mut righe = righe.to_vec();
        righe.sort_unstable();
        for r in righe.into_iter().rev() {
            if self.casella(r, colonna) == Some(!si) {
                self.scrivi(r, colonna, if si { "True" } else { "False" })?;
            }
        }
        Ok(())
    }
}

/// Tutta la griglia (intestazione e righe), senza filtri: prima riga i titoli, poi le celle come si leggono a video.
pub fn righe_tutte(dati: &dyn DatiGriglia) -> Vec<Vec<String>> {
    let colonne = dati.colonne();
    let mut righe = vec![colonne.iter().map(|c| c.titolo.clone()).collect::<Vec<_>>()];
    righe.extend((0..dati.righe()).map(|r| (0..colonne.len()).map(|c| dati.cella(r, c)).collect()));
    righe
}

/// File CSV per Excel dalle righe date: separatore `;`, BOM UTF-8, celle che sembrano formule rese innocue
/// (`excel_csv` di `egui_custom`). Excel lo apre con un doppio clic (pulsante XLS).
pub fn in_excel(righe: &[Vec<String>]) -> Vec<u8> {
    egui_custom::prelude::excel_csv(righe.iter().map(Vec::as_slice))
}

/// Come [`righe_tutte`], ma con quello che si vede: colonne della vista nel loro ordine, righe filtrate e ordinate.
pub fn righe_come_si_vede(dati: &dyn DatiGriglia, stato: &StatoGriglia) -> Vec<Vec<String>> {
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
    righe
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

    fn valore(&self, riga: usize, colonna: usize) -> String {
        self.righe
            .get(riga)
            .map(|r| self.dati.valore(*r, colonna))
            .unwrap_or_default()
    }

    fn casella(&self, riga: usize, colonna: usize) -> Option<bool> {
        self.dati.casella(*self.righe.get(riga)?, colonna)
    }

    fn colonna_spunta(&self, colonna: usize) -> bool {
        self.dati.colonna_spunta(colonna)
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
    /// Casella di spunta da cambiare: (riga dei dati, colonna, valore nuovo).
    spunta: Option<(usize, usize, bool)>,
    /// Casella sotto il titolo: (colonna, valore nuovo) per tutte le righe che si vedono.
    spunta_tutte: Option<(usize, bool)>,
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
    // il doppio clic su un collegamento vale per un solo disegno: si azzera qui e si rialza più sotto
    stato.link_attivato = None;
    let colori = Colori::di(ui);
    let colonne = dati.colonne();
    let titoli: Vec<String> = colonne.iter().map(|c| c.titolo.clone()).collect();
    let font = FontId::proportional(stato.carattere);
    let altezza = (stato.carattere + 10.0).round();
    let mut azioni = Azioni::default();
    let mut errore = None;

    // testata grigia: navigatore e comandi
    fascia(ui, |ui| testata(ui, stato, dati, &mut azioni));
    let altezza_navigatore = ui.spacing().interact_size.y + 14.0;
    let altezza_righe = (ui.available_height() - altezza_navigatore).max(altezza * 5.0);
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
        riga_filtri(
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
            .max_height(altezza_righe - altezza * 2.0);
        if std::mem::take(&mut stato.scorri) {
            let vista = if stato.vista_y > 0.0 {
                stato.vista_y
            } else {
                altezza_righe - altezza * 2.0
            };
            let y = stato.scorrimento_per_record(altezza, vista);
            verticale = verticale.vertical_scroll_offset(y);
        }
        let righe = verticale.show_rows(ui, altezza, stato.visibili() + 1, |ui, intervallo| {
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
        stato.scorrimento_y = righe.state.clamped_offset().y;
        stato.vista_y = righe.inner_rect.height();
    });
    stato.scorrimento_x = uscita.state.clamped_offset().x;
    fascia(ui, |ui| {
        ui.push_id((id, "navigatore_basso"), |ui| {
            navigatore(ui, stato, &mut azioni)
        });
    });
    if griglia_attiva(ui, id, &azioni) {
        tastiera(ui, id, stato, dati, altezza, &mut azioni);
    }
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
    if stato.scorri {
        ui.ctx().request_repaint(); // lo scorrimento si fa al prossimo disegno
    }
    errore
}

/// Fascia grigia larga quanto la griglia, con dentro una riga di comandi: pulsanti con il bordo e testi a pieno
/// contrasto ([`crate::colori::comandi_visibili`]). La usano la griglia e i comandi sopra ogni tabella.
pub fn fascia(ui: &mut Ui, contenuto: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(Colori::di(ui).margine)
        .inner_margin(egui::Margin::symmetric(6, 4))
        .show(ui, |ui| {
            crate::colori::comandi_visibili(ui);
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
    ui.label(RichText::new(format!("di {totale}")).strong());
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
        ui.label("Nessun filtro");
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
    if let Some(copiato) = &stato.copiato {
        ui.label(RichText::new(format!("✔ {copiato}")).strong());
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
                "{testo}: clic seleziona la colonna (Ctrl+C la copia), trascina per spostarla"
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

/// Riga dei filtri, sotto i titoli: un campo per ogni colonna (utente, 2026-12-22). Si scrive anche solo una parte
/// di parola e restano le righe che la contengono; più campi insieme restringono ancora. È lo stesso filtro di testo
/// del menu ▾. Il campo di una colonna nascosta (password) mostra i pallini.
#[allow(clippy::too_many_arguments)]
fn riga_filtri(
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
    pittore.text(
        pos2(riga.left() + LARGHEZZA_SELETTORE / 2.0, riga.center().y),
        Align2::CENTER_CENTER,
        "⏷",
        font.clone(),
        if stato.filtrata() {
            colori.segnale
        } else {
            colori.testo
        },
    );
    let mut x = riga.left() + LARGHEZZA_SELETTORE;
    for &c in mostrate {
        let w = stato.vista.larghezza(c);
        let campo = Rect::from_min_size(pos2(x, riga.top()), vec2(w, altezza)).shrink(2.0);
        x += w;
        // colonna Sì/No: al posto del filtro la casella che spunta tutte le righe che si vedono, o nessuna
        if dati.colonna_spunta(c) {
            let tutte = !stato.indice().is_empty()
                && stato
                    .indice()
                    .iter()
                    .all(|r| dati.casella(*r, c) == Some(true));
            disegna_casella(&pittore, riquadro_casella(campo), tutte, colori);
            let aiuto = if tutte {
                "Togli la spunta a tutte le righe che si vedono"
            } else {
                "Spunta tutte le righe che si vedono"
            };
            let risposta = ui
                .interact(campo, Id::unique((id, "spunta_tutte", c)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(aiuto);
            if risposta.clicked() && !risposta.double_clicked() && !stato.indice().is_empty() {
                azioni.spunta_tutte = Some((c, !tutte));
            }
            continue;
        }
        let mut testo = stato
            .filtri
            .get(&c)
            .map(|f| f.testo.clone())
            .unwrap_or_default();
        let pieno = !testo.is_empty();
        pittore.rect(
            campo,
            2.0,
            colori.riga_chiara,
            Stroke::new(1.0, if pieno { colori.segnale } else { colori.linea }),
            StrokeKind::Inside,
        );
        // a destra il posto per ✖, quando c'è qualcosa da togliere
        let mut casella = campo;
        if pieno {
            casella.max.x = (campo.right() - LARGHEZZA_MENU).max(campo.left());
        }
        let titolo = titoli.get(c).map_or("", String::as_str);
        // in un riquadro a parte: `ui.put` sposterebbe in su le righe sotto
        let risposta = ui
            .new_child(egui::UiBuilder::new().max_rect(campo))
            .put(
                casella,
                egui::TextEdit::singleline(&mut testo)
                    .id(Id::unique((id, "filtro", c)))
                    .hint_text("filtra")
                    .align(Align2::LEFT_CENTER)
                    .password(colonna_nascosta(dati, c))
                    .font(font.clone())
                    .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(4, 0))),
            )
            .on_hover_text(format!(
                "Filtra {titolo}: scrivi anche solo una parte di parola"
            ));
        let mut cambiato = risposta.changed();
        if pieno {
            let zona = Rect::from_min_max(pos2(casella.right(), campo.top()), campo.max);
            pittore.text(
                zona.center(),
                Align2::CENTER_CENTER,
                "✖",
                FontId::proportional(12.0),
                colori.segnale,
            );
            if ui
                .interact(zona, Id::unique((id, "togli_filtro", c)), Sense::click())
                .on_hover_text(format!("Togli il filtro da {titolo}"))
                .clicked()
            {
                testo.clear();
                cambiato = true;
            }
        }
        if cambiato {
            stato.filtra_colonna(c, &testo);
        }
    }
    pittore.line_segment(
        [riga.left_bottom(), riga.right_bottom()],
        Stroke::new(1.0, colori.linea),
    );
}

/// La colonna `c` mostra i pallini al posto dei valori (si guardano le prime righe: quelle vuote non li hanno).
fn colonna_nascosta(dati: &dyn DatiGriglia, c: usize) -> bool {
    (0..dati.righe().min(50)).any(|r| dati.nascosta(r, c))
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
    if ui.button("⧉ Copia la colonna").clicked() {
        stato.selezione = Selezione::Colonna(c);
        ui.ctx().copy_text(stato.copia(dati));
        egui::Popup::close_all(ui.ctx());
    }
    ui.separator();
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
        stato.filtro_cambiato();
    }
    ui.label("Filtro di testo (anche parte di parola):");
    let nascosta = colonna_nascosta(dati, c);
    let filtro = stato.filtri.entry(c).or_default();
    let testo = ui.add(
        egui::TextEdit::singleline(&mut filtro.testo)
            .password(nascosta)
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
            for v in valori.iter().filter(|v| nascosta || parole.matches(v)) {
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
        stato.filtro_cambiato();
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
    let riga_dati = stato.indice().get(posizione).copied();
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
    // colore dei collegamenti (indirizzi web): azzurro del tema, leggibile in chiaro e in scuro
    let colore_link = ui.visuals().hyperlink_color;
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
            let nascosta = riga_dati.is_some_and(|r| dati.nascosta(r, c));
            // il primo clic apre la modifica: il doppio clic su un collegamento arriva alla casella
            if casella_modifica(ui, id, stato, cella, font, nascosta, azioni)
                && dati.link(c)
                && let Some(r) = riga_dati
            {
                stato.link_attivato = Some((r, c));
            }
        } else {
            let testo = match riga_dati {
                Some(r) => dati.cella(r, c),
                None if nuova && Some(&c) == mostrate.first() => "(Nuovo)".to_owned(),
                None => String::new(),
            };
            // una colonna-collegamento (per esempio l'indirizzo web) si scrive in azzurro
            let e_link = !nuova && dati.link(c);
            let colore_testo = if e_link { colore_link } else { colori.testo };
            let pittore_cella = pittore.with_clip_rect(cella.shrink(2.0));
            let spunta = riga_dati.and_then(|r| dati.casella(r, c).map(|si| (r, si)));
            if let Some((_, si)) = spunta {
                disegna_casella(&pittore_cella, riquadro_casella(cella), si, colori);
            } else {
                pittore_cella.text(
                    pos2(cella.left() + 4.0, cella.center().y),
                    Align2::LEFT_CENTER,
                    testo,
                    font.clone(),
                    colore_testo,
                );
            }
            let risposta = ui.interact(
                cella,
                Id::unique((id, "cella", posizione, c)),
                Sense::click(),
            );
            if e_link {
                // su un collegamento la mano, e il doppio clic apre l'indirizzo (lo legge chi mostra la griglia)
                risposta.clone().on_hover_cursor(CursorIcon::PointingHand);
                if risposta.double_clicked()
                    && let Some(r) = riga_dati
                {
                    stato.link_attivato = Some((r, c));
                }
            }
            // il clic sulla casella cambia la spunta, quello nel resto della cella la sceglie soltanto. Il secondo clic di
            // un doppio clic non conta: se la riga è appena uscita dalla pagina cambierebbe quella che ne ha preso il posto
            if let Some((r, si)) = spunta {
                let risposta = ui
                    .interact(
                        riquadro_casella(cella).expand(3.0),
                        Id::unique((id, "spunta", posizione, c)),
                        Sense::click(),
                    )
                    .on_hover_cursor(CursorIcon::PointingHand);
                if risposta.clicked() && !risposta.double_clicked() {
                    azioni.spunta = Some((r, c, !si));
                }
            }
            if risposta.clicked() {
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

/// Il quadrato della casella di spunta, al centro della cella.
fn riquadro_casella(cella: Rect) -> Rect {
    let lato = (cella.height() - 8.0).clamp(10.0, 20.0);
    Rect::from_center_size(cella.center(), vec2(lato, lato))
}

/// Disegna la casella di spunta: bordo del colore del testo e, se è spuntata, il segno ✔.
fn disegna_casella(pittore: &egui::Painter, r: Rect, spuntata: bool, colori: &Colori) {
    pittore.rect(
        r,
        2.0,
        colori.riga_chiara,
        Stroke::new(1.5, colori.testo),
        StrokeKind::Inside,
    );
    if spuntata {
        let punto = |x: f32, y: f32| pos2(r.left() + r.width() * x, r.top() + r.height() * y);
        let tratto = Stroke::new(2.5, colori.testo);
        pittore.line_segment([punto(0.22, 0.52), punto(0.42, 0.74)], tratto);
        pittore.line_segment([punto(0.42, 0.74), punto(0.80, 0.28)], tratto);
    }
}

/// Casella di modifica dentro la cella attiva: al primo disegno prende il fuoco e seleziona tutto il testo.
/// Invio o clic altrove confermano; Esc annulla. Con `nascosta` il testo si vede a pallini. Restituisce `true` se
/// sulla casella c'è stato un doppio clic.
fn casella_modifica(
    ui: &mut Ui,
    id: &str,
    stato: &mut StatoGriglia,
    cella: Rect,
    font: &FontId,
    nascosta: bool,
    azioni: &mut Azioni,
) -> bool {
    let id_modifica = Id::unique((id, "modifica"));
    let Some(mut testo) = stato.modifica.take() else {
        return false;
    };
    // in un riquadro a parte: `ui.put` sposterebbe in su di 2 pixel le righe sotto (la tabella vibrava)
    let mut riquadro = ui.new_child(egui::UiBuilder::new().max_rect(cella));
    let risposta = riquadro.put(
        cella.shrink(2.0),
        egui::TextEdit::singleline(&mut testo)
            .id(id_modifica)
            .password(nascosta)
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
    // le frecce sono della griglia: altrimenti egui, con ⇩ sull'ultimo record, porta il fuoco sulla riga sotto
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            id_modifica,
            egui::EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..Default::default()
            },
        );
    });
    let annulla = ui.input(|i| i.key_pressed(egui::Key::Escape));
    if annulla {
        return false; // il testo modificato non si rimette: modifica annullata
    }
    stato.modifica = Some(testo);
    if risposta.lost_focus() {
        azioni.conferma = true;
    }
    // il primo clic era sulla cella e il secondo sulla casella: due elementi diversi, quindi `double_clicked` della
    // casella non basta e si guarda il mouse
    !egui::Popup::is_any_open(ui.ctx())
        && ui.input(|i| {
            i.pointer
                .button_double_clicked(egui::PointerButton::Primary)
                && i.pointer.interact_pos().is_some_and(|p| cella.contains(p))
        })
}

/// I tasti vanno a una griglia sola: l'ultima in cui si è fatto clic o, se non si vede più, la prima della pagina.
/// Senza, in una form con più griglie una freccia le muoverebbe tutte. Restituisce `true` se è la griglia `id`.
fn griglia_attiva(ui: &Ui, id: &str, azioni: &Azioni) -> bool {
    let questa = Id::unique(id);
    let chiave = Id::unique("lib_egui_griglia_attiva");
    let disegno = ui.ctx().cumulative_pass_nr();
    let scelta = azioni.cella.is_some()
        || azioni.spunta.is_some()
        || azioni.spunta_tutte.is_some()
        || azioni.selettore.is_some()
        || azioni.sposta.is_some()
        || azioni.nuovo;
    ui.ctx().data_mut(|d| {
        let attiva = d
            .get_temp::<(Id, u64)>(chiave)
            .is_none_or(|(g, visto)| scelta || g == questa || visto + 1 < disegno);
        if attiva {
            d.insert_temp(chiave, (questa, disegno));
        }
        attiva
    })
}

/// Tasti della griglia, quando nessun'altra casella ha il fuoco e nessun menu è aperto: frecce su e giù (record
/// precedente e successivo nella stessa colonna), con Ctrl primo e ultimo record, Pagina su e giù (una schermata di
/// record), frecce destra e sinistra (campo successivo e precedente del
/// record, finché nel campo non si è scritto), Fine e Home (ultimo e primo campo del record; con Ctrl della tabella),
/// Invio (modifica la cella attiva), Ctrl+C (copia la selezione).
fn tastiera(
    ui: &Ui,
    id: &str,
    stato: &mut StatoGriglia,
    dati: &dyn DatiGriglia,
    altezza: f32,
    azioni: &mut Azioni,
) {
    let id_modifica = Id::unique((id, "modifica"));
    let fuoco = ui.memory(egui::Memory::focused);
    if fuoco.is_some_and(|f| f != id_modifica) || egui::Popup::is_any_open(ui.ctx()) {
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
    let (fine, inizio, ctrl, pagina_su, pagina_giu) = ui.input(|i| {
        (
            i.key_pressed(egui::Key::End),
            i.key_pressed(egui::Key::Home),
            i.modifiers.command,
            i.key_pressed(egui::Key::PageUp),
            i.key_pressed(egui::Key::PageDown),
        )
    });
    // ⇦ ⇨ Fine Home cambiano campo se c'è una cella attiva e nel campo non si è scritto (altrimenti muovono il
    // cursore nel testo)
    if stato.cella.is_some() && !stato.scritto() {
        if destra || sinistra {
            // ultimo campo dell'ultimo record (o primo del primo): fermi, anche con il tasto tenuto premuto
            let mostrate = stato.vista.mostrate();
            let bordo = if destra {
                mostrate.last()
            } else {
                mostrate.first()
            };
            if stato.cella.as_ref() == bordo
                && stato.record_a(if destra { 1 } else { -1 }).is_none()
            {
                return;
            }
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
    // Spazio cambia la casella di spunta della cella attiva, come in Access (una volta per pressione)
    let spazio = ui.input(|i| {
        i.events.iter().any(|e| {
            matches!(
                e,
                egui::Event::Key {
                    key: egui::Key::Space,
                    pressed: true,
                    repeat: false,
                    ..
                }
            )
        })
    });
    if spazio
        && stato.modifica.is_none()
        && let Some((r, c)) = stato.riga_corrente().zip(stato.cella)
        && let Some(si) = dati.casella(r, c)
    {
        azioni.spunta = Some((r, c, !si));
        return;
    }
    // in modifica Ctrl+C lo fa la casella di testo, tranne sulle password: la casella a pallini non copia
    let password_in_modifica = stato.modifica.is_some()
        && !stato.scritto()
        && stato
            .riga_corrente()
            .zip(stato.cella)
            .is_some_and(|(r, c)| dati.nascosta(r, c));
    let scelto = stato.cella.is_some() || stato.selezione != Selezione::Nessuna;
    if copia && scelto && (stato.modifica.is_none() || password_in_modifica) {
        ui.ctx().copy_text(stato.copia(dati));
    }
    // di quanti record ci si sposta: una schermata meno una riga, uno, o fino in fondo con Ctrl
    #[allow(clippy::cast_possible_truncation)]
    let schermata = ((stato.vista_y / altezza) as isize - 1).max(1);
    let righe = match (su, giu, pagina_su, pagina_giu) {
        (true, ..) if ctrl => isize::MIN,
        (_, true, ..) if ctrl => isize::MAX,
        (true, ..) => -1,
        (_, true, ..) => 1,
        (_, _, true, _) => -schermata,
        (.., true) => schermata,
        _ => 0,
    };
    if righe != 0 {
        // già sul primo o sull'ultimo record: niente da fare, anche con il tasto tenuto premuto
        if let Some(record) = stato.record_a(righe) {
            azioni.conferma = stato.modifica.is_some();
            azioni.sposta = Some(Spostamento::Vai(record));
        }
    } else if invio && stato.modifica.is_none() && fuoco.is_none() {
        stato.comincia_modifica(dati);
    }
}

/// Esegue le azioni raccolte durante il disegno; restituisce l'errore, se c'è.
fn esegui(stato: &mut StatoGriglia, dati: &mut dyn DatiGriglia, azioni: Azioni) -> Option<Errore> {
    let mut errore = None;
    // prima si conferma la modifica in corso (anche quando si clicca un'altra cella o si cambia record)
    let cambia_cella = azioni.cella.is_some()
        || azioni.spunta.is_some()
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
        stato.copiato = None;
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
        stato.selezione = Selezione::Record;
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
    if let Some((c, si)) = azioni.spunta_tutte {
        stato.cella = None;
        stato.selezione = Selezione::Nessuna;
        let righe = stato.indice().to_vec();
        let esito = match dati.sola_lettura() {
            Some(motivo) => Err(Errore::nuovo("lib_egui::griglia::spunta #02#", motivo)),
            None => dati.spunta_tutte(&righe, c, si),
        };
        // anche con un errore qualche riga può essere cambiata
        stato.cambiato();
        if let Err(e) = esito {
            stato.avviso = Some(e.to_string());
            errore = Some(e);
        }
    }
    if let Some((riga, c, si)) = azioni.spunta {
        if let Some(posizione) = stato.indice().iter().position(|r| *r == riga) {
            stato.sposta(Spostamento::Vai(posizione), stato.visibili());
            stato.scorri = false;
        }
        stato.cella = Some(c);
        stato.selezione = Selezione::Nessuna;
        let esito = match dati.sola_lettura() {
            Some(motivo) => Err(Errore::nuovo("lib_egui::griglia::spunta #01#", motivo)),
            None => dati.scrivi(riga, c, if si { "True" } else { "False" }),
        };
        match esito {
            Ok(()) => stato.cambiato(),
            Err(e) => {
                stato.avviso = Some(e.to_string());
                errore = Some(e);
            }
        }
    }
    if let Some((colonna, davanti_a)) = azioni.porta
        && colonna != davanti_a
        && let Some(posizione) = stato.vista.ordine.iter().position(|c| *c == davanti_a)
    {
        stato.vista.sposta(colonna, posizione);
    }
    if azioni.nuovo {
        match stato.nuovo_record(dati) {
            // il primo campo del record nuovo è subito pronto per scrivere
            Ok(()) if dati.sola_lettura().is_none() => stato.comincia_modifica(dati),
            Ok(()) => {}
            Err(e) => {
                stato.avviso = Some(e.to_string());
                errore = Some(e);
            }
        }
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
        let testo = String::from_utf8(in_excel(&righe_come_si_vede(&d, &s))).unwrap();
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

    /// Un disegno senza finestra con gli eventi dati; restituisce i testi copiati negli appunti.
    fn disegna(
        ctx: &egui::Context,
        s: &mut StatoGriglia,
        g: &mut dyn DatiGriglia,
        eventi: Vec<egui::Event>,
    ) -> Vec<String> {
        let ingresso = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0))),
            events: eventi,
            ..Default::default()
        };
        let uscita = ctx.run_ui(ingresso, |ui| {
            mostra(ui, "prova", s, g);
        });
        let copiati = uscita
            .platform_output
            .commands
            .iter()
            .filter_map(|c| match c {
                egui::OutputCommand::CopyText(t) => Some(t.clone()),
                _ => None,
            })
            .collect();
        uscita.drop_without_applying_deltas();
        copiati
    }

    /// Clic del mouse (pressione e rilascio, in due disegni) al centro dell'elemento `id`.
    fn clic(ctx: &egui::Context, s: &mut StatoGriglia, g: &mut dyn DatiGriglia, id: Id) {
        let p = ctx.read_response(id).unwrap().rect.center();
        for pressed in [true, false] {
            let bottone = egui::Event::PointerButton {
                pos: p,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            disegna(ctx, s, g, vec![egui::Event::PointerMoved(p), bottone]);
        }
    }

    #[test]
    fn clic_sul_titolo_e_ctrl_c_copiano_la_colonna() {
        let ctx = egui::Context::default();
        let mut g = GrigliaInMemoria::esempio(5);
        let mut s = StatoGriglia::default();
        for _ in 0..2 {
            disegna(&ctx, &mut s, &mut g, vec![]);
        }
        // prima una cella (in modifica), poi il titolo: la colonna si copia comunque
        clic(
            &ctx,
            &mut s,
            &mut g,
            Id::unique(("prova", "cella", 1usize, 1usize)),
        );
        clic(
            &ctx,
            &mut s,
            &mut g,
            Id::unique(("prova", "titolo", 0usize)),
        );
        assert_eq!(s.selezione, Selezione::Colonna(0));
        disegna(&ctx, &mut s, &mut g, vec![]);
        let copiati = disegna(&ctx, &mut s, &mut g, vec![egui::Event::Copy]);
        assert_eq!(copiati, ["R00001\nR00002\nR00003\nR00004\nR00005"]);
    }

    /// Griglia di prova con la colonna 1 a caselle di spunta: resta in elenco solo chi non è spuntato, come nelle due
    /// pagine del pulitore.
    struct ConSpunta(Vec<(usize, bool)>);

    impl ConSpunta {
        /// Le righe non spuntate.
        fn aperte(&self) -> Vec<usize> {
            (0..self.0.len()).filter(|r| !self.0[*r].1).collect()
        }
    }

    impl DatiGriglia for ConSpunta {
        fn colonne(&self) -> Vec<Colonna> {
            vec![Colonna::nuova("N", 80.0), Colonna::nuova("Sì/No", 80.0)]
        }
        fn righe(&self) -> usize {
            self.aperte().len()
        }
        fn cella(&self, riga: usize, colonna: usize) -> String {
            match (self.aperte().get(riga), colonna) {
                (Some(r), 0) => self.0[*r].0.to_string(),
                (Some(_), _) => "False".to_owned(),
                _ => String::new(),
            }
        }
        fn casella(&self, _riga: usize, colonna: usize) -> Option<bool> {
            (colonna == 1).then_some(false)
        }
        fn scrivi(&mut self, riga: usize, colonna: usize, testo: &str) -> Risultato<()> {
            assert_eq!((colonna, testo), (1, "True"));
            let r = self.aperte()[riga];
            self.0[r].1 = true;
            Ok(())
        }
        fn sola_lettura(&self) -> Option<String> {
            None
        }
        fn aggiungi(&mut self) -> Risultato<usize> {
            Ok(0)
        }
        fn elimina(&mut self, _riga: usize) -> Risultato<()> {
            Ok(())
        }
        fn versione(&self) -> u64 {
            self.0.iter().filter(|r| r.1).count() as u64
        }
    }

    #[test]
    fn casella_di_spunta_con_il_mouse_e_con_spazio() {
        let ctx = egui::Context::default();
        let mut g = ConSpunta((1..=5).map(|n| (n, false)).collect());
        let mut s = StatoGriglia::default();
        for _ in 0..2 {
            disegna(&ctx, &mut s, &mut g, vec![]);
        }
        let casella = Id::unique(("prova", "spunta", 1usize, 1usize));
        let spuntate = |g: &ConSpunta| g.0.iter().filter(|r| r.1).map(|r| r.0).collect::<Vec<_>>();
        // il doppio clic toglie dall'elenco solo la riga cliccata, non quella che ne prende il posto
        clic(&ctx, &mut s, &mut g, casella);
        clic(&ctx, &mut s, &mut g, casella);
        assert_eq!(spuntate(&g), [2]);
        assert!(s.modifica.is_none(), "mai la casella di testo");
        // Spazio sulla cella attiva; Invio non apre il testo
        let tasto = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        disegna(&ctx, &mut s, &mut g, vec![tasto(egui::Key::Enter)]);
        assert!(s.modifica.is_none());
        disegna(&ctx, &mut s, &mut g, vec![tasto(egui::Key::Space)]);
        assert_eq!(spuntate(&g), [2, 3]);
        // la casella sotto il titolo prende il posto del filtro e vale solo per le righe che si vedono
        assert!(
            ctx.read_response(Id::unique(("prova", "filtro", 1usize)))
                .is_none()
        );
        let tutte = Id::unique(("prova", "spunta_tutte", 1usize));
        s.filtra_colonna(0, "4");
        disegna(&ctx, &mut s, &mut g, vec![]);
        clic(&ctx, &mut s, &mut g, tutte);
        assert_eq!(spuntate(&g), [2, 3, 4]);
        s.filtra_colonna(0, "");
        // oltre il tempo del doppio clic
        let dopo = egui::RawInput {
            time: Some(100.0),
            ..Default::default()
        };
        ctx.run_ui(dopo, |_| {}).drop_without_applying_deltas();
        disegna(&ctx, &mut s, &mut g, vec![]);
        clic(&ctx, &mut s, &mut g, tutte);
        assert_eq!(spuntate(&g), [1, 2, 3, 4, 5]);
    }

    /// Griglia di prova con la colonna 0 collegamento e la colonna 1 nascosta (come le password).
    struct Segreta(GrigliaInMemoria);

    impl DatiGriglia for Segreta {
        fn colonne(&self) -> Vec<Colonna> {
            self.0.colonne()
        }
        fn righe(&self) -> usize {
            self.0.righe()
        }
        fn cella(&self, riga: usize, colonna: usize) -> String {
            if colonna == 1 {
                "•••".to_owned()
            } else {
                self.0.cella(riga, colonna)
            }
        }
        fn valore(&self, riga: usize, colonna: usize) -> String {
            self.0.cella(riga, colonna)
        }
        fn nascosta(&self, _riga: usize, colonna: usize) -> bool {
            colonna == 1
        }
        fn link(&self, colonna: usize) -> bool {
            colonna == 0
        }
        fn sola_lettura(&self) -> Option<String> {
            None
        }
        fn aggiungi(&mut self) -> Risultato<usize> {
            self.0.aggiungi()
        }
        fn elimina(&mut self, riga: usize) -> Risultato<()> {
            self.0.elimina(riga)
        }
        fn scrivi(&mut self, riga: usize, colonna: usize, testo: &str) -> Risultato<()> {
            self.0.scrivi(riga, colonna, testo)
        }
    }

    #[test]
    fn doppio_clic_sul_link_e_copia_della_password() {
        let ctx = egui::Context::default();
        let mut g = Segreta(GrigliaInMemoria::con_righe(
            "PROVA_LINK",
            vec![Colonna::nuova("URL", 200.0), Colonna::nuova("PW", 100.0)],
            &[&["https://a.it", "uno"], &["https://b.it", "due"]],
        ));
        let mut s = StatoGriglia::default();
        for _ in 0..2 {
            disegna(&ctx, &mut s, &mut g, vec![]);
        }
        // doppio clic su un campo modificabile: il primo clic apre la modifica, il secondo arriva alla casella
        let p = ctx
            .read_response(Id::unique(("prova", "cella", 1usize, 0usize)))
            .unwrap()
            .rect
            .center();
        let mut aperto = None;
        for pressed in [true, false, true, false] {
            let bottone = egui::Event::PointerButton {
                pos: p,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            disegna(
                &ctx,
                &mut s,
                &mut g,
                vec![egui::Event::PointerMoved(p), bottone],
            );
            aperto = aperto.or(s.link_attivato);
        }
        assert_eq!(aperto, Some((1, 0)));
        // password in modifica (a pallini): Ctrl+C copia il valore vero; poi la colonna intera
        let cella = Id::unique(("prova", "cella", 0usize, 1usize));
        clic(&ctx, &mut s, &mut g, cella);
        disegna(&ctx, &mut s, &mut g, vec![]);
        assert!(s.modifica.is_some());
        assert_eq!(
            disegna(&ctx, &mut s, &mut g, vec![egui::Event::Copy]),
            ["uno"]
        );
        clic(
            &ctx,
            &mut s,
            &mut g,
            Id::unique(("prova", "titolo", 1usize)),
        );
        disegna(&ctx, &mut s, &mut g, vec![]);
        assert_eq!(
            disegna(&ctx, &mut s, &mut g, vec![egui::Event::Copy]),
            ["uno\ndue"]
        );
        // un record nuovo è subito in modifica
        s.nuovo_record(&mut g).unwrap();
        assert_eq!(g.righe(), 3);
    }

    #[test]
    fn campo_filtro_sotto_il_titolo() {
        let ctx = egui::Context::default();
        let mut g = Segreta(GrigliaInMemoria::con_righe(
            "PROVA_FILTRI",
            vec![Colonna::nuova("URL", 200.0), Colonna::nuova("PW", 100.0)],
            &[&["https://a.it", "uno"], &["https://b.it", "due"]],
        ));
        let mut s = StatoGriglia::default();
        for _ in 0..2 {
            disegna(&ctx, &mut s, &mut g, vec![]);
        }
        let scrivi = |s: &mut StatoGriglia, g: &mut Segreta, c: usize, t: &str| {
            clic(&ctx, s, g, Id::unique(("prova", "filtro", c)));
            disegna(&ctx, s, g, vec![egui::Event::Text(t.to_owned())]);
            disegna(&ctx, s, g, vec![]);
        };
        // parte di parola, senza maiuscole
        scrivi(&mut s, &mut g, 0, "B.I");
        assert_eq!(s.indice(), [1]);
        // ✖ toglie il filtro
        let togli = Id::unique(("prova", "togli_filtro", 0usize));
        clic(&ctx, &mut s, &mut g, togli);
        disegna(&ctx, &mut s, &mut g, vec![]);
        assert_eq!(s.visibili(), 2);
        // colonna a pallini: si cerca nel valore vero
        scrivi(&mut s, &mut g, 1, "un");
        assert_eq!(s.indice(), [0]);
        assert_eq!(g.righe(), 2, "scrivere nei filtri non tocca i dati");
        assert_eq!(g.valore(0, 1), "uno");
    }

    #[test]
    fn ultimo_record_fermo_pagine_e_ctrl_frecce() {
        let ctx = egui::Context::default();
        let mut g = GrigliaInMemoria::esempio(200);
        let mut s = StatoGriglia::default();
        for _ in 0..2 {
            disegna(&ctx, &mut s, &mut g, vec![]);
        }
        let mut premi = |s: &mut StatoGriglia, key: egui::Key, modifiers: egui::Modifiers| {
            let tasto = egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            // il tasto con Ctrl vale se anche lo stato dei modificatori lo dice
            disegna(
                &ctx,
                s,
                &mut g,
                vec![egui::Event::ModifiersChanged(modifiers), tasto],
            );
            disegna(&ctx, s, &mut g, vec![]);
            let y = |r: usize| {
                ctx.read_response(Id::unique(("prova", "selettore", r)))
                    .map(|x| x.rect.top())
            };
            (s.scorrimento_y, y(199), y(200))
        };
        let (niente, ctrl) = (egui::Modifiers::NONE, egui::Modifiers::COMMAND);
        // Pagina giù e su: una schermata, anche senza aver scelto una cella
        premi(&mut s, egui::Key::PageDown, niente);
        let pagina = s.corrente;
        assert!(pagina > 5 && pagina < 40, "{pagina}");
        premi(&mut s, egui::Key::PageUp, niente);
        assert_eq!(s.corrente, 0);
        // con una cella in modifica: Ctrl+giù va all'ultimo record e la modifica continua lì
        s.cella = Some(1);
        s.comincia_modifica(&GrigliaInMemoria::esempio(200));
        let fermo = premi(&mut s, egui::Key::ArrowDown, ctrl);
        assert_eq!((s.corrente, s.modifica.is_some()), (199, true));
        assert!(fermo.1.is_some() && fermo.2.is_some(), "si vede il fondo");
        // tasto tenuto premuto sull'ultimo record: niente si muove, nemmeno di un pixel
        for tasto in [egui::Key::ArrowDown, egui::Key::PageDown] {
            for _ in 0..10 {
                assert_eq!(premi(&mut s, tasto, niente), fermo);
            }
        }
        assert_eq!(s.corrente, 199);
        // risalendo dentro la schermata le righe restano ferme e la casella non le sposta
        let su = premi(&mut s, egui::Key::ArrowUp, niente);
        assert_eq!((s.corrente, su), (198, fermo));
        premi(&mut s, egui::Key::ArrowUp, ctrl);
        assert_eq!((s.corrente, s.scorrimento_y), (0, 0.0));
    }
}
