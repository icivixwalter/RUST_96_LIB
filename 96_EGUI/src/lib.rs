//! Interfaccia comune egui (`EGUI`, livello `96`): **un solo codice per tutte le finestre** del progetto.
//!
//! - Il programma generale e i micro usano l'interfaccia solo da qui: `egui_custom` ed `eframe` sono riesportati
//!   (`lib_egui::egui_custom`, `lib_egui::eframe`), così la versione e le feature si decidono in un posto.
//! - Componenti nostri, validi per tutti i progetti:
//!   - [`griglia`]: tabella a griglia con navigatore dei record `<< < [n] di N > >>`, `+` e `-`;
//!   - [`schede`]: controllo a schede (12 nel programma generale), con schede nascoste o visibili;
//!   - [`barra`]: barra dei menu e delle icone spostabile (alto, basso, libera) e ridimensionabile;
//!   - `sqlite` (feature `sea_orm`): Esplora SQLite, qualunque database dei micro nella griglia, in sola lettura.
//!
//! Regole: `97_REGOLE\REGOLE.md`, capitolo 7 LIB; scheda della libreria esterna: `96_LIB\EGUI_CUSTOM.md`.

pub mod barra;
pub mod griglia;
pub mod schede;
#[cfg(feature = "sea_orm")]
pub mod sqlite;

pub use eframe;
pub use egui_custom;
