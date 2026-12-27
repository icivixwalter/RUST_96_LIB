//! **Form principale come le maschere di Access**, valida per tutti i progetti e i micro (regola 3.8.13):
//!
//! ```text
//!  menu ad albero:  05_COND > 01 GESTIONE GIURIDICA COND > PARAMETRI CONDOMINIALI   <- pagina e sotto-pagina
//!     CONDOMINI                 (griglia padre)
//!     ESERCIZI DEL CONDOMINIO   (griglia figlia: solo le righe del condominio scelto sopra)
//! ```
//!
//! La form **non si scrive in Rust**: si descrive con un file `FORM.csv` nella cartella del macro o del micro, una
//! riga per griglia (`Pagina;SottoPagina;Gruppo;Titolo;Tabella;CampoPadre;CampoFiglio`). Una riga con `CampoPadre`
//! è figlia della riga prima nella stessa sotto-pagina: mostra solo i record in cui `CampoFiglio` vale quanto
//! `CampoPadre` nel record corrente del padre. I dati sono le tabelle SQLite del macro, in sola lettura finché
//! Access è il proprietario (regola 6.2.3). Colori chiari o scuri da [`crate::colori`].
//!
//! **Semplificata il 2026-12-20 (utente):** niente banda gialla del titolo, niente caselle GESTIONI >>, ATTIVITA,
//! FUNZIONI, STAMPE (sono il menu e le caselle Funzioni e Stampe in alto), niente banda verde del gruppo e
//! niente linguette di pagine e sotto-pagine: pagine e sotto-pagine sono **voci del menu ad albero** di chi chiama
//! ([`indice`] le elenca con il gruppo, [`StatoForm::vai`] apre quella scelta), la posizione e il gruppo li mostra
//! la casella della ricerca in alto. La form disegna solo le griglie.
//!
//! | N.    | Label                  | Cosa fa                                                                      |
//! |-------|------------------------|------------------------------------------------------------------------------|
//! | 01    | DESCRIZIONE            | la form scritta nel file `FORM.csv`                                          |
//! | 01_01 | `Riquadro`             | una griglia della form: pagina, sotto-pagina, gruppo, tabella, padre         |
//! | 01_02 | `leggi_descrizione`    | legge il testo del `FORM.csv` e controlla le righe                           |
//! | 02    | STATO                  | cosa la form ricorda tra un disegno e l'altro                                |
//! | 02_01 | `StatoForm`            | database, riquadri, tabelle aperte, griglie, pagina scelta           |
//! | 02_02 | `StatoForm::da_file`   | prepara la form dal `FORM.csv` (le tabelle si aprono solo quando si vedono)  |
//! | 02_03 | `pagine`, `sotto_pagine` | elenco delle pagine e delle sotto-pagine, nell'ordine del file             |
//! | 03    | DISEGNO                | la form a video                                                              |
//! | 01_03 | `indice`               | pagine, sotto-pagine e gruppo di ognuna, per le voci del menu ad albero      |
//! | 02_04 | `vai`                  | apre la pagina e la sotto-pagina scelte nel menu                             |
//! | 03_02 | `mostra`               | le griglie della sotto-pagina aperta                                         |
//! | 03_04 | `griglie`              | le griglie della sotto-pagina, padre e figlie, divise in altezza            |

use crate::colori::ColoriForm;
use crate::griglia::{self, DatiGriglia, Sottoinsieme, StatoGriglia};
use crate::sqlite::EsploraSqlite;
use base_err::{Errore, Risultato};
use egui_custom::egui::{RichText, Ui, vec2};
use std::path::{Path, PathBuf};

/// Nome del file che descrive la form, nella cartella del macro o del micro.
pub const FILE_FORM: &str = "FORM.csv";
/// Intestazione obbligatoria del file `FORM.csv`.
const INTESTAZIONE: &str = "Pagina;SottoPagina;Gruppo;Titolo;Tabella;CampoPadre;CampoFiglio";

// ============================================================================================================
// 01 DESCRIZIONE
// ============================================================================================================

/// 01_01 RIQUADRO: una griglia della form, come una riga del `FORM.csv`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Riquadro {
    /// Pagina del tab control (per esempio `01 GESTIONE GIURIDICA COND`).
    pub pagina: String,
    /// Sotto-pagina dentro la pagina (vuota = la pagina non ha sotto-pagine).
    pub sotto: String,
    /// Testo della banda verde del gruppo (vuoto = niente banda).
    pub gruppo: String,
    /// Titolo sopra la griglia.
    pub titolo: String,
    /// Tabella SQLite (per esempio `05_ANAG_TB01_CONDOMINI`).
    pub tabella: String,
    /// Colonna del padre il cui valore filtra questa griglia (vuota = griglia principale).
    pub campo_padre: String,
    /// Colonna di questa tabella che deve valere quanto `campo_padre`.
    pub campo_figlio: String,
}

/// 01_02 LEGGI LA DESCRIZIONE: le righe del `FORM.csv` (separatore `;`, prima riga l'intestazione, righe vuote e
/// righe che cominciano con `#` saltate). Errore se l'intestazione è diversa, se una riga non ha 7 campi o la
/// tabella, se un figlio non ha un padre prima di sé nella stessa sotto-pagina.
pub fn leggi_descrizione(testo: &str) -> Risultato<Vec<Riquadro>> {
    const QUI: &str = "lib_egui::form::leggi_descrizione #01#";
    // 01_02_01 intestazione
    let mut righe = testo
        .lines()
        .map(|r| r.trim_start_matches('\u{feff}').trim_end());
    if righe.next() != Some(INTESTAZIONE) {
        return Err(Errore::nuovo(
            QUI,
            format!("la prima riga di {FILE_FORM} deve essere: {INTESTAZIONE}"),
        ));
    }
    // 01_02_02 una riga per griglia
    let mut riquadri: Vec<Riquadro> = Vec::new();
    for (n, riga) in righe.enumerate() {
        if riga.trim().is_empty() || riga.starts_with('#') {
            continue;
        }
        let campi: Vec<&str> = riga.split(';').map(str::trim).collect();
        let [
            pagina,
            sotto,
            gruppo,
            titolo,
            tabella,
            campo_padre,
            campo_figlio,
        ] = campi[..]
        else {
            return Err(Errore::nuovo(
                QUI,
                format!("riga {}: servono 7 campi separati da ;", n + 2),
            ));
        };
        if pagina.is_empty() || tabella.is_empty() {
            return Err(Errore::nuovo(
                QUI,
                format!("riga {}: mancano la pagina o la tabella", n + 2),
            ));
        }
        // 01_02_03 un figlio ha bisogno di un padre prima di sé, nella stessa sotto-pagina
        let ha_padre = riquadri
            .last()
            .is_some_and(|p| p.pagina == pagina && p.sotto == sotto);
        if !campo_padre.is_empty() && (campo_figlio.is_empty() || !ha_padre) {
            return Err(Errore::nuovo(
                QUI,
                format!(
                    "riga {}: una griglia figlia vuole CampoFiglio e il padre nella riga prima",
                    n + 2
                ),
            ));
        }
        riquadri.push(Riquadro {
            pagina: pagina.to_owned(),
            sotto: sotto.to_owned(),
            gruppo: gruppo.to_owned(),
            titolo: titolo.to_owned(),
            tabella: tabella.to_owned(),
            campo_padre: campo_padre.to_owned(),
            campo_figlio: campo_figlio.to_owned(),
        });
    }
    Ok(riquadri)
}

/// Una pagina della form per il menu ad albero: nome e sotto-pagine, ognuna con il suo gruppo (un solo elemento con
/// il nome vuoto se la pagina non ha sotto-pagine).
pub type PaginaIndice = (String, Vec<(String, String)>);

/// 01_03 INDICE: pagine e sotto-pagine nell'ordine del file, con il gruppo della prima griglia di ognuna (per
/// esempio `GESTIONE CONDOMINI E ESERCIZI`): chi chiama ne fa le voci del menu ad albero.
#[must_use]
pub fn indice(riquadri: &[Riquadro]) -> Vec<PaginaIndice> {
    let mut pagine: Vec<PaginaIndice> = Vec::new();
    for r in riquadri {
        if !pagine.iter().any(|(p, _)| *p == r.pagina) {
            pagine.push((r.pagina.clone(), Vec::new()));
        }
        if let Some((_, sotto)) = pagine.iter_mut().find(|(p, _)| *p == r.pagina)
            && !sotto.iter().any(|(s, _)| *s == r.sotto)
        {
            sotto.push((r.sotto.clone(), r.gruppo.clone()));
        }
    }
    pagine
}

// ============================================================================================================
// 02 STATO
// ============================================================================================================

/// 02_01 STATO DELLA FORM: cosa resta tra un disegno e l'altro.
pub struct StatoForm {
    /// Database SQLite del macro.
    database: PathBuf,
    /// Le griglie descritte nel `FORM.csv`.
    riquadri: Vec<Riquadro>,
    /// Tabella aperta di ogni riquadro (`None` finché la sua pagina non si guarda).
    tabelle: Vec<Option<Result<EsploraSqlite, Errore>>>,
    /// Stato della griglia di ogni riquadro (record corrente, filtri, viste).
    griglie: Vec<StatoGriglia>,
    /// Pagina scelta.
    pagina: usize,
    /// Sotto-pagina scelta.
    sotto: usize,
}

impl StatoForm {
    /// 02_02 PREPARA: legge il `FORM.csv` (`descrizione`) della form sul database `database`.
    /// Errore se il file non si legge o non è scritto bene ([`leggi_descrizione`]).
    pub fn da_file(database: &Path, descrizione: &Path) -> Risultato<Self> {
        let testo = std::fs::read_to_string(descrizione).map_err(|e| {
            Errore::nuovo(
                "lib_egui::form::da_file #01#",
                format!("{} non letto: {e}", descrizione.display()),
            )
        })?;
        Ok(Self::nuova(database, leggi_descrizione(&testo)?))
    }

    /// 02_02_01 form dai riquadri già letti.
    #[must_use]
    pub fn nuova(database: &Path, riquadri: Vec<Riquadro>) -> Self {
        let n = riquadri.len();
        Self {
            database: database.to_path_buf(),
            riquadri,
            tabelle: (0..n).map(|_| None).collect(),
            griglie: (0..n).map(|_| StatoGriglia::default()).collect(),
            pagina: 0,
            sotto: 0,
        }
    }

    /// 02_03 PAGINE: i nomi delle pagine, nell'ordine del file.
    #[must_use]
    pub fn pagine(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for r in &self.riquadri {
            if !v.contains(&r.pagina) {
                v.push(r.pagina.clone());
            }
        }
        v
    }

    /// 02_03_01 SOTTO-PAGINE della pagina `pagina`, nell'ordine del file.
    #[must_use]
    pub fn sotto_pagine(&self, pagina: &str) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for r in self.riquadri.iter().filter(|r| r.pagina == pagina) {
            if !v.contains(&r.sotto) {
                v.push(r.sotto.clone());
            }
        }
        v
    }

    /// 02_03_02 i riquadri (posizioni) della pagina e sotto-pagina scelte.
    fn riquadri_scelti(&self) -> Vec<usize> {
        let pagina = self.pagine().get(self.pagina).cloned().unwrap_or_default();
        let sotto = self
            .sotto_pagine(&pagina)
            .get(self.sotto)
            .cloned()
            .unwrap_or_default();
        (0..self.riquadri.len())
            .filter(|i| self.riquadri[*i].pagina == pagina && self.riquadri[*i].sotto == sotto)
            .collect()
    }

    /// 02_03_03 le griglie principali della sotto-pagina aperta (senza padre): su queste vale la ricerca in alto; le
    /// figlie seguono il record scelto nel padre e hanno i loro campi filtro.
    fn principali(&self) -> Vec<usize> {
        let mut scelti = self.riquadri_scelti();
        let prima = scelti.first().copied();
        scelti.retain(|i| Some(*i) == prima || self.riquadri[*i].campo_padre.is_empty());
        scelti
    }

    /// 02_03_04 RICERCA della sotto-pagina aperta; `None` se non ha griglie.
    #[must_use]
    pub fn ricerca(&self) -> Option<&str> {
        let prima = *self.principali().first()?;
        self.griglie.get(prima).map(StatoGriglia::ricerca)
    }

    /// 02_03_05 CERCA `testo` nelle griglie principali della sotto-pagina aperta.
    pub fn cerca(&mut self, testo: &str) {
        for i in self.principali() {
            if let Some(g) = self.griglie.get_mut(i) {
                g.cerca(testo);
            }
        }
    }

    /// 02_04 VAI alla pagina `pagina` e alla sotto-pagina `sotto` (posizioni di [`indice`]), scelte nel menu.
    pub fn vai(&mut self, pagina: usize, sotto: usize) {
        self.pagina = pagina;
        self.sotto = sotto;
    }
}

// ============================================================================================================
// 03 DISEGNO
// ============================================================================================================

/// 03_02 MOSTRA LA FORM: le griglie della pagina e sotto-pagina aperte (si scelgono nel menu, [`StatoForm::vai`]).
/// Restituisce l'errore da mostrare nella riga di stato, se c'è.
pub fn mostra(ui: &mut Ui, stato: &mut StatoForm) -> Option<Errore> {
    griglie(ui, stato)
}

/// 03_04 GRIGLIE della sotto-pagina scelta: le griglie una sotto l'altra, divise in
/// altezza; una figlia mostra solo le righe collegate al record corrente del padre.
fn griglie(ui: &mut Ui, stato: &mut StatoForm) -> Option<Errore> {
    let scelti = stato.riquadri_scelti();
    if scelti.is_empty() {
        ui.label("La form non ha griglie: si descrivono nel FORM.csv.");
        return None;
    }
    // 03_04_02 le tabelle della sotto-pagina si aprono la prima volta che si vedono
    for &i in &scelti {
        if stato.tabelle[i].is_none() {
            stato.tabelle[i] = Some(EsploraSqlite::apri_tabella(
                &stato.database,
                &stato.riquadri[i].tabella,
            ));
        }
    }
    // 03_04_03 altezza di ogni griglia: lo spazio diviso in parti uguali
    #[allow(clippy::cast_precision_loss)]
    let altezza = ((ui.available_height() / scelti.len() as f32) - 26.0).max(160.0);
    let larghezza = ui.available_width();
    let mut errore = None;
    let mut padre: Option<usize> = None;
    for &i in &scelti {
        let r = stato.riquadri[i].clone();
        ui.label(RichText::new(&r.titolo).strong());
        // 03_04_04 valore del padre (colonna campo_padre del suo record corrente)
        let valore = padre
            .filter(|_| !r.campo_padre.is_empty())
            .map(|p| valore_corrente(stato, p, &r.campo_padre));
        let id = format!("form_{}_{i}", r.tabella);
        let (tabella, griglia) = (&mut stato.tabelle[i], &mut stato.griglie[i]);
        ui.allocate_ui(vec2(larghezza, altezza), |ui| match tabella {
            Some(Ok(esplora)) => {
                // 03_04_05 griglia figlia: solo le righe collegate; griglia principale: tutta la tabella
                let e = match &valore {
                    Some(v) => griglia::mostra(
                        ui,
                        &id,
                        griglia,
                        &mut Sottoinsieme::dove(esplora, &r.campo_figlio, v),
                    ),
                    None => griglia::mostra(ui, &id, griglia, esplora),
                };
                if e.is_some() {
                    errore = e;
                }
            }
            Some(Err(e)) => {
                ui.label(RichText::new(format!("⚠ {e}")).color(ColoriForm::di(ui).segnale));
            }
            None => {}
        });
        padre = Some(i);
    }
    errore
}

/// 03_04_06 valore della colonna `colonna` nel record corrente del riquadro `p` (vuoto se non c'è).
fn valore_corrente(stato: &StatoForm, p: usize, colonna: &str) -> String {
    let (Some(Some(Ok(esplora))), Some(griglia)) = (stato.tabelle.get(p), stato.griglie.get(p))
    else {
        return String::new();
    };
    let indice = esplora.colonne().iter().position(|c| c.titolo == colonna);
    match (griglia.riga_corrente(), indice) {
        (Some(riga), Some(c)) => esplora.cella(riga, c),
        _ => String::new(),
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::unwrap_used)]
    use super::*;

    /// Descrizione di prova: una pagina con padre e figlia, una seconda pagina senza sotto-pagine.
    const PROVA: &str = "Pagina;SottoPagina;Gruppo;Titolo;Tabella;CampoPadre;CampoFiglio\n\
        # commento\n\
        01 GIUR;PARAMETRI;GESTIONE;CONDOMINI;T_COND;;\n\
        01 GIUR;PARAMETRI;GESTIONE;ESERCIZI;T_ESER;ID_COND;ID_COND\n\
        02 ESER;;;ESERCIZI;T_ESER;;\n";

    #[test]
    fn descrizione_letta() {
        let r = leggi_descrizione(PROVA).unwrap();
        assert_eq!(r.len(), 3);
        let i = indice(&r);
        assert_eq!(i.len(), 2);
        assert_eq!(i[0].1, [("PARAMETRI".to_owned(), "GESTIONE".to_owned())]);
        assert_eq!(i[1].1, [(String::new(), String::new())]);
        assert_eq!(r[1].campo_padre, "ID_COND");
        let f = StatoForm::nuova(Path::new("x.sqlite"), r);
        assert_eq!(f.pagine(), ["01 GIUR", "02 ESER"]);
        assert_eq!(f.sotto_pagine("01 GIUR"), ["PARAMETRI"]);
        assert_eq!(f.riquadri_scelti(), [0, 1]);
        let mut f = f;
        f.vai(1, 0);
        assert_eq!(f.riquadri_scelti(), [2]);
    }

    #[test]
    fn descrizione_sbagliata() {
        assert!(
            leggi_descrizione("A;B\n").is_err(),
            "intestazione sbagliata"
        );
        let senza_padre = format!("{INTESTAZIONE}\n01;;;FIGLIA;T;ID;ID\n");
        assert!(
            leggi_descrizione(&senza_padre).is_err(),
            "figlia senza padre"
        );
        let corta = format!("{INTESTAZIONE}\n01;;;T\n");
        assert!(leggi_descrizione(&corta).is_err(), "riga corta");
    }
}
