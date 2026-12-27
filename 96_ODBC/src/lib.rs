//! Database Access (`.mdb`) da Rust, con il driver ODBC di Microsoft Access a 64 bit: il wrapper comune dei micro
//! (`10_PASS`, `10_PULI`) sul crate esterno `odbc-api`.
//!
//! | N. | Label | Cosa fa |
//! |---|---|---|
//! | 01 | FILE | [`FileAccess`]: il file `.mdb` e il suo collegamento, aperto solo per il tempo di un'operazione |
//! | 02 | LETTURA | [`FileAccess::righe`]: una `SELECT` con ogni campo come testo |
//! | 03 | TESTI | [`parametro`] per scrivere i testi lunghi, [`testo`] per leggerli |
//! | 04 | ERRORI | [`errore`]: l'errore ODBC con il punto di chiamata |
//!
//! Il collegamento si apre e si chiude a ogni operazione: così Access può restare aperto insieme al programma.

use base_err::{Errore, Risultato};
use odbc_api::parameter::{VarWCharBox, WithDataType};
use odbc_api::{
    Connection, ConnectionOptions, Cursor, CursorRow, DataType, IntoParameter, environment,
};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

pub use odbc_api;

/// 01 Un file `.mdb`.
#[derive(Debug, Clone)]
pub struct FileAccess {
    /// Percorso del file.
    file: PathBuf,
}

/// 04 L'errore ODBC con il punto di chiamata.
pub fn errore(qui: &'static str, e: &odbc_api::Error) -> Errore {
    Errore::nuovo(qui, format!("database Access: {e}"))
}

/// 03 Un testo come parametro ODBC di tipo testo lungo (`Memo`): con il tipo normale Access rifiuta i testi oltre 255
/// caratteri ("valore di precisione non valido"), per esempio gli indirizzi lunghi e le password cifrate.
pub fn parametro(testo: &str) -> WithDataType<VarWCharBox> {
    WithDataType {
        value: testo.into_parameter(),
        data_type: DataType::WLongVarchar {
            length: NonZeroUsize::new(testo.encode_utf16().count().max(1)),
        },
    }
}

/// 03 Il testo della colonna `n` (da 1); vuoto se è `Null`. Numeri e Sì/No arrivano come testo.
pub fn testo(riga: &mut CursorRow<'_>, n: u16) -> Result<String, odbc_api::Error> {
    let mut buffer: Vec<u16> = Vec::new();
    Ok(if riga.get_wide_text(n, &mut buffer)? {
        String::from_utf16_lossy(&buffer)
    } else {
        String::new()
    })
}

/// 03 Un campo Sì/No letto come testo.
pub fn vero(testo: &str) -> bool {
    !matches!(testo.trim(), "0" | "")
}

impl FileAccess {
    /// Il database in `file`, se il file c'è (R5: si controlla prima di usarlo).
    pub fn trova(file: &Path) -> Option<Self> {
        file.is_file().then(|| Self {
            file: file.to_path_buf(),
        })
    }

    /// Apre il collegamento con il driver ODBC di Access.
    pub fn collega(&self) -> Risultato<Connection<'static>> {
        const QUI: &str = "lib_odbc::collega #01#";
        let stringa = format!(
            "Driver={{Microsoft Access Driver (*.mdb, *.accdb)}};Dbq={};",
            odbc_api::escape_attribute_value(&self.file.display().to_string())
        );
        environment()
            .and_then(|a| a.connect_with_connection_string(&stringa, ConnectionOptions::default()))
            .map_err(|e| errore(QUI, &e))
    }

    /// 02 Le righe di una `SELECT` di `colonne` campi, tutti come testo.
    pub fn righe(&self, sql: &str, colonne: u16) -> Risultato<Vec<Vec<String>>> {
        const QUI: &str = "lib_odbc::righe #01#";
        let conn = self.collega()?;
        let mut righe = Vec::new();
        (|| -> Result<(), odbc_api::Error> {
            if let Some(mut cursore) = conn.execute(sql, (), None)? {
                while let Some(mut r) = cursore.next_row()? {
                    righe.push(
                        (1..=colonne)
                            .map(|n| testo(&mut r, n))
                            .collect::<Result<_, _>>()?,
                    );
                }
            }
            Ok(())
        })()
        .map_err(|e| errore(QUI, &e))?;
        Ok(righe)
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn file_mancante_e_si_no() {
        assert!(FileAccess::trova(Path::new("Z:/mai_esistito.mdb")).is_none());
        assert!(vero("1") && vero("-1") && !vero("0") && !vero(""));
    }
}
