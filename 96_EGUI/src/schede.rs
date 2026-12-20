//! Controllo a schede del corpo centrale, valido per tutte le finestre.
//!
//! - Un numero fisso di schede (12 nel programma generale): all'inizio è visibile solo la prima, da riempire con le funzioni;
//!   le altre si mostrano quando servono (`mostra_tutte` o `rendi_visibile`).
//! - In alto la fila delle linguette delle schede visibili (va a capo se la finestra è stretta), sotto il contenuto
//!   della scheda scelta, disegnato da chi chiama.
//! - Linguette **come il tab control di Access** (utente, 2026-12-20): numerate (`01 PAGINA`, `02 RATE TARI`), una
//!   riga sola, **leggibili**: carattere grande quanto i dati delle tabelle e in grassetto, bordo scuro sottile; la
//!   scelta ha lo sfondo della voce scelta nel menu ad albero e il bordo rosso. [`linguetta`] è la sola funzione
//!   che le disegna, per tutte le finestre (schede del programma, documenti della pagina).

use crate::colori::ColoriForm;
use crate::griglia::CARATTERE_INIZIALE;
use egui_custom::egui::{self, Response, RichText, Stroke, Ui};

/// Numero di schede del corpo centrale del programma generale.
pub const SCHEDE_MASTER: usize = 12;

/// Una scheda: titolo e se si vede.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scheda {
    /// Titolo sulla linguetta.
    pub titolo: String,
    /// La linguetta si vede.
    pub visibile: bool,
}

/// Lo stato del controllo a schede.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schede {
    /// Le schede, nell'ordine delle linguette.
    pub schede: Vec<Scheda>,
    /// Posizione della scheda scelta.
    pub scelta: usize,
}

impl Schede {
    /// `quante` schede: la prima si chiama `prima` ed è l'unica visibile, le altre "Scheda 2", "Scheda 3", ...
    pub fn nuove(quante: usize, prima: &str) -> Self {
        let schede = (0..quante)
            .map(|i| Scheda {
                titolo: if i == 0 {
                    prima.to_owned()
                } else {
                    format!("Scheda {}", i + 1)
                },
                visibile: i == 0,
            })
            .collect();
        Self { schede, scelta: 0 }
    }

    /// Dà il titolo alla scheda `n` e la rende visibile (per riempirla con una funzione).
    pub fn rendi_visibile(&mut self, n: usize, titolo: &str) {
        if let Some(s) = self.schede.get_mut(n) {
            titolo.clone_into(&mut s.titolo);
            s.visibile = true;
        }
    }

    /// Mostra tutte le schede (`true`) o solo quelle con un titolo dato, cioè la prima e quelle rese visibili
    /// con [`Self::rendi_visibile`] (`false`); se la scelta resta nascosta torna alla prima.
    pub fn mostra_tutte(&mut self, tutte: bool, con_titolo: &[usize]) {
        for (i, s) in self.schede.iter_mut().enumerate() {
            s.visibile = tutte || i == 0 || con_titolo.contains(&i);
        }
        if !self.schede.get(self.scelta).is_some_and(|s| s.visibile) {
            self.scelta = 0;
        }
    }

    /// Tutte le schede si vedono.
    pub fn tutte_visibili(&self) -> bool {
        self.schede.iter().all(|s| s.visibile)
    }

    /// Disegna le linguette e, sotto, il contenuto della scheda scelta con `contenuto(ui, posizione)`.
    pub fn mostra(&mut self, ui: &mut Ui, contenuto: impl FnOnce(&mut Ui, usize)) {
        fila(ui, |ui| {
            for (i, s) in self.schede.iter().enumerate() {
                if s.visibile
                    && linguetta(ui, &titolo_numerato(i, &s.titolo), i == self.scelta).clicked()
                {
                    self.scelta = i;
                }
            }
        });
        contenuto(ui, self.scelta);
    }
}

/// Titolo della linguetta come in Access: numero a due cifre e titolo in maiuscolo (`01 PAGINA`).
pub fn titolo_numerato(posizione: usize, titolo: &str) -> String {
    format!("{:02} {}", posizione + 1, titolo.to_uppercase())
}

/// Fila di linguette: una riga (a capo solo se la finestra è stretta), linguette vicine, una riga sottile sotto.
pub fn fila(ui: &mut Ui, linguette: impl FnOnce(&mut Ui)) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        linguette(ui);
    });
    ui.separator();
}

/// Una linguetta come quelle del tab control di Access: carattere dei dati delle tabelle, in grassetto, con il bordo
/// scuro sottile; la scelta ha lo sfondo della voce scelta nel menu ad albero (colore di selezione del tema, lo stesso
/// di `selectable_label`) e il bordo rosso, perché risalti la pagina aperta.
pub fn linguetta(ui: &mut Ui, testo: &str, scelta: bool) -> Response {
    let colori = ColoriForm::di(ui);
    let selezione = ui.visuals().selection;
    let mut etichetta = RichText::new(testo).size(CARATTERE_INIZIALE).strong();
    let pulsante = if scelta {
        etichetta = etichetta.color(selezione.stroke.color);
        egui::Button::new(etichetta)
            .fill(selezione.bg_fill)
            .stroke(Stroke::new(2.0, colori.segnale))
    } else {
        etichetta = etichetta.color(colori.testo);
        egui::Button::new(etichetta)
            .fill(colori.margine)
            .stroke(Stroke::new(1.0, colori.testo))
    };
    ui.add(pulsante)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn dodici_schede_solo_la_prima_visibile() {
        let s = Schede::nuove(SCHEDE_MASTER, "Pagina");
        assert_eq!(s.schede.len(), 12);
        assert_eq!(s.schede.iter().filter(|x| x.visibile).count(), 1);
        assert_eq!(s.schede.first().map(|x| x.titolo.as_str()), Some("Pagina"));
        assert_eq!(
            s.schede.get(11).map(|x| x.titolo.as_str()),
            Some("Scheda 12")
        );
    }

    #[test]
    fn titolo_come_access() {
        assert_eq!(titolo_numerato(0, "Pagina"), "01 PAGINA");
        assert_eq!(titolo_numerato(11, "Rate TARI"), "12 RATE TARI");
    }

    #[test]
    fn mostra_e_nasconde() {
        let mut s = Schede::nuove(12, "Pagina");
        s.rendi_visibile(1, "Griglia");
        s.mostra_tutte(true, &[1]);
        assert!(s.tutte_visibili());
        s.scelta = 7;
        s.mostra_tutte(false, &[1]);
        assert_eq!(s.schede.iter().filter(|x| x.visibile).count(), 2);
        assert_eq!(
            s.scelta, 0,
            "la scheda scelta nascosta: si torna alla prima"
        );
    }
}
