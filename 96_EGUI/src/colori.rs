//! Colori delle form, **chiari (sfondo bianco) e scuri (sfondo scuro)**, validi per tutto il progetto e per tutti i
//! micro (regola 3.8.12): un solo posto per i colori, un solo tema salvato per tutti i programmi.
//!
//! | N.    | Label                 | Cosa fa                                                                       |
//! |-------|-----------------------|-------------------------------------------------------------------------------|
//! | 01    | COLORI                | i colori di una form, chiari o scuri secondo il tema                          |
//! | 01_01 | `ColoriForm`          | tutti i colori: bande, margini, righe, selezioni, linee, testo                |
//! | 01_02 | `ColoriForm::di`      | sceglie i colori chiari o scuri dal tema di `ui`                              |
//! | 02    | BANDE                 | le bande colorate delle form, come le maschere di Access                      |
//! | 02_01 | `banda_titolo`        | banda gialla del titolo della form (in alto)                                  |
//! | 02_02 | `banda_gruppo`        | banda verde di un gruppo dentro una pagina                                    |
//! | 03    | TEMA SALVATO          | il tema scelto vale per tutti i programmi: `Config\TEMA.txt`                  |
//! | 03_01 | `file_tema`           | percorso del file del tema accanto all'eseguibile                             |
//! | 03_02 | `tema_salvato`        | legge il tema (`scuro` o `chiaro`); `None` se il file non c'è                 |
//! | 03_03 | `salva_tema`          | scrive il tema scelto                                                         |
//! | 03_04 | `applica_tema`        | mette il tema nella finestra (chiaro o scuro)                                 |
//! | 03_05 | `applica_tema_salvato`| all'avvio di un micro: legge il tema salvato e lo applica                     |
//!
//! Uso: ogni form prende i colori con `ColoriForm::di(ui)` e non scrive colori fissi; il programma generale salva
//! la scelta (menu Visualizza, pulsanti Scuro/Chiaro) con [`salva_tema`], i micro la leggono all'avvio con
//! [`applica_tema_salvato`].

use base_err::{Errore, Risultato};
use egui_custom::egui::{self, Color32, Context, RichText, Ui};
use std::path::{Path, PathBuf};

// ============================================================================================================
// 01 COLORI
// ============================================================================================================

/// 01_01 COLORI DELLA FORM: tutti i colori di una form, in una versione chiara e una scura.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColoriForm {
    /// Sfondo della banda del titolo (giallo come Access; ocra scuro nel tema scuro).
    pub titolo_fondo: Color32,
    /// Testo della banda del titolo.
    pub titolo_testo: Color32,
    /// Sfondo della banda di un gruppo (verde).
    pub gruppo_fondo: Color32,
    /// Testo della banda di un gruppo.
    pub gruppo_testo: Color32,
    /// Margine grigio: testate, navigatori, titoli delle colonne.
    pub margine: Color32,
    /// Riga pari della griglia.
    pub riga_chiara: Color32,
    /// Riga dispari della griglia.
    pub riga_grigia: Color32,
    /// Sfondo della cella attiva.
    pub attiva: Color32,
    /// Righe e colonne selezionate, record corrente (azzurro).
    pub selezionata: Color32,
    /// Selettore del record corrente e titolo della colonna selezionata (giallo).
    pub selettore: Color32,
    /// Linee tra le celle.
    pub linea: Color32,
    /// Testo normale.
    pub testo: Color32,
    /// Segnali: cella attiva, ordinamento, filtri, avvisi (rosso).
    pub segnale: Color32,
}

impl ColoriForm {
    /// 01_01_01 colori del tema chiaro (sfondo bianco).
    pub const CHIARI: Self = Self {
        titolo_fondo: Color32::from_rgb(255, 255, 0),
        titolo_testo: Color32::from_rgb(0, 32, 200),
        gruppo_fondo: Color32::from_rgb(153, 204, 0),
        gruppo_testo: Color32::from_rgb(0, 32, 200),
        margine: Color32::from_gray(222),
        riga_chiara: Color32::WHITE,
        riga_grigia: Color32::from_gray(242),
        attiva: Color32::WHITE,
        selezionata: Color32::from_rgb(166, 203, 239),
        selettore: Color32::from_rgb(255, 214, 80),
        linea: Color32::from_gray(205),
        testo: Color32::from_gray(20),
        segnale: Color32::from_rgb(220, 60, 60),
    };

    /// 01_01_02 colori del tema scuro (sfondo scuro): stessi significati, toni che non abbagliano.
    pub const SCURI: Self = Self {
        titolo_fondo: Color32::from_rgb(120, 100, 0),
        titolo_testo: Color32::from_rgb(255, 240, 160),
        gruppo_fondo: Color32::from_rgb(60, 90, 20),
        gruppo_testo: Color32::from_rgb(220, 240, 190),
        margine: Color32::from_gray(55),
        riga_chiara: Color32::from_gray(30),
        riga_grigia: Color32::from_gray(40),
        attiva: Color32::from_gray(15),
        selezionata: Color32::from_rgb(40, 70, 110),
        selettore: Color32::from_rgb(200, 160, 40),
        linea: Color32::from_gray(70),
        testo: Color32::from_gray(225),
        segnale: Color32::from_rgb(240, 90, 90),
    };

    /// 01_02 SCEGLI: i colori chiari o scuri secondo il tema di `ui`.
    #[must_use]
    pub fn di(ui: &Ui) -> Self {
        if ui.visuals().dark_mode {
            Self::SCURI
        } else {
            Self::CHIARI
        }
    }
}

// ============================================================================================================
// 02 BANDE
// ============================================================================================================

/// 02_00 banda colorata larga quanto lo spazio, con il testo al centro (usata da titolo e gruppo).
fn banda(ui: &mut Ui, testo: &str, fondo: Color32, colore: Color32, grandezza: f32) {
    egui::Frame::new()
        .fill(fondo)
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(testo).size(grandezza).strong().color(colore));
            });
        });
}

/// 02_01 BANDA DEL TITOLO: la banda gialla in alto nella form (per esempio "GESTIONE 05_COND › 05_ANAG").
pub fn banda_titolo(ui: &mut Ui, testo: &str) {
    let c = ColoriForm::di(ui);
    banda(ui, testo, c.titolo_fondo, c.titolo_testo, 18.0);
}

/// 02_02 BANDA DEL GRUPPO: la banda verde di un gruppo dentro una pagina (per esempio "GESTIONE CONDOMINI").
pub fn banda_gruppo(ui: &mut Ui, testo: &str) {
    let c = ColoriForm::di(ui);
    banda(ui, testo, c.gruppo_fondo, c.gruppo_testo, 15.0);
}

// ============================================================================================================
// 03 TEMA SALVATO
// ============================================================================================================

/// 03_01 FILE DEL TEMA: `<cartella>\Config\TEMA.txt`, accanto agli eseguibili (tutti in `98_TARGET\<profilo>`).
#[must_use]
pub fn file_tema(cartella: &Path) -> PathBuf {
    cartella.join("Config").join("TEMA.txt")
}

/// 03_02 LEGGI: `Some(true)` = scuro, `Some(false)` = chiaro, `None` se il file non c'è o non dice niente.
#[must_use]
pub fn tema_salvato(cartella: &Path) -> Option<bool> {
    let testo = std::fs::read_to_string(file_tema(cartella)).ok()?;
    match testo.trim().to_lowercase().as_str() {
        "scuro" => Some(true),
        "chiaro" => Some(false),
        _ => None,
    }
}

/// 03_03 SALVA: scrive `scuro` o `chiaro`; errore se la cartella `Config` non si crea o il file non si scrive.
pub fn salva_tema(cartella: &Path, scuro: bool) -> Risultato<()> {
    const QUI: &str = "lib_egui::colori::salva_tema #01#";
    let file = file_tema(cartella);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| Errore::nuovo(QUI, format!("{} non creata: {e}", dir.display())))?;
    }
    std::fs::write(&file, if scuro { "scuro" } else { "chiaro" })
        .map_err(|e| Errore::nuovo(QUI, format!("{} non scritto: {e}", file.display())))
}

/// 03_04 APPLICA: mette nella finestra il tema scuro o chiaro.
pub fn applica_tema(ctx: &Context, scuro: bool) {
    ctx.set_theme(if scuro {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
}

/// 03_05 APPLICA IL TEMA SALVATO: per i micro, al primo disegno. Legge il tema salvato accanto all'eseguibile
/// (scelto nel programma generale) e lo applica; se non c'è, chiaro.
pub fn applica_tema_salvato(ctx: &Context) {
    // 03_05_01 cartella dell'eseguibile: lì c'è Config\TEMA.txt
    let cartella = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    // 03_05_02 tema salvato, o chiaro
    let scuro = cartella.as_deref().and_then(tema_salvato).unwrap_or(false);
    applica_tema(ctx, scuro);
}

#[cfg(test)]
mod test {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn tema_salvato_e_riletto() {
        let dir = std::env::temp_dir().join(format!("lib_egui_tema_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(tema_salvato(&dir), None, "senza file: nessun tema");
        salva_tema(&dir, true).unwrap();
        assert_eq!(tema_salvato(&dir), Some(true));
        salva_tema(&dir, false).unwrap();
        assert_eq!(tema_salvato(&dir), Some(false));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn chiari_e_scuri_diversi() {
        assert_ne!(
            ColoriForm::CHIARI.riga_chiara,
            ColoriForm::SCURI.riga_chiara
        );
        assert_eq!(
            ColoriForm::CHIARI.riga_chiara,
            Color32::WHITE,
            "tema chiaro: sfondo bianco"
        );
    }
}
