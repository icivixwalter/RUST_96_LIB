//! Tabella a griglia **valida per tutti i progetti**, con il navigatore dei record come in Access:
//!
//! `<<  <  [ 8000 ] di 12000  >  >>   +  -`
//!
//! - `<<` primo, `<` precedente, `>` successivo, `>>` ultimo record; nella casella si scrive il numero del record
//!   a cui andare (contatore); accanto il totale.
//! - `+` aggiunge un record (le righe aumentano) e lo rende corrente; `-` elimina il record corrente.
//! - Clic su una riga: diventa il record corrente. La riga corrente ha il segno `▶` e resta in vista.
//! - Anche con molte righe (decine di migliaia) si disegnano solo quelle visibili (`show_rows`).
//!
//! Ogni progetto dà i suoi dati implementando [`DatiGriglia`] (in memoria, SQLite, ...): il navigatore, il contatore
//! e il disegno sono scritti una volta sola, qui. Per le prove c'è [`GrigliaInMemoria`].

use base_err::{Errore, Risultato};
use egui_custom::egui::{self, Align, Layout, RichText, ScrollArea, Ui};

/// Altezza di una riga della griglia.
const ALTEZZA_RIGA: f32 = 22.0;
/// Larghezza della colonna con il segno della riga corrente (`▶`).
const LARGHEZZA_SEGNO: f32 = 22.0;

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
    /// Le colonne, nell'ordine in cui si vedono.
    fn colonne(&self) -> Vec<Colonna>;
    /// Quanti record ci sono.
    fn righe(&self) -> usize;
    /// Il testo della cella (`riga` e `colonna` partono da 0); vuoto se fuori dai limiti.
    fn cella(&self, riga: usize, colonna: usize) -> String;
    /// Aggiunge un record vuoto e restituisce la sua posizione (diventa il record corrente).
    fn aggiungi(&mut self) -> Risultato<usize>;
    /// Elimina il record in posizione `riga`.
    fn elimina(&mut self, riga: usize) -> Risultato<()>;
}

/// Griglia con i dati in memoria: righe di testi. Per le prove e per i dati piccoli.
#[derive(Debug, Clone, Default)]
pub struct GrigliaInMemoria {
    /// Le colonne.
    colonne: Vec<Colonna>,
    /// Le righe: un testo per colonna.
    dati: Vec<Vec<String>>,
}

impl GrigliaInMemoria {
    /// Griglia vuota con le colonne date.
    pub const fn nuova(colonne: Vec<Colonna>) -> Self {
        Self {
            colonne,
            dati: Vec::new(),
        }
    }

    /// Griglia di prova con `quante` righe numerate (codice, descrizione, importo, data), per provare navigatore e
    /// contatore con molti record.
    pub fn esempio(quante: usize) -> Self {
        let mut g = Self::nuova(vec![
            Colonna::nuova("Codice", 80.0),
            Colonna::nuova("Descrizione", 260.0),
            Colonna::nuova("Importo", 100.0),
            Colonna::nuova("Data", 100.0),
        ]);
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
        let n = self.dati.len() + 1;
        let mut riga = vec![String::new(); self.colonne.len()];
        if let Some(primo) = riga.first_mut() {
            *primo = format!("R{n:05}");
        }
        self.dati.push(riga);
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
        Ok(())
    }
}

/// Uno spostamento del navigatore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spostamento {
    /// `<<`: primo record.
    Primo,
    /// `<`: record precedente.
    Precedente,
    /// `>`: record successivo.
    Successivo,
    /// `>>`: ultimo record.
    Ultimo,
    /// Al record in posizione data (da 0), scritto nel contatore o scelto con un clic.
    Vai(usize),
}

/// Stato di una griglia: il record corrente. Lo tiene chi mostra la griglia, una per griglia.
#[derive(Debug, Clone, Default)]
pub struct StatoGriglia {
    /// Posizione del record corrente (da 0).
    pub corrente: usize,
    /// Al prossimo disegno la griglia scorre fino al record corrente (dopo un comando del navigatore).
    scorri: bool,
}

impl StatoGriglia {
    /// Applica uno spostamento, sempre dentro i `totale` record (con zero record resta 0); la griglia scorrerà
    /// fino al nuovo record corrente.
    pub fn sposta(&mut self, spostamento: Spostamento, totale: usize) {
        let ultimo = totale.saturating_sub(1);
        self.corrente = match spostamento {
            Spostamento::Primo => 0,
            Spostamento::Precedente => self.corrente.saturating_sub(1),
            Spostamento::Successivo => self.corrente + 1,
            Spostamento::Ultimo => ultimo,
            Spostamento::Vai(n) => n,
        }
        .min(ultimo);
        self.scorri = true;
    }

    /// Aggiunge un record (`+`) e lo rende corrente.
    pub fn aggiungi(&mut self, dati: &mut dyn DatiGriglia) -> Risultato<()> {
        let nuovo = dati.aggiungi()?;
        self.sposta(Spostamento::Vai(nuovo), dati.righe());
        Ok(())
    }

    /// Elimina il record corrente (`-`); il corrente resta nella stessa posizione o va sull'ultimo.
    pub fn elimina(&mut self, dati: &mut dyn DatiGriglia) -> Risultato<()> {
        if dati.righe() == 0 {
            return Ok(());
        }
        dati.elimina(self.corrente)?;
        self.sposta(Spostamento::Vai(self.corrente), dati.righe());
        Ok(())
    }
}

/// Disegna la griglia (intestazione, righe, navigatore in basso) in tutto lo spazio disponibile.
/// Restituisce l'errore di `+` o `-`, se c'è, da mostrare a chi chiama (barra di stato, log).
pub fn mostra(
    ui: &mut Ui,
    id: &str,
    stato: &mut StatoGriglia,
    dati: &mut dyn DatiGriglia,
) -> Option<Errore> {
    let mut errore = None;
    let altezza_navigatore = ui.spacing().interact_size.y + 12.0;
    let altezza_righe = (ui.available_height() - altezza_navigatore).max(ALTEZZA_RIGA * 3.0);
    let colonne = dati.colonne();
    let totale = dati.righe();
    let mut scelta = None;
    // scorrimento orizzontale comune a intestazione e righe; dentro, quello verticale delle sole righe
    ScrollArea::horizontal()
        .id_salt((id, "orizzontale"))
        .max_height(altezza_righe)
        .show(ui, |ui| {
            intestazione(ui, &colonne);
            let passo = ALTEZZA_RIGA + ui.spacing().item_spacing.y;
            let mut verticale = ScrollArea::vertical()
                .id_salt((id, "verticale"))
                .auto_shrink([false, false])
                .max_height(altezza_righe - passo);
            if stato.scorri {
                // la riga corrente verso il centro della parte visibile
                #[allow(clippy::cast_precision_loss)]
                let posizione = stato.corrente as f32 * passo - altezza_righe / 2.0;
                verticale = verticale.vertical_scroll_offset(posizione.max(0.0));
                stato.scorri = false;
            }
            verticale.show_rows(ui, ALTEZZA_RIGA, totale, |ui, intervallo| {
                for riga in intervallo {
                    if riga_griglia(ui, &colonne, dati, riga, riga == stato.corrente) {
                        scelta = Some(riga);
                    }
                }
            });
        });
    if let Some(riga) = scelta {
        stato.corrente = riga;
    }
    ui.separator();
    if let Some(e) = navigatore(ui, stato, dati) {
        errore = Some(e);
    }
    errore
}

/// Riga dei titoli delle colonne.
fn intestazione(ui: &mut Ui, colonne: &[Colonna]) {
    ui.horizontal(|ui| {
        ui.add_sized([LARGHEZZA_SEGNO, ALTEZZA_RIGA], egui::Label::new(""));
        for c in colonne {
            ui.add_sized(
                [c.larghezza, ALTEZZA_RIGA],
                egui::Label::new(RichText::new(&c.titolo).strong()).truncate(),
            );
        }
    });
}

/// Una riga dei dati: segno `▶` se è la corrente, poi le celle. Restituisce `true` se è stata cliccata.
fn riga_griglia(
    ui: &mut Ui,
    colonne: &[Colonna],
    dati: &dyn DatiGriglia,
    riga: usize,
    corrente: bool,
) -> bool {
    let mut cliccata = false;
    ui.horizontal(|ui| {
        let segno = if corrente { "▶" } else { "" };
        ui.add_sized([LARGHEZZA_SEGNO, ALTEZZA_RIGA], egui::Label::new(segno));
        for (i, c) in colonne.iter().enumerate() {
            let testo = dati.cella(riga, i);
            let cella = ui.add_sized(
                [c.larghezza, ALTEZZA_RIGA],
                egui::Button::selectable(corrente, testo).truncate(),
            );
            cliccata |= cella.clicked();
        }
    });
    cliccata
}

/// Il navigatore dei record: `<< < [n] di N > >>   + -`. Restituisce l'errore di `+` o `-`.
fn navigatore(ui: &mut Ui, stato: &mut StatoGriglia, dati: &mut dyn DatiGriglia) -> Option<Errore> {
    let totale = dati.righe();
    let mut spostamento = None;
    let mut esito = Ok(());
    ui.horizontal(|ui| {
        ui.label("Record:");
        let comandi = [
            ("<<", "Primo record", Spostamento::Primo),
            ("<", "Record precedente", Spostamento::Precedente),
        ];
        for (testo, aiuto, s) in comandi {
            if ui.button(testo).on_hover_text(aiuto).clicked() {
                spostamento = Some(s);
            }
        }
        // contatore: numero del record corrente (da 1), si può scrivere per andare a un record
        let mut numero = if totale == 0 { 0 } else { stato.corrente + 1 };
        let contatore = ui
            .add(
                egui::DragValue::new(&mut numero)
                    .range(usize::from(totale > 0)..=totale)
                    .speed(1.0),
            )
            .on_hover_text(
                "Numero del record corrente: scrivi un numero e premi Invio per andarci",
            );
        if contatore.changed() && numero > 0 {
            spostamento = Some(Spostamento::Vai(numero - 1));
        }
        ui.label(format!("di {totale}"));
        let comandi = [
            (">", "Record successivo", Spostamento::Successivo),
            (">>", "Ultimo record", Spostamento::Ultimo),
        ];
        for (testo, aiuto, s) in comandi {
            if ui.button(testo).on_hover_text(aiuto).clicked() {
                spostamento = Some(s);
            }
        }
        ui.separator();
        if ui
            .button(RichText::new(" + ").strong())
            .on_hover_text("Nuovo record: aggiunge una riga e la rende corrente")
            .clicked()
        {
            esito = stato.aggiungi(dati);
        }
        if ui
            .button(RichText::new(" - ").strong())
            .on_hover_text("Elimina il record corrente")
            .clicked()
        {
            esito = stato.elimina(dati);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(format!("{} colonne", dati.colonne().len())).weak());
        });
    });
    if let Some(s) = spostamento {
        stato.sposta(s, dati.righe());
    }
    esito.err()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn navigatore_resta_nei_limiti() {
        let mut s = StatoGriglia::default();
        s.sposta(Spostamento::Ultimo, 8000);
        assert_eq!(s.corrente, 7999);
        s.sposta(Spostamento::Successivo, 8000);
        assert_eq!(s.corrente, 7999, "dopo l'ultimo resta sull'ultimo");
        s.sposta(Spostamento::Primo, 8000);
        s.sposta(Spostamento::Precedente, 8000);
        assert_eq!(s.corrente, 0, "prima del primo resta sul primo");
        s.sposta(Spostamento::Vai(99_999), 8000);
        assert_eq!(s.corrente, 7999, "un numero troppo grande va sull'ultimo");
        s.sposta(Spostamento::Successivo, 0);
        assert_eq!(s.corrente, 0, "senza record resta 0");
    }

    #[test]
    fn piu_aggiunge_e_meno_elimina() {
        let mut g = GrigliaInMemoria::esempio(3);
        let mut s = StatoGriglia::default();
        assert!(s.aggiungi(&mut g).is_ok());
        assert_eq!(g.righe(), 4, "+ aggiunge una riga");
        assert_eq!(s.corrente, 3, "la riga nuova diventa corrente");
        assert_eq!(g.cella(3, 0), "R00004");
        assert!(s.elimina(&mut g).is_ok());
        assert_eq!(g.righe(), 3, "- toglie la riga corrente");
        assert_eq!(s.corrente, 2, "il corrente va sull'ultimo rimasto");
        assert!(g.elimina(10).is_err(), "un record che non c'è è un errore");
    }

    #[test]
    fn esempio_con_molti_record() {
        let g = GrigliaInMemoria::esempio(8000);
        assert_eq!(g.righe(), 8000);
        assert_eq!(g.cella(7999, 0), "R08000");
        assert_eq!(g.cella(9000, 0), "", "fuori dai limiti: cella vuota");
    }
}
