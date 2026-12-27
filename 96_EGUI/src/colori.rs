//! Colori delle form, **chiari (sfondo bianco) e scuri (sfondo scuro)**, validi per tutto il progetto e per tutti i
//! micro (regola 3.8.12): un solo posto per i colori, un solo tema salvato per tutti i programmi.
//!
//! | N.    | Label                 | Cosa fa                                                                       |
//! |-------|-----------------------|-------------------------------------------------------------------------------|
//! | 01    | COLORI                | i colori di una form, chiari o scuri secondo il tema                          |
//! | 01_01 | `ColoriForm`          | tutti i colori: bande, margini, righe, selezioni, linee, testo                |
//! | 01_02 | `ColoriForm::di`      | sceglie i colori chiari o scuri dal tema di `ui`                              |
//! | 01_03 | `comandi_visibili`    | pulsanti, contatori e testi a pieno contrasto sulle fasce grigie delle tabelle |
//! | 02    | BANDE                 | tolte il 2026-12-20 (utente): titolo e gruppo stanno nella casella della ricerca |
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
use egui_custom::egui::{self, Color32, Context, Ui};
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

/// 01_03 COMANDI VISIBILI: in `ui` i pulsanti, i contatori e i testi si leggono anche sul margine grigio (utente,
/// 2026-12-22): fondo bianco (scuro: grigio medio) con il bordo, testo pieno; al passaggio del mouse azzurro.
pub fn comandi_visibili(ui: &mut Ui) {
    let colori = ColoriForm::di(ui);
    let (fondo, bordo) = if ui.visuals().dark_mode {
        (Color32::from_gray(85), Color32::from_gray(150))
    } else {
        (Color32::WHITE, Color32::from_gray(110))
    };
    let stili = &mut ui.visuals_mut().widgets;
    stili.noninteractive.fg_stroke.color = colori.testo;
    for (stile, fondo) in [
        (&mut stili.inactive, fondo),
        (&mut stili.hovered, colori.selezionata),
        (&mut stili.active, colori.selettore),
        (&mut stili.open, colori.selezionata),
    ] {
        stile.bg_fill = fondo;
        stile.weak_bg_fill = fondo;
        stile.bg_stroke = egui::Stroke::new(1.0, bordo);
        stile.fg_stroke.color = colori.testo;
    }
}

// ============================================================================================================
// 02 BANDE
// ============================================================================================================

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

/// Carattere dei menu, dei pulsanti e dei testi (utente, 2026-12-22: i menu erano troppo piccoli).
pub const CARATTERE_TESTI: f32 = 15.0;
/// Carattere delle scritte secondarie: descrizioni nel menu ad albero, zoom e tema, riga di stato.
pub const CARATTERE_PICCOLO: f32 = 13.0;

/// Porta i caratteri di menu, pulsanti e testi alla grandezza minima leggibile, nei temi chiaro e scuro. Si chiama
/// una volta, dopo aver applicato i temi; lo zoom del programma li ingrandisce ancora.
pub fn caratteri_leggibili(ctx: &egui::Context) {
    ctx.all_styles_mut(|stile| {
        for (nome, minimo) in [
            (egui::TextStyle::Body, CARATTERE_TESTI),
            (egui::TextStyle::Button, CARATTERE_TESTI),
            (egui::TextStyle::Small, CARATTERE_PICCOLO),
        ] {
            if let Some(font) = stile.text_styles.get_mut(&nome) {
                font.size = font.size.max(minimo);
            }
        }
    });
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

    #[test]
    fn menu_leggibili_nei_due_temi() {
        let ctx = egui::Context::default();
        caratteri_leggibili(&ctx);
        for tema in [egui::Theme::Dark, egui::Theme::Light] {
            let stile = ctx.style_of(tema);
            for (nome, minimo) in [
                (egui::TextStyle::Button, CARATTERE_TESTI),
                (egui::TextStyle::Small, CARATTERE_PICCOLO),
            ] {
                assert!(nome.resolve(&stile).size >= minimo);
            }
        }
    }
}
