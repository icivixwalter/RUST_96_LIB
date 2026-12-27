# DONE - 96_EGUI (lib_egui)

- 2026-12-22 - griglia: nelle colonne Sì/No la casella "tutte" al posto del filtro (`DatiGriglia::colonna_spunta`, `spunta_tutte`); regola 3.8.18.
- 2026-12-22 - griglia: casella di spunta per i campi Sì/No (`DatiGriglia::casella`), clic o Spazio; regola 3.8.18.
- 2026-12-20 - griglia: la barra orizzontale segue il campo attivo con frecce, Fine e Home (`scorrimento_per_cella`); regola 3.8.10.
- 2026-12-20 - griglia: Fine e Home (ultimo e primo campo del record), Ctrl+Fine e Ctrl+Home (della tabella), `StatoGriglia::campo_estremo`; regola 3.8.10.
- 2026-12-20 - linguette leggibili: carattere dei dati, grassetto, bordo; la scelta con lo sfondo del menu e il bordo rosso; regola 3.8.8.
- 2026-12-20 - griglia: frecce ⇨ ⇦ nei campi del record (`StatoGriglia::campo`), il campo raggiunto resta pronto per la modifica; regola 3.8.10.
- 2026-12-20 - form: `indice` (pagine e sotto-pagine con il gruppo) e `StatoForm::vai`; la form disegna solo le griglie, le pagine si scelgono nel menu di chi chiama; tolti `StatoForm::gruppo` e `Titolo::sezione`; regola 3.8.13.
- 2026-12-20 - form senza bande né caselle GESTIONI/ATTIVITA/FUNZIONI/STAMPE (doppioni della barra in alto): il gruppo va nella casella della ricerca (`StatoForm::gruppo`, `Titolo::sezione`); regola 3.8.13.
- 2026-12-20 - la casella della ricerca generale fa da titolo (programma, profilo, posizione) quando è vuota: niente più label separata, intestazione in 3 righe; regola 3.8.8.
- 2026-12-20 - `schede::linguetta` e `fila` (linguette come il tab control di Access, numerate, testo piccolo), `intestazione::ricerca_generale_con` e `pulsanti_azioni` (pulsanti sulla riga della ricerca), label della posizione più bassa; regola 3.8.8, dettaglio in `DONE.md` (INTERFACCIA).
- 2026-12-18 - modulo `sqlite` (feature `sea_orm`): `EsploraSqlite`, qualunque database SQLite nella griglia, in sola lettura (`mode=ro`, `+`/`-` con avviso), tabelle e colonne lette dal database, valori in testo, al massimo 100000 righe; `elenca_database`; `esegui` comune per SeaORM (prima era solo in `04_TARI`, che ora la usa da qui); 2 test nuovi (9 in tutto)
- 2026-12-18 - costruito il crate: `griglia` (trait `DatiGriglia`, `GrigliaInMemoria`, navigatore `<< < [n] di N > >> + -`, righe visibili con `show_rows`), `schede` (12 schede, prima visibile), `barra` (alto, basso, libera; maniglia `⠿` per sganciare, aggancio ai bordi; dimensione 70-200%; pulsante a icona); riesporta `egui_custom` ed `eframe`; 7 test; usato dal master (`99_MASTER\master`)
- 2026-12-18 - creato dal modello `02_BASE\TEMPLATE_MICRO` (`BAT\NUOVO_MICRO.ps1`) - crate `lib_egui`
