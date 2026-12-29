# EGUI_CUSTOM - libreria di componenti grafici (egui)

Scheda della libreria esterna da cui si **prelevano i componenti** per l'interfaccia dei micro. Aggiornata: 2026-12-29.
Stato: **adottata** (decisione **D6** dell'utente, 2026-12-17): la usano il programma generale (`99_PROG\programma_generale`) e il micro pilota `04_CASA\04_TARI` (con la feature `sea_orm`, `97_REGOLE\REGOLE.md`, capitolo 6 SQLITE). Dal 2026-12-18 la si usa attraverso il crate **`lib_egui`** (`96_LIB\96_EGUI`, richiesta dell'utente: "un solo codice per gestire tutte le egui"): la riesporta insieme a `eframe` e aggiunge griglia con navigatore, schede e barra spostabile (`README_EGUI.MD`); la dipendenza diretta resta solo per i micro che usano le sue macro (oggi `04_TARI`).

**VIETATO MODIFICARLA E FARE PUSH VERSO L'ORIGINALE** (né commit né modifiche né `cargo fmt --all` da `RUST_PROJECT`; `97_REGOLE\REGOLE.md`, regola 7.4; `CLAUDE.md`, regola d'oro 14). Si aggiorna con `K` A; dopo un aggiornamento si confrontano i commit dall'ultimo letto e si aggiorna questa scheda.

## Dove sta e che cos'è
| Voce | Valore |
|---|---|
| Cartella locale | `94_CRAT\egui_custom` (regola 7.5); dal 2026-12-29 è l'unica |
| Origine | `https://github.com/redjack96/egui_custom` (non pubblicata su crates.io) |
| Versione | `0.1.0`, ultimo commit letto `f8818ed3` del 2026-12-29 (62 commit, letti i titoli: crate `egui_custom_backup` per backup e ripristino, app per Android, `KanbanBoard`, zoom delle immagini, PDF di tabelle e dettagli, storia delle operazioni, `page_tabs` e `section_tabs`, tipi `Numeric` e `Percentage`. **Da cambiare nelle app:** `#[backend_sea_orm(..)]` diventa `#[backend(DatabaseBackend::..)]`, con `new(modulo::Entity)` se la tabella comincia con una cifra, come le nostre; il genere del nome sta in `translation_keys!`; `translate_lib_key` riceve `&dyn AnyKey`). Prima `912bb05c` del 2026-12-24 (6 commit, #563-#590: `ReadScope` = righe e campi riservati leggibili per utente nel server REST, `BrowserHistory::typed_page`, tessere di riepilogo con il numero che rotola, letture rifiutate per privilegi senza errori né nuovi tentativi; solo aggiunte). Prima `904c1ed2` del 2026-12-23: `#[record]` ora si chiama `#[display_row]`, cestino a cascata, `update_many`, tema Aurora e temi Glass. Prima `bc9908d4` del 2026-12-19 (21 commit dal `416d7520` del 2026-12-13, #525-#545: **egui ed eframe 0.38**, server REST `egui_custom_server`, `side_menu_toggle`, `breakdown_bars`, `action_button_selected`, `animations::ripple`, `ReadFilter`, chiavi esterne con `#[references(T)]`) |
| Base | `egui` / `eframe` 0.38, edizione 2024; gira su Windows, macOS, Linux e WebAssembly |
| Idea | si scrive una `struct` Rust con `#[derive(FieldValues)]` e si ottengono tabella CRUD, form, validazioni, filtri, paginazione e salvataggio |
| Documenti | indice `docs\README.md`, una pagina per area (elenco sotto); regole della libreria nel suo `CLAUDE.md` |

## Come si usa nel progetto (proposta)
- **Non si copia il codice** (regola d'oro 4 e `97_REGOLE\REGOLE.md`, capitolo 7 LIB): si usa come dipendenza Cargo, dal 2026-12-23 dalla copia unica `94_CRAT\egui_custom` (regola 7.5).
- Se serve a più micro, si avvolge in un crate di servizio `96_LIB\96_EGUI` -> `lib_egui` (codice `EGUI` da mettere nel catalogo), che dipende solo da `egui_custom` e da `02_BASE`; i micro usano `lib_egui`.
- Le regole della libreria sono vicine alle nostre: Clippy `pedantic` + `nursery` in negazione, niente `unwrap`/`expect`/`panic` fuori dai test (regola d'oro 5).
- Il salvataggio dei dati (`Backend<T>`): in memoria, file JSON, **SeaORM con SQLite** (feature `sea_orm`, tocca la decisione **D2** e `97_REGOLE\REGOLE.md`, capitolo 6 SQLITE), client REST.

## Crate della libreria
| Crate | Contenuto |
|---|---|
| `egui_custom` | l'interfaccia: `CustomTable<T>`, `Form<T>`, `Field`, widget, calendari, `ResponsiveGrid`, `Card`, `Fab`, `GlobalPopup`, stile, `EguiStarter` (avvio desktop e web) |
| `egui_custom_common` | tipi comuni: riflessione dei campi, `Money`, `Picture`, `Color`, traduzioni (i18n), `InMemoryBackend` |
| `egui_custom_backend` | `Backend<T>`: `JsonBackend`, `DatabaseBackend` (SeaORM), `ApiBackend` (REST), hook, `Registry` |
| `egui_custom_backup` | backup e ripristino dei dati di un'app: database (feature `sea_orm`) e file JSON insieme; guida `docs\backup.md` |
| `egui_custom_iam` | utenti, password Argon2id, blocco dopo tentativi errati, recupero password; con `roles` ruoli e privilegi |
| `egui_custom_macros` | macro: `FieldValues`, `#[enum_value]`, `#[localization_key]`, `#[supported_language]`, `#[backend_api_server]` |
| `egui_custom_test_runner` | **Collaudo** (programma `collaudo`): esegue e mostra i test dei progetti Rust |

## Elenco dei .md dei componenti (`docs\`)
| File | Componente | Breve descrizione |
|---|---|---|
| `README.md` | indice | indice della documentazione, scopo, crate, feature, esempi |
| `data-model.md` | modello dei dati | valori tipizzati, riflessione dei campi, la derive `FieldValues`, tipo -> widget, `Picture`, `Money`, `Shared`/`Common`, traduzioni |
| `macros.md` | macro | attributi della struct e dei campi (`#[label]`, `#[combobox]`, `#[currency]`, `#[validation]`...), combobox, liste di tag, autocompletamento |
| `fields.md` | campi | `Field` e i widget dei campi: testo, numeri (`NumberEdit`), importi (`CurrencyEdit`), date e ore, tag, password, errori di validazione |
| `form.md` | form | `Form<T>` da solo o nella tabella: ordine dei campi, valori iniziali, chiusura (Esc, modifiche non salvate) |
| `table.md` | **tabella CRUD** | `CustomTable<T>`: inserisci, modifica, elimina, filtri per colonna, ordinamento, paginazione, selezione multipla, pulsanti, schede su telefono |
| `table-details.md` | scheda di dettaglio | la scheda con tutti i dati di una riga (pulsante Info) |
| `table-import-export.md` | importa/esporta | import CSV ed Excel, export CSV e PDF, stampa, documenti disegnati dall'applicazione |
| `trash.md` | cestino | righe eliminate recuperabili: colonne nel database, finestra del cestino, annulla |
| `backend.md` | salvataggio dati | `Backend<T>` che non blocca l'interfaccia: memoria, JSON, SeaORM, REST; hook, cache delle query, colonne di controllo, scritture in gruppo |
| `sync.md` | sincronizzazione | database locale allineato a uno remoto: id provvisori, motore di sincronizzazione, conflitti e finestra dei conflitti |
| `permissions.md` | permessi | ruoli e privilegi (feature `permissions`): aree, tabelle che seguono i privilegi |
| `iam.md` | utenti e accessi | `egui_custom_iam`: account, password, blocco, codici di recupero, ruoli, `PermissionGrid` |
| `login.md` | pagina di accesso | `LoginPage`: utente e password, logo, account bloccato, recupero password |
| `style.md` | stile e temi | temi chiaro/scuro (`ThemeVariant`), `Palette`, pulsanti a icona, schede in basso |
| `components.md` | componenti comuni | ricerca testo, combobox con ricerca, pulsante copia, separatori, avvisi e badge, interruttore tema, righe di impostazioni, scelta file, stato vuoto, `ListRow`, riquadri di riepilogo, griglia turni |
| `dialog.md` | finestre modali | `Dialog`: l'unico guscio delle finestre modali e i suoi pezzi |
| `feedback.md` | messaggi all'utente | popup (info, successo, avviso, errore), toast, badge di allarme, scheda di benvenuto, segni di attenzione, suoni |
| `animations.md` | animazioni | tutte le animazioni in un posto e dove sono usate |
| `grid.md` | griglia | `ResponsiveGrid`: griglia a tutto schermo o fissa, intestazioni, colori, clic e doppio clic; base dei calendari |
| `widget-board.md` | cruscotto | bacheca di widget riordinabili (dashboard), lista riordinabile |
| `side-menu.md` | menu laterale | `SideMenu`: menu a sinistra personalizzabile, si chiude da solo su finestre strette |
| `charts-effects.md` | grafici ed effetti | grafico dei flussi di cassa (`cash_flow_chart`), linea di tendenza, sfumature e luci |
| `document-lines.md` | righe di documento | righe di fattura, preventivo, ordine; totali IVA; editor delle righe |
| `rich-text.md` | testo formattato | testo semplice con pochi segni (elenchi, grassetto, dimensioni, colori) e campo con barra |
| `audio-player.md` | lettore audio | barra play/pausa/stop/posizione e `AudioPlayer` (feature `audio_player`) |
| `screenshot.md` | cattura schermo | finestra per lo screenshot e registrazione video GIF |
| `test-runner.md` | Collaudo | programma desktop che compila ed esegue i test di progetti Rust, albero, risultati salvati, «Copia per Claude» |
| `known-issues.md` | problemi noti | difetti conosciuti (date nei filtri, stampa non fatta...) |

Altri `.md`: `examples\EXAMPLES.md` (come avviare gli esempi, anche nel browser con `trunk`, e il server MCP per pilotare l'app da Claude) e `examples\json_backend_table\README.md` (guida completa delle traduzioni).

## Esempi (`examples\`, si avviano con `cargo run --bin <nome>`)
`simple_form` (form con tutti i tipi di campo), `fields_standalone`, `json_backend_table` (tabella completa + traduzioni), `sea_orm_backend_table` (tabella su SQLite), `dynamic_combo`, `tag_list`, `editable_label`, `query_cache`, `calendar`, `responsive_grid`, `side_menu`, `login`, `document_lines`, `sync_conflicts`, `manutenzione` / `manutenzione_server` / `manutenzione_common` (client e server REST).

## Componenti utili per i micro (prima scelta, provvisoria)
- **Tabelle dei micro** (TARI, IMU, bolli, spese...): `CustomTable<T>` + `Form<T>` + `#[backend_sea_orm]` o `#[backend_json]`: sostituiscono tabelle e maschere di Access.
- **Menu dell'applicazione**: `SideMenu`; **cruscotto**: `widget-board`; **scadenze**: calendari su `ResponsiveGrid`.
- **Import/export**: CSV, Excel, PDF già pronti (`table-import-export.md`).
- **Collaudo**: `egui_custom_test_runner` può eseguire i test di `RUST_PROJECT`.
