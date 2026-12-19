//! Barra dei menu e delle icone **spostabile e ridimensionabile**, valida per tutte le finestre.
//!
//! - Posizione: in alto, in basso o libera (finestra che si sposta e si allarga a piacere).
//! - Maniglia `⠿` all'inizio della barra: trascinandola la barra si sgancia e diventa libera; una barra libera
//!   portata contro il bordo alto o basso della finestra si riaggancia lì. Clic destro sulla maniglia: posizione e
//!   dimensione.
//! - Dimensione: la scala (dal 70% al 200%) ingrandisce testi e pulsanti della sola barra; in alto e in basso
//!   si può anche trascinare il bordo per cambiarne l'altezza.
//!
//! Il contenuto (menu e icone) lo disegna chi chiama; qui c'è solo il contenitore, uguale per tutti.

use egui_custom::egui::{self, Color32, Id, Panel, Pos2, Response, RichText, Ui};

/// Scala minima della barra.
pub const SCALA_MIN: f32 = 0.7;
/// Scala massima della barra.
pub const SCALA_MAX: f32 = 2.0;
/// Distanza dal bordo della finestra entro cui una barra libera si riaggancia.
const AGGANCIO: f32 = 12.0;

/// Dove sta la barra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PosizioneBarra {
    /// In alto, sotto il bordo della finestra.
    #[default]
    Alto,
    /// In basso, sopra la riga di stato.
    Basso,
    /// Libera: una finestra che si sposta e si ridimensiona.
    Libera,
}

impl PosizioneBarra {
    /// Tutte le posizioni, con il nome per i menu.
    pub const TUTTE: [(Self, &'static str); 3] = [
        (Self::Alto, "In alto"),
        (Self::Basso, "In basso"),
        (Self::Libera, "Libera (si sposta)"),
    ];

    /// La parola salvata nelle impostazioni.
    pub const fn testo(self) -> &'static str {
        match self {
            Self::Alto => "alto",
            Self::Basso => "basso",
            Self::Libera => "libera",
        }
    }

    /// Dalla parola salvata; una parola sconosciuta vale "alto".
    pub fn da_testo(testo: &str) -> Self {
        match testo.trim() {
            "basso" => Self::Basso,
            "libera" => Self::Libera,
            _ => Self::Alto,
        }
    }
}

/// Lo stato della barra: posizione e scala (da salvare), punto in cui si è sganciata.
#[derive(Debug, Clone, PartialEq)]
pub struct StatoBarra {
    /// Posizione.
    pub posizione: PosizioneBarra,
    /// Scala di testi e pulsanti (1.0 = normale).
    pub scala: f32,
    /// Punto in cui mettere la barra appena sganciata (si usa una volta).
    sgancia_in: Option<Pos2>,
}

impl Default for StatoBarra {
    fn default() -> Self {
        Self {
            posizione: PosizioneBarra::Alto,
            scala: 1.0,
            sgancia_in: None,
        }
    }
}

impl StatoBarra {
    /// Stato con posizione e scala salvate (la scala si riporta nei limiti).
    pub fn nuovo(posizione: PosizioneBarra, scala: f32) -> Self {
        Self {
            posizione,
            scala: limita_scala(scala),
            sgancia_in: None,
        }
    }

    /// Righe di menu per scegliere posizione e scala (nella maniglia e nei menu della finestra).
    /// Restituisce `true` se qualcosa è cambiato (da salvare).
    pub fn menu_scelte(&mut self, ui: &mut Ui) -> bool {
        let mut cambiato = false;
        for (p, nome) in PosizioneBarra::TUTTE {
            if ui.radio(self.posizione == p, nome).clicked() {
                self.posizione = p;
                cambiato = true;
            }
        }
        ui.separator();
        let mut percento = self.scala * 100.0;
        if ui
            .add(
                egui::Slider::new(&mut percento, SCALA_MIN * 100.0..=SCALA_MAX * 100.0)
                    .suffix("%")
                    .text("Dimensione"),
            )
            .changed()
        {
            self.scala = limita_scala(percento / 100.0);
            cambiato = true;
        }
        if ui.button("Dimensione normale (100%)").clicked() {
            self.scala = 1.0;
            cambiato = true;
        }
        cambiato
    }
}

/// Riporta la scala tra `SCALA_MIN` e `SCALA_MAX`.
pub const fn limita_scala(scala: f32) -> f32 {
    scala.clamp(SCALA_MIN, SCALA_MAX)
}

/// Disegna la barra nella sua posizione con `contenuto` (menu e icone) e la maniglia `⠿`. Il contenuto riceve
/// lo stato della barra, così un menu può cambiarne posizione e dimensione (`StatoBarra::menu_scelte`).
/// Va chiamata prima del pannello centrale. Restituisce `true` se posizione o scala sono cambiate (da salvare).
pub fn mostra(
    ui: &mut Ui,
    id: &str,
    titolo: &str,
    stato: &mut StatoBarra,
    contenuto: impl FnOnce(&mut Ui, &mut StatoBarra),
) -> bool {
    let mut cambiato = false;
    let corpo = |ui: &mut Ui, stato: &mut StatoBarra| {
        applica_scala(ui, stato.scala);
        ui.horizontal_top(|ui| {
            cambiato |= maniglia(ui, stato);
            ui.vertical(|ui| contenuto(ui, stato));
        });
    };
    match stato.posizione {
        PosizioneBarra::Alto => {
            Panel::top(id)
                .resizable(true)
                .show(ui, |ui| corpo(ui, stato));
        }
        PosizioneBarra::Basso => {
            Panel::bottom(id)
                .resizable(true)
                .show(ui, |ui| corpo(ui, stato));
        }
        PosizioneBarra::Libera => {
            let schermo = ui.ctx().content_rect();
            let mut finestra = egui::Window::new(titolo)
                .id(Id::unique(id).with("libera"))
                .resizable(true)
                .collapsible(false)
                .default_width(schermo.width() * 0.6);
            if let Some(p) = stato.sgancia_in.take() {
                finestra = finestra.current_pos(p);
            }
            let risposta = finestra.show(ui.ctx(), |ui| corpo(ui, stato));
            // rilasciata contro il bordo alto o basso della finestra: si riaggancia lì
            let rilasciata = ui.input(|i| i.pointer.any_released());
            if let Some(r) = risposta
                && rilasciata
                && r.response.rect.width() > 0.0
            {
                if r.response.rect.top() <= schermo.top() + AGGANCIO {
                    stato.posizione = PosizioneBarra::Alto;
                    cambiato = true;
                } else if r.response.rect.bottom() >= schermo.bottom() - AGGANCIO {
                    stato.posizione = PosizioneBarra::Basso;
                    cambiato = true;
                }
            }
        }
    }
    cambiato
}

/// La maniglia `⠿`: trascinata sgancia la barra (diventa libera dove si trova il cursore); clic destro apre le
/// scelte di posizione e dimensione. Restituisce `true` se qualcosa è cambiato.
fn maniglia(ui: &mut Ui, stato: &mut StatoBarra) -> bool {
    let mut cambiato = false;
    let presa = ui
        .add(
            egui::Label::new(RichText::new("⠿").size(20.0 * stato.scala).weak())
                .sense(egui::Sense::click_and_drag()),
        )
        .on_hover_cursor(egui::CursorIcon::Grab)
        .on_hover_text(
            "Trascina per spostare la barra (contro il bordo alto o basso si riaggancia).\n\
             Clic destro: posizione e dimensione.",
        );
    if presa.drag_started() && stato.posizione != PosizioneBarra::Libera {
        stato.posizione = PosizioneBarra::Libera;
        stato.sgancia_in = ui.input(|i| i.pointer.interact_pos());
        cambiato = true;
    }
    presa.context_menu(|ui| {
        cambiato |= stato.menu_scelte(ui);
    });
    cambiato
}

/// Ingrandisce o rimpicciolisce testi, pulsanti e spazi della sola barra.
fn applica_scala(ui: &mut Ui, scala: f32) {
    let stile = ui.style_mut();
    for font in stile.text_styles.values_mut() {
        font.size *= scala;
    }
    stile.spacing.interact_size *= scala;
    stile.spacing.button_padding *= scala;
    stile.spacing.item_spacing *= scala;
}

/// Pulsante della barra a icone: icona colorata e titolo, grandi quanto la scala della barra.
pub fn pulsante(ui: &mut Ui, icona: &str, titolo: &str, colore: Color32) -> Response {
    let grande = egui::TextStyle::Body.resolve(ui.style()).size * 1.2;
    ui.add(egui::Button::new((
        RichText::new(icona).color(colore).size(grande),
        RichText::new(titolo),
    )))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn posizione_salvata_e_riletta() {
        for (p, _) in PosizioneBarra::TUTTE {
            assert_eq!(PosizioneBarra::da_testo(p.testo()), p);
        }
        assert_eq!(PosizioneBarra::da_testo("boh"), PosizioneBarra::Alto);
    }

    #[test]
    fn scala_nei_limiti() {
        assert!((limita_scala(5.0) - SCALA_MAX).abs() < f32::EPSILON);
        assert!((limita_scala(0.1) - SCALA_MIN).abs() < f32::EPSILON);
        assert!((StatoBarra::nuovo(PosizioneBarra::Basso, 1.5).scala - 1.5).abs() < f32::EPSILON);
    }
}
