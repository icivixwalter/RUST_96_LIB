# README_ODBC - Database Access da Rust (micro 96_ODBC, crate `lib_odbc`)

Wrapper del crate esterno `odbc-api` (versione 30, licenza MIT) sul driver di Windows "Microsoft Access Driver (*.mdb, *.accdb)" a 64 bit, installato con Office: nessuna DLL nel progetto. Lo usano `10_PASS` e `10_PULI`.

Offre `FileAccess` (`trova`, `collega`, `righe`), `parametro` (testi lunghi oltre 255 caratteri), `testo`, `vero` (Sì/No) ed `errore` (con il punto di chiamata). Il collegamento si apre e si chiude a ogni operazione, così Access può restare aperto. Le tabelle e le regole dei dati stanno nel micro che le possiede, non qui.
