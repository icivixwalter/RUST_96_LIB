# TODO - 96_EGUI (lib_egui)

Aggiornato: 2026-12-18 — crate costruito (griglia, schede, barra), usato dal programma generale; **da provare a video** alle 21:00.

## ATTIVE
- **Prova a video nel programma generale** (navigatore `R` 1): barra trascinata dalla maniglia `⠿` (si sgancia, si sposta, si riaggancia in alto e in basso), dimensione 70-200% (clic destro sulla maniglia o Visualizza > Posizione e dimensione della barra); scheda "Griglia (prova)" con 8000 record: `<< < > >>`, numero scritto nel contatore, clic su una riga, `+` e `-`; Visualizza > Mostra tutte le 12 schede.

## TODO (in ordine)
1. **`04_TARI` su `lib_egui`:** togliere la dipendenza diretta da `egui_custom` provando `#[crate_alias("lib_egui::egui_custom")]` sulle macro (`FieldValues`, `backend_sea_orm`); serve la feature `sea_orm` di `lib_egui` (c'è già).
2. **Griglia:** colonne ridimensionabili a mano, modifica di una cella, tastiera (frecce, Pag su e giù), ordinamento; implementazione di `DatiGriglia` su SQLite per i micro.
3. **Barra:** posizione anche a sinistra e a destra (barra verticale), se serve.
