# DONE - 96_EGUI (lib_egui)

- 2026-12-18 - modulo `sqlite` (feature `sea_orm`): `EsploraSqlite`, qualunque database SQLite nella griglia, in sola lettura (`mode=ro`, `+`/`-` con avviso), tabelle e colonne lette dal database, valori in testo, al massimo 100000 righe; `elenca_database`; `esegui` comune per SeaORM (prima era solo in `04_TARI`, che ora la usa da qui); 2 test nuovi (9 in tutto)
- 2026-12-18 - costruito il crate: `griglia` (trait `DatiGriglia`, `GrigliaInMemoria`, navigatore `<< < [n] di N > >> + -`, righe visibili con `show_rows`), `schede` (12 schede, prima visibile), `barra` (alto, basso, libera; maniglia `⠿` per sganciare, aggancio ai bordi; dimensione 70-200%; pulsante a icona); riesporta `egui_custom` ed `eframe`; 7 test; usato dal master (`99_MASTER\master`)
- 2026-12-18 - creato dal modello `02_BASE\TEMPLATE_MICRO` (`BAT\NUOVO_MICRO.ps1`) - crate `lib_egui`
