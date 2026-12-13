# 96_LIB - Librerie di servizio

Regole generali: vedi la radice (`CLAUDE.md` e `97_REGOLE\`). Qui solo le differenze.
Stato: **spiegazione provvisoria** (2026-12-12), da confermare.

## A cosa serve
`96_LIB` contiene i **crate di libreria di servizio**: quelli che avvolgono (wrapper) una **libreria esterna o una DLL** e la rendono usabile dal resto del progetto con un'interfaccia Rust semplice, con errori `base_err` e log `base_log`. Origine: la cartella `07_DLL` e la definizione `DF14` del vecchio progetto Access (15 librerie DLL, con catalogo e help).

## Come si usa
- **Quando:** quando una libreria esterna serve a più progetti. Se serve a uno solo, il wrapper sta dentro quel progetto. `02_BASE` resta per il **nostro** codice comune; `96_LIB` per il codice che **parla con librerie di terzi**.
- **Un crate per libreria:** micro `96_XXXX` (3 o 4 caratteri, nel catalogo), crate `lib_xxxx`, per esempio `96_LIB\96_SQLI` -> `lib_sqli`. Si crea con `BAT\NUOVO_MICRO.ps1 -Codice SQLI -Livello 96 -Padre LIB -Nome "..."`.
- **Dipendenze:** un crate `lib_*` dipende solo dalla libreria esterna e da `02_BASE` (`base_err`, `base_log`). **Non dipende mai da un progetto** (04-09). I progetti e `02_BASE` lo usano come dipendenza del workspace; si aggiunge al master (`99_MASTER`) solo se il progetto scelto dal cliente lo richiede.
- **Cosa contiene un crate:** il wrapper, i test che lo provano, e nel `CLAUDE.md` del micro: nome e versione della libreria esterna, dove si trova la DLL, licenza.
- **Niente copie di codice di terzi:** si usa la dipendenza (Cargo) o si indica dove sta la DLL; non si incolla il codice altrui.

## Perché 96
I livelli **96-99 sono crate di servizio**, con una loro logica, e stanno in fondo: `96_LIB` librerie, `97_REGOLE` regole, `98_TARGET` build, `99_MASTER` consegna. I livelli 10-95 restano liberi per altri progetti.

## Librerie esterne in sola lettura: `egui_custom` (regola dell'utente, 2026-12-13)
- `C:\CASA\RUST_GIACOMO\egui_custom` **non va MAI pushata** da questo progetto: niente `git push`, niente commit, niente branch, issue o modifiche ai suoi file. Si legge soltanto. Le regole del suo `CLAUDE.md` (issue, branch, `close-branch.sh`) valgono per chi la sviluppa, **non** per il lavoro in `RUST_PROJECT`.
- Non entra in nessuna repository `RUST_...`: non si copia dentro l'albero; i crate la usano solo come dipendenza Cargo (`path` o git).
- **Aggiornamenti:** quando l'utente la aggiorna, si confronta l'ultimo commit letto (scritto in `EGUI_CUSTOM.md`) con quello nuovo (`git -C <cartella> log --oneline <vecchio>..HEAD` e le pagine `docs\` cambiate); si aggiornano la scheda `EGUI_CUSTOM.md` (commit letto, componenti nuovi o cambiati) e, se servono, i crate che la usano; poi si rigenera il master plan.
