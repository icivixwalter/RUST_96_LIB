//! **Esplora SQLite**: qualunque database SQLite dei micro nella **griglia comune**, in sola lettura.
//!
//! Serve a navigare i database del livello 50 (`50_SQLI\DATI\<NN>_<MACRO>.sqlite`, uno per macro, `97_REGOLE\REGOLE.md`,
//! regola 6.3): si sceglie il file, poi la tabella, e le righe si scorrono con il navigatore dei record
//! (`<< < n > >>`). Il programma generale la mostra nella scheda "Esplora SQLite".
//!
//! - **Sola lettura:** il file si apre con `mode=ro`; `+` e `-` rispondono con un avviso. Finché Access è il
//!   proprietario dei dati Rust legge soltanto (regola 6.2); le modifiche si fanno nella finestra del micro.
//! - **Qualunque tabella:** colonne lette con `PRAGMA table_info`, valori convertiti in testo da SQLite
//!   (`CAST(.. AS TEXT)`), così non serve conoscere i tipi.
//! - Al massimo [`MAX_RIGHE`] righe per tabella, per non riempire la memoria (l'ufficio ha 4 GB, R7).
//!
//! SeaORM è asincrono e la griglia no: ogni lavoro sul database gira su un filo a parte con un suo motore
//! `tokio` ([`esegui`]), che i micro possono usare per le loro griglie.

use crate::griglia::{Colonna, DatiGriglia};
use base_err::{Errore, Risultato};
use sea_orm::{
    ConnectOptions, ConnectionTrait, Database, DatabaseConnection, DbBackend, Statement,
};
use std::path::{Path, PathBuf};
use tokio::runtime::Runtime;

/// Righe massime lette da una tabella.
pub const MAX_RIGHE: usize = 100_000;

/// I database SQLite di una cartella (per esempio `50_SQLI\DATI`), in ordine di nome; vuoto se la cartella
/// manca.
#[must_use]
pub fn elenca_database(cartella: &Path) -> Vec<PathBuf> {
    let mut file: Vec<PathBuf> = std::fs::read_dir(cartella)
        .map(|voci| {
            voci.filter_map(Result::ok)
                .map(|v| v.path())
                .filter(|p| {
                    p.extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("sqlite"))
                })
                .collect()
        })
        .unwrap_or_default();
    file.sort();
    file
}

/// Esegue un lavoro asincrono sul database e ne aspetta la fine, su un filo a parte con il motore `motore`
/// (così non importa se chi chiama è già dentro un motore `tokio`). Errore se il filo si interrompe.
pub fn esegui<T: Send>(motore: &Runtime, lavoro: impl Future<Output = T> + Send) -> Risultato<T> {
    std::thread::scope(|s| s.spawn(|| motore.block_on(lavoro)).join()).map_err(|_| {
        Errore::nuovo(
            "lib_egui::sqlite::esegui #01#",
            "lavoro sul database interrotto",
        )
    })
}

/// Un nome SQL tra virgolette (i nomi delle tabelle dei micro cominciano con una cifra).
fn tra_virgolette(nome: &str) -> String {
    format!("\"{}\"", nome.replace('"', "\"\""))
}

/// Un database aperto in sola lettura: le sue tabelle e le righe della tabella scelta.
pub struct EsploraSqlite {
    /// Motore `tokio` dei lavori sul database.
    motore: Runtime,
    /// Connessione SeaORM in sola lettura.
    db: DatabaseConnection,
    /// Il file aperto.
    file: PathBuf,
    /// Tabelle del database, in ordine di nome (senza quelle interne `sqlite_*`).
    tabelle: Vec<String>,
    /// Indice in `tabelle` della tabella mostrata.
    scelta: Option<usize>,
    /// Colonne della tabella mostrata.
    colonne: Vec<String>,
    /// Righe della tabella mostrata, già in testo (`None` = valore NULL).
    righe: Vec<Vec<Option<String>>>,
    /// Vero se la tabella ha più di [`MAX_RIGHE`] righe e ne sono state lette solo le prime.
    tagliata: bool,
    /// Cresce a ogni tabella letta: la griglia ricalcola filtri e ordine.
    versione: u64,
}

impl EsploraSqlite {
    /// Apre `file` in sola lettura e ne legge l'elenco delle tabelle; se ce n'è almeno una, mostra la prima.
    ///
    /// Errore se il file manca o non è un database SQLite.
    pub fn apri(file: &Path) -> Risultato<Self> {
        const QUI: &str = "lib_egui::sqlite::apri #01#";
        if !file.is_file() {
            return Err(Errore::nuovo(
                QUI,
                format!("database {} non trovato", file.display()),
            ));
        }
        let motore = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| Errore::nuovo(QUI, format!("motore tokio non avviato: {e}")))?;
        let mut opzioni = ConnectOptions::new(format!(
            "sqlite://{}?mode=ro",
            file.to_string_lossy().replace('\\', "/")
        ));
        // le letture non vanno nel log: sarebbe una riga per ogni tabella aperta
        opzioni.sqlx_logging(false);
        let db = esegui(&motore, Database::connect(opzioni))?.map_err(|e| {
            Errore::nuovo(
                "lib_egui::sqlite::apri #02#",
                format!("database {} non aperto: {e}", file.display()),
            )
        })?;
        let mut esplora = Self {
            motore,
            db,
            file: file.to_path_buf(),
            tabelle: Vec::new(),
            scelta: None,
            colonne: Vec::new(),
            righe: Vec::new(),
            tagliata: false,
            versione: 0,
        };
        esplora.tabelle = esplora
            .testi(
                "lib_egui::sqlite::apri #03#",
                "SELECT name AS testo FROM sqlite_master WHERE type = 'table' \
                 AND name NOT LIKE 'sqlite_%' ORDER BY name",
            )?
            .into_iter()
            .flatten()
            .collect();
        if !esplora.tabelle.is_empty() {
            esplora.scegli(0)?;
        }
        Ok(esplora)
    }

    /// Il file aperto.
    #[must_use]
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Le tabelle del database, in ordine di nome.
    #[must_use]
    pub fn tabelle(&self) -> &[String] {
        &self.tabelle
    }

    /// Indice della tabella mostrata.
    #[must_use]
    pub fn scelta(&self) -> Option<usize> {
        self.scelta
    }

    /// Vero se della tabella mostrata sono state lette solo le prime [`MAX_RIGHE`] righe.
    #[must_use]
    pub fn tagliata(&self) -> bool {
        self.tagliata
    }

    /// Mostra la tabella numero `indice`: ne legge colonne e righe (al massimo [`MAX_RIGHE`]).
    ///
    /// Errore se l'indice non esiste o la lettura fallisce; la tabella mostrata prima resta.
    pub fn scegli(&mut self, indice: usize) -> Risultato<()> {
        const QUI: &str = "lib_egui::sqlite::scegli #01#";
        let tabella = self
            .tabelle
            .get(indice)
            .cloned()
            .ok_or_else(|| Errore::nuovo(QUI, format!("tabella {} non esiste", indice + 1)))?;
        let colonne: Vec<String> = self
            .testi(
                "lib_egui::sqlite::scegli #02#",
                &format!(
                    "SELECT name AS testo FROM pragma_table_info('{}') ORDER BY cid",
                    tabella.replace('\'', "''")
                ),
            )?
            .into_iter()
            .flatten()
            .collect();
        let elenco = colonne
            .iter()
            .enumerate()
            .map(|(n, c)| format!("CAST({} AS TEXT) AS c{n}", tra_virgolette(c)))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT {} FROM {} LIMIT {}",
            if elenco.is_empty() {
                "NULL AS c0"
            } else {
                &elenco
            },
            tra_virgolette(&tabella),
            MAX_RIGHE + 1
        );
        let risultati = esegui(
            &self.motore,
            self.db
                .query_all_raw(Statement::from_string(DbBackend::Sqlite, sql)),
        )?
        .map_err(|e| Errore::nuovo("lib_egui::sqlite::scegli #03#", e.to_string()))?;
        let mut righe = Vec::with_capacity(risultati.len().min(MAX_RIGHE));
        for r in risultati.iter().take(MAX_RIGHE) {
            let mut riga = Vec::with_capacity(colonne.len());
            for n in 0..colonne.len() {
                riga.push(
                    r.try_get::<Option<String>>("", &format!("c{n}"))
                        .map_err(|e| {
                            Errore::nuovo("lib_egui::sqlite::scegli #04#", e.to_string())
                        })?,
                );
            }
            righe.push(riga);
        }
        self.tagliata = risultati.len() > MAX_RIGHE;
        self.colonne = colonne;
        self.righe = righe;
        self.scelta = Some(indice);
        self.versione += 1;
        Ok(())
    }

    /// Apre `file` sulla sola tabella `nome` (per le griglie di una form). Errore se il file o la tabella mancano.
    pub fn apri_tabella(file: &Path, nome: &str) -> Risultato<Self> {
        let mut esplora = Self::apri(file)?;
        esplora.tabelle.retain(|t| t == nome);
        esplora.scelta = None;
        esplora.colonne.clear();
        esplora.righe.clear();
        if esplora.tabelle.is_empty() {
            return Err(Errore::nuovo(
                "lib_egui::sqlite::apri_tabella #01#",
                format!(
                    "tabella {nome} non trovata in {}: si copia con SERVIZI > AGGIORNA SQLITE",
                    file.display()
                ),
            ));
        }
        esplora.scegli(0)?;
        Ok(esplora)
    }

    /// Apre `file` come [`Self::apri`], ma tiene solo le tabelle che cominciano con `prefisso` (per esempio
    /// `05_ANAG_`: le tabelle di un micro nel database del suo macro, regola 6.4).
    ///
    /// Errore se il file manca o non è un database SQLite.
    pub fn apri_con_prefisso(file: &Path, prefisso: &str) -> Risultato<Self> {
        let mut esplora = Self::apri(file)?;
        esplora.tabelle.retain(|t| t.starts_with(prefisso));
        esplora.scelta = None;
        esplora.colonne.clear();
        esplora.righe.clear();
        if !esplora.tabelle.is_empty() {
            esplora.scegli(0)?;
        }
        Ok(esplora)
    }

    /// Esegue una query che restituisce una colonna `testo` e ne raccoglie i valori.
    fn testi(&self, qui: &str, sql: &str) -> Risultato<Vec<Option<String>>> {
        let risultati = esegui(
            &self.motore,
            self.db
                .query_all_raw(Statement::from_string(DbBackend::Sqlite, sql.to_owned())),
        )?
        .map_err(|e| Errore::nuovo(qui, e.to_string()))?;
        risultati
            .iter()
            .map(|r| r.try_get::<Option<String>>("", "testo"))
            .collect::<Result<_, _>>()
            .map_err(|e| Errore::nuovo(qui, e.to_string()))
    }
}

impl DatiGriglia for EsploraSqlite {
    fn colonne(&self) -> Vec<Colonna> {
        self.colonne
            .iter()
            .map(|c| Colonna::nuova(c, 140.0))
            .collect()
    }

    fn righe(&self) -> usize {
        self.righe.len()
    }

    fn cella(&self, riga: usize, colonna: usize) -> String {
        // NULL si mostra vuoto, come in Access
        self.righe
            .get(riga)
            .and_then(|r| r.get(colonna))
            .cloned()
            .flatten()
            .unwrap_or_default()
    }

    fn aggiungi(&mut self) -> Risultato<usize> {
        Err(Errore::nuovo(
            "lib_egui::sqlite::aggiungi #01#",
            "Esplora SQLite è in sola lettura: i record si aggiungono nella finestra del micro",
        ))
    }

    fn elimina(&mut self, _riga: usize) -> Risultato<()> {
        Err(Errore::nuovo(
            "lib_egui::sqlite::elimina #01#",
            "Esplora SQLite è in sola lettura: i record si eliminano nella finestra del micro",
        ))
    }

    fn nome(&self) -> String {
        self.scelta
            .and_then(|i| self.tabelle.get(i))
            .cloned()
            .unwrap_or_default()
    }

    fn sola_lettura(&self) -> Option<String> {
        Some(
            "Access è il proprietario dei dati; SQLite è una copia per le prove, si aggiorna con \
             SERVIZI > AGGIORNA SQLITE (regola 6.2.1)"
                .to_owned(),
        )
    }

    fn versione(&self) -> u64 {
        self.versione
    }
}

#[cfg(test)]
mod test {
    use super::*;

    /// Crea un database di prova con una tabella dal nome che comincia con una cifra e un valore NULL.
    fn database_di_prova(nome: &str) -> PathBuf {
        let cartella = std::env::temp_dir().join(format!("lib_egui_sqlite_{nome}"));
        let _ = std::fs::remove_dir_all(&cartella);
        std::fs::create_dir_all(&cartella).unwrap();
        let file = cartella.join("99_PROV.sqlite");
        let motore = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let url = format!(
            "sqlite://{}?mode=rwc",
            file.to_string_lossy().replace('\\', "/")
        );
        let db = esegui(&motore, Database::connect(url)).unwrap().unwrap();
        for sql in [
            "CREATE TABLE \"99_PROV_TB01_COSE\" (id INTEGER PRIMARY KEY, nome TEXT, prezzo REAL)",
            "INSERT INTO \"99_PROV_TB01_COSE\" (nome, prezzo) VALUES ('mela', 1.5), (NULL, 2)",
            "CREATE TABLE \"99_PROV_TB02_VUOTA\" (x INTEGER)",
        ] {
            esegui(
                &motore,
                db.execute_raw(Statement::from_string(DbBackend::Sqlite, sql.to_owned())),
            )
            .unwrap()
            .unwrap();
        }
        drop(db);
        file
    }

    #[test]
    fn mostra_tabelle_colonne_e_celle() {
        let file = database_di_prova("celle");
        let mut e = EsploraSqlite::apri(&file).unwrap();
        assert_eq!(e.tabelle(), ["99_PROV_TB01_COSE", "99_PROV_TB02_VUOTA"]);
        assert_eq!(e.scelta(), Some(0));
        let titoli: Vec<String> = e.colonne().into_iter().map(|c| c.titolo).collect();
        assert_eq!(titoli, ["id", "nome", "prezzo"]);
        assert_eq!(e.righe(), 2);
        assert_eq!(e.cella(0, 1), "mela");
        assert_eq!(e.cella(1, 1), "", "NULL si vede vuoto");
        assert_eq!(e.cella(0, 2), "1.5");
        e.scegli(1).unwrap();
        assert_eq!(e.righe(), 0);
        assert!(e.scegli(5).is_err());
        assert_eq!(
            e.scelta(),
            Some(1),
            "dopo un errore resta la tabella di prima"
        );
    }

    #[test]
    fn sola_lettura_e_file_mancante() {
        let file = database_di_prova("sola_lettura");
        let mut e = EsploraSqlite::apri(&file).unwrap();
        assert!(e.aggiungi().is_err());
        assert!(e.elimina(0).is_err());
        assert_eq!(e.righe(), 2, "niente è cambiato");
        assert!(EsploraSqlite::apri(&file.with_file_name("manca.sqlite")).is_err());
        assert_eq!(elenca_database(file.parent().unwrap()), [file.clone()]);
    }

    #[test]
    fn solo_le_tabelle_del_micro() {
        let file = database_di_prova("prefisso");
        let e = EsploraSqlite::apri_con_prefisso(&file, "99_PROV_TB02").unwrap();
        assert_eq!(e.tabelle(), ["99_PROV_TB02_VUOTA"]);
        assert_eq!(
            e.nome(),
            "99_PROV_TB02_VUOTA",
            "il nome della tabella tiene le sue viste"
        );
        assert!(
            e.sola_lettura().is_some(),
            "Access è il proprietario: sola lettura"
        );
        let vuoto = EsploraSqlite::apri_con_prefisso(&file, "05_ANAG_").unwrap();
        assert!(vuoto.tabelle().is_empty(), "un micro senza tabelle copiate");
    }
}
