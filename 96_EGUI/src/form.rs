//! **Form principale come le maschere di Access**, valida per tutti i progetti e i micro (regola 3.8.13):
//!
//! ```text
//!  [            GESTIONE 05_COND            ]  <- banda gialla del titolo
//!  GESTIONI >> [....▾]  ATTIVITA [....▾]  FUNZIONI [....▾]  STAMPE [....▾]
//!  | 01 GESTIONE GIURIDICA COND | 02 ESERCIZI |            <- pagine (tab control)
//!     | PARAMETRI CONDOMINIALI | ANAGRAFICA |               <- sotto-pagine
//!     [        GESTIONE CONDOMINI E ESERCIZI        ]       <- banda verde del gruppo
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
//! | N.    | Label                  | Cosa fa                                                                      |
//! |-------|------------------------|------------------------------------------------------------------------------|
//! | 01    | DESCRIZIONE            | la form scritta nel file `FORM.csv`                                          |
//! | 01_01 | `Riquadro`             | una griglia della form: pagina, sotto-pagina, gruppo, tabella, padre         |
//! | 01_02 | `leggi_descrizione`    | legge il testo del `FORM.csv` e controlla le righe                           |
//! | 02    | STATO                  | cosa la form ricorda tra un disegno e l'altro                                |
//! | 02_01 | `StatoForm`            | titolo, database, riquadri, tabelle aperte, griglie, pagina scelta           |
//! | 02_02 | `StatoForm::da_file`   | prepara la form dal `FORM.csv` (le tabelle si aprono solo quando si vedono)  |
//! | 02_03 | `pagine`, `sotto_pagine` | elenco delle pagine e delle sotto-pagine, nell'ordine del file             |
//! | 03    | DISEGNO                | la form a video                                                              |
//! | 03_01 | `Casella`              | una casella combinata dell'intestazione (ATTIVITA, FUNZIONI, STAMPE)         |
//! | 03_02 | `mostra`               | titolo, caselle, pagine, sotto-pagine, gruppo e griglie                      |
//! | 03_03 | `caselle`              | GESTIONI >> (le pagine) e le caselle date da chi chiama                      |
//! | 03_04 | `griglie`              | le griglie della sotto-pagina, padre e figlie, divise in altezza            |

use crate::colori::{self, ColoriForm};
use crate::griglia::{self, DatiGriglia, Sottoinsieme, StatoGriglia};
use crate::sqlite::EsploraSqlite;
use base_err::{Errore, Risultato};
use egui_custom::egui::{self, RichText, Ui, vec2};
use egui_custom::style::{ButtonVariant, tab_button};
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

// ============================================================================================================
// 02 STATO
// ============================================================================================================

/// 02_01 STATO DELLA FORM: cosa resta tra un disegno e l'altro.
pub struct StatoForm {
    /// Titolo nella banda gialla.
    titolo: String,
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
    /// 02_02 PREPARA: legge il `FORM.csv` (`descrizione`) della form `titolo` sul database `database`.
    /// Errore se il file non si legge o non è scritto bene ([`leggi_descrizione`]).
    pub fn da_file(titolo: &str, database: &Path, descrizione: &Path) -> Risultato<Self> {
        let testo = std::fs::read_to_string(descrizione).map_err(|e| {
            Errore::nuovo(
                "lib_egui::form::da_file #01#",
                format!("{} non letto: {e}", descrizione.display()),
            )
        })?;
        Ok(Self::nuova(titolo, database, leggi_descrizione(&testo)?))
    }

    /// 02_02_01 form dai riquadri già letti.
    #[must_use]
    pub fn nuova(titolo: &str, database: &Path, riquadri: Vec<Riquadro>) -> Self {
        let n = riquadri.len();
        Self {
            titolo: titolo.to_owned(),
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
}

// ============================================================================================================
// 03 DISEGNO
// ============================================================================================================

/// 03_01 CASELLA dell'intestazione: etichetta (per esempio `ATTIVITA`) e voci (id restituito, testo mostrato).
#[derive(Debug, Clone, Default)]
pub struct Casella {
    /// Etichetta nel riquadro giallo a sinistra della casella.
    pub etichetta: String,
    /// Voci: (id restituito da [`mostra`], testo mostrato).
    pub voci: Vec<(String, String)>,
}

/// 03_02 MOSTRA LA FORM. Restituisce l'id della voce scelta in una delle `caselle` (chi chiama la apre) e
/// l'errore da mostrare nella riga di stato, se c'è.
pub fn mostra(
    ui: &mut Ui,
    stato: &mut StatoForm,
    caselle: &[Casella],
) -> (Option<String>, Option<Errore>) {
    // 03_02_01 titolo nella banda gialla
    colori::banda_titolo(ui, &stato.titolo);
    // 03_02_02 caselle GESTIONI >>, ATTIVITA, FUNZIONI, STAMPE
    let scelta = intestazione(ui, stato, caselle);
    // 03_02_03 pagine (tab control)
    let pagine = stato.pagine();
    ui.horizontal_wrapped(|ui| {
        for (i, p) in pagine.iter().enumerate() {
            if tab_button(ui, p, ButtonVariant::Primary, stato.pagina == i).clicked() {
                stato.pagina = i;
                stato.sotto = 0;
            }
        }
    });
    // 03_02_04 sotto-pagine, se la pagina ne ha più di una o una con un nome
    let pagina = pagine.get(stato.pagina).cloned().unwrap_or_default();
    let sotto = stato.sotto_pagine(&pagina);
    if sotto.len() > 1 || sotto.first().is_some_and(|s| !s.is_empty()) {
        ui.horizontal_wrapped(|ui| {
            ui.add_space(16.0);
            for (i, s) in sotto.iter().enumerate() {
                if ui.selectable_label(stato.sotto == i, s).clicked() {
                    stato.sotto = i;
                }
            }
        });
    }
    ui.separator();
    // 03_02_05 gruppo e griglie della sotto-pagina
    let errore = griglie(ui, stato);
    (scelta, errore)
}

/// 03_03 CASELLE dell'intestazione: GESTIONI >> elenca le pagine e le sotto-pagine (e ci va), le altre vengono da
/// chi chiama; restituisce l'id della voce scelta in una delle altre.
fn intestazione(ui: &mut Ui, stato: &mut StatoForm, caselle: &[Casella]) -> Option<String> {
    let c = ColoriForm::di(ui);
    let etichetta = |ui: &mut Ui, testo: &str| {
        egui::Frame::new()
            .fill(c.titolo_fondo)
            .inner_margin(egui::Margin::symmetric(6, 2))
            .show(ui, |ui| {
                ui.label(RichText::new(testo).strong().color(c.titolo_testo))
            });
    };
    let mut scelta = None;
    ui.horizontal_wrapped(|ui| {
        // 03_03_01 GESTIONI >>: le pagine e sotto-pagine della form
        etichetta(ui, "🗂 GESTIONI >>");
        let mut vai = None;
        egui::ComboBox::from_id_salt(("form_gestioni", &stato.titolo))
            .selected_text("")
            .width(160.0)
            .show_ui(ui, |ui| {
                for (i, p) in stato.pagine().iter().enumerate() {
                    for (j, s) in stato.sotto_pagine(p).iter().enumerate() {
                        let testo = if s.is_empty() {
                            p.clone()
                        } else {
                            format!("{p} › {s}")
                        };
                        if ui.selectable_label(false, testo).clicked() {
                            vai = Some((i, j));
                        }
                    }
                }
            });
        if let Some((i, j)) = vai {
            stato.pagina = i;
            stato.sotto = j;
        }
        // 03_03_02 le altre caselle: la voce scelta torna a chi chiama
        for casella in caselle {
            ui.add_space(8.0);
            etichetta(ui, &casella.etichetta);
            egui::ComboBox::from_id_salt(("form_casella", &stato.titolo, &casella.etichetta))
                .selected_text("")
                .width(160.0)
                .show_ui(ui, |ui| {
                    if casella.voci.is_empty() {
                        ui.label(RichText::new("(nessuna voce ancora)").weak());
                    }
                    for (id, testo) in &casella.voci {
                        if ui.selectable_label(false, testo).clicked() {
                            scelta = Some(id.clone());
                        }
                    }
                });
        }
    });
    scelta
}

/// 03_04 GRIGLIE della sotto-pagina scelta: banda del gruppo, poi le griglie una sotto l'altra, divise in
/// altezza; una figlia mostra solo le righe collegate al record corrente del padre.
fn griglie(ui: &mut Ui, stato: &mut StatoForm) -> Option<Errore> {
    let scelti = stato.riquadri_scelti();
    let Some(primo) = scelti.first().copied() else {
        ui.label("La form non ha griglie: si descrivono nel FORM.csv.");
        return None;
    };
    // 03_04_01 banda verde del gruppo
    let gruppo = stato.riquadri[primo].gruppo.clone();
    if !gruppo.is_empty() {
        colori::banda_gruppo(ui, &gruppo);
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
        assert_eq!(r[1].campo_padre, "ID_COND");
        let f = StatoForm::nuova("PROVA", Path::new("x.sqlite"), r);
        assert_eq!(f.pagine(), ["01 GIUR", "02 ESER"]);
        assert_eq!(f.sotto_pagine("01 GIUR"), ["PARAMETRI"]);
        assert_eq!(f.riquadri_scelti(), [0, 1]);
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
