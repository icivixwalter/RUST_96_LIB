//! Interfaccia comune egui (`EGUI`, livello `96`): **un solo codice per tutte le finestre** del progetto.
//!
//! - Il programma generale e i micro usano l'interfaccia solo da qui: `egui_custom` ed `eframe` sono riesportati
//!   (`lib_egui::egui_custom`, `lib_egui::eframe`), così la versione e le feature si decidono in un posto.
//! - Componenti nostri, validi per tutti i progetti:
//!   - [`griglia`]: tabella a griglia con navigatore dei record `<< < [n] di N > >>`, `+` e `-`;
//!   - [`colori`]: colori delle form chiari (sfondo bianco) e scuri, bande del titolo e dei gruppi, tema unico salvato;
//!   - [`schede`]: controllo a schede (12 nel programma generale), con schede nascoste o visibili;
//!   - [`barra`]: barra dei menu e delle icone spostabile (alto, basso, libera) e ridimensionabile;
//!   - [`intestazione`]: label della posizione (base `RUST_PROJECT`), ricerca nelle tabelle della pagina aperta,
//!     e barra dei pulsanti (XLS, PDF, cartella, pulsanti del micro);
//!   - [`pdf`]: una tabella (titolo e righe) in un file PDF A4 orizzontale, per la stampa;
//!   - `form` (feature `sea_orm`): form principale come le maschere di Access, descritta da un `FORM.csv`;
//!   - `sqlite` (feature `sea_orm`): Esplora SQLite, qualunque database dei micro nella griglia, in sola lettura.
//!
//! Regole: `97_REGOLE\REGOLE.md`, capitolo 7 LIB; scheda della libreria esterna: `96_LIB\EGUI_CUSTOM.md`.

pub mod barra;
pub mod colori;
#[cfg(feature = "sea_orm")]
pub mod form;
pub mod griglia;
pub mod intestazione;
pub mod pdf;
pub mod schede;
#[cfg(feature = "sea_orm")]
pub mod sqlite;

pub use eframe;
pub use egui_custom;
