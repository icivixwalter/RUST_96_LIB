# EGUI - Interfaccia comune egui: griglia con navigatore, schede, barra spostabile

**Un solo codice per tutte le finestre** (richiesta dell'utente, 2026-12-18): il programma generale e i micro prendono l'interfaccia da qui, crate `lib_egui`, come dipendenza del workspace; niente codice copiato (regola d'oro 4). Regole delle librerie: `97_REGOLE\REGOLE.md`, capitolo 7 LIB; libreria esterna sotto: `96_LIB\EGUI_CUSTOM.md`.

| Modulo | Cosa dà | Come si usa |
|---|---|---|
| `lib_egui::egui_custom`, `lib_egui::eframe` | la libreria esterna e il motore della finestra, riesportati | `use lib_egui::egui_custom::prelude::...` |
| `griglia` | tabella a griglia **per tutti i progetti** con navigatore dei record `<< < [n] di N > >>`, `+` nuovo record, `-` elimina il corrente; disegna solo le righe visibili | il micro implementa `DatiGriglia` sui suoi dati, tiene uno `StatoGriglia` e chiama `griglia::mostra`; per le prove `GrigliaInMemoria::esempio(8000)` |
| `schede` | controllo a schede (12 nel programma generale): all'inizio solo la prima visibile, le altre si mostrano quando servono | `Schede::nuove(12, "titolo")`, `rendi_visibile`, `mostra_tutte`, `mostra(ui, \|ui, n\| ...)` |
| `barra` | contenitore della barra dei menu e delle icone: **in alto, in basso o libera** (si sposta trascinando la maniglia `⠿`, si riaggancia contro il bordo), **dimensione 70-200%**; pulsante a icona che segue la dimensione | `barra::mostra(ui, id, titolo, &mut StatoBarra, \|ui, stato\| ...)` prima del pannello centrale; `StatoBarra::menu_scelte` per un menu |
| `sqlite` (feature `sea_orm`) | **Esplora SQLite**: qualunque database SQLite nella griglia, in **sola lettura** (tabelle e colonne lette dal database, valori in testo, massimo 100000 righe); `esegui` per i lavori asincroni di SeaORM | `EsploraSqlite::apri(file)`, `scegli(n)`, poi `griglia::mostra(..)`; `elenca_database(cartella)`; nel programma generale la scheda Esplora SQLite |

**Dipendenza da `egui_custom`:** solo questo crate la dichiara. Eccezione per ora: i micro che usano le **macro** di `egui_custom` (`FieldValues`, `backend_sea_orm`, oggi `04_TARI`) la dichiarano anche direttamente, perché il codice generato cerca il crate `egui_custom` (si potrà passare a `#[crate_alias("lib_egui::egui_custom")]`, vedi `TODO_96_EGUI.md`).
