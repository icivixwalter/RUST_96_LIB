//! Una tabella in un file **PDF** A4 orizzontale, per la stampa, senza librerie esterne (regola 3.8).
//!
//! | N.    | Label        | Cosa fa                                                                              |
//! |-------|--------------|--------------------------------------------------------------------------------------|
//! | 01    | TESTO        | caratteri del PDF: codifica WinAnsi e larghezza dei caratteri Courier                |
//! | 01_01 | `byte_winansi` | un carattere nella codifica dei font di base del PDF (`?` se non c'è)              |
//! | 01_02 | `spezza`     | un testo in righe lunghe quanto la colonna                                           |
//! | 02    | TABELLA      | larghezze delle colonne e pagine                                                     |
//! | 02_01 | `larghezze`  | caratteri di ogni colonna, in proporzione al contenuto                               |
//! | 02_02 | `tabella`    | il file PDF completo                                                                 |
//!
//! Il carattere è Courier (uno dei font che ogni lettore PDF ha già): larghezza fissa, quindi si sa sempre quanti
//! caratteri stanno in una colonna; i testi lunghi vanno a capo e non si perde niente.

/// Larghezza della pagina A4 orizzontale, in punti.
const PAGINA_L: usize = 842;
/// Altezza della pagina A4 orizzontale, in punti.
const PAGINA_A: usize = 595;
/// Margine della pagina, in punti.
const MARGINE: usize = 28;
/// Grandezza del carattere delle righe, in decimi di punto (7,5 punti).
const CORPO_DECIMI: usize = 75;
/// Distanza fra due righe di testo, in punti.
const INTERLINEA: usize = 9;
/// Caratteri che stanno in una riga della pagina: un carattere Courier è largo 0,6 volte il corpo.
const CARATTERI_RIGA: usize = (PAGINA_L - 2 * MARGINE) * 10_000 / (CORPO_DECIMI * 600);
/// Righe di testo in una pagina (tolte quella del titolo e quella dei nomi delle colonne).
const RIGHE_PAGINA: usize = (PAGINA_A - 2 * MARGINE) / INTERLINEA - 4;

/// 01_01 un carattere nella codifica WinAnsi; quelli che non ci sono diventano `?`.
fn byte_winansi(c: char) -> u8 {
    match c {
        '€' => 0x80,
        '…' => 0x85,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        ' '..='~' | '\u{a0}'..='\u{ff}' => u8::try_from(u32::from(c)).unwrap_or(b'?'),
        _ if c.is_whitespace() || c.is_control() => b' ',
        _ => b'?',
    }
}

/// 01_02 il testo in righe di `larghezza` caratteri al massimo; un testo vuoto è una riga vuota.
fn spezza(testo: &str, larghezza: usize) -> Vec<String> {
    let caratteri: Vec<char> = testo.chars().collect();
    if caratteri.is_empty() {
        return vec![String::new()];
    }
    caratteri
        .chunks(larghezza.max(1))
        .map(|p| p.iter().collect())
        .collect()
}

/// 02_01 caratteri di ogni colonna: quelli che servono se ci stanno tutte, altrimenti le colonne larghe si
/// stringono (una alla volta la più larga) finché la riga sta nella pagina.
fn larghezze(righe: &[Vec<String>]) -> Vec<usize> {
    let colonne = righe.iter().map(Vec::len).max().unwrap_or(0);
    let mut l: Vec<usize> = (0..colonne)
        .map(|c| {
            righe
                .iter()
                .filter_map(|r| r.get(c))
                .map(|t| t.chars().count())
                .max()
                .unwrap_or(0)
                .clamp(1, CARATTERI_RIGA)
        })
        .collect();
    // uno spazio fra una colonna e l'altra
    while l.iter().sum::<usize>() + colonne > CARATTERI_RIGA {
        match l.iter_mut().max() {
            Some(massima) if *massima > 1 => *massima -= 1,
            _ => break,
        }
    }
    l
}

/// Aggiunge al contenuto della pagina una riga di testo in posizione (`x`, `y`), con il font `F1` o `F2` (grassetto).
fn scrivi(pagina: &mut Vec<u8>, font: &str, x: usize, y: usize, testo: &str) {
    let corpo = format!("{}.{}", CORPO_DECIMI / 10, CORPO_DECIMI % 10);
    pagina.extend(format!("BT /{font} {corpo} Tf {x} {y} Td (").bytes());
    for b in testo.chars().map(byte_winansi) {
        if matches!(b, b'(' | b')' | b'\\') {
            pagina.push(b'\\');
        }
        pagina.push(b);
    }
    pagina.extend(b") Tj ET\n");
}

/// 02_02 il file PDF: `titolo` e numero di pagina in alto, nomi delle colonne (la prima di `righe`) ripetuti su ogni
/// pagina, una linea sotto ogni record. Una riga più alta di una pagina continua nella successiva.
#[must_use]
pub fn tabella(titolo: &str, righe: &[Vec<String>]) -> Vec<u8> {
    let l = larghezze(righe);
    // ogni riga della tabella diventa una o più righe di testo; il segno dice dove finisce un record
    let composta = |riga: &Vec<String>| -> Vec<String> {
        let celle: Vec<Vec<String>> = l
            .iter()
            .enumerate()
            .map(|(c, larga)| spezza(riga.get(c).map_or("", String::as_str), *larga))
            .collect();
        (0..celle.iter().map(Vec::len).max().unwrap_or(0))
            .map(|n| {
                celle
                    .iter()
                    .zip(&l)
                    .map(|(cella, larga)| {
                        format!("{:<larga$} ", cella.get(n).map_or("", String::as_str))
                    })
                    .collect()
            })
            .collect()
    };
    let nomi: Vec<String> = righe.first().map(composta).unwrap_or_default();
    // pagine: elenco di (testo, fine del record)
    let mut pagine: Vec<Vec<(String, bool)>> = vec![Vec::new()];
    let massimo = RIGHE_PAGINA.saturating_sub(nomi.len()).max(1);
    for riga in righe.iter().skip(1) {
        let testo = composta(riga);
        let piena = pagine
            .last()
            .is_some_and(|p| !p.is_empty() && p.len() + testo.len() > massimo);
        if piena {
            pagine.push(Vec::new());
        }
        let ultima = testo.len().saturating_sub(1);
        for (n, t) in testo.into_iter().enumerate() {
            if pagine.last().is_some_and(|p| p.len() >= massimo) {
                pagine.push(Vec::new());
            }
            if let Some(p) = pagine.last_mut() {
                p.push((t, n == ultima));
            }
        }
    }
    let quante = pagine.len();
    let mut oggetti: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!(
            "<< /Type /Pages /Count {quante} /Kids [{}] >>",
            (0..quante)
                .map(|n| format!("{} 0 R ", 5 + n * 2))
                .collect::<String>()
        )
        .into_bytes(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>".to_vec(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier-Bold /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    ];
    for (n, pagina) in pagine.iter().enumerate() {
        let mut c: Vec<u8> = Vec::new();
        let mut y = PAGINA_A - MARGINE;
        let testata = format!("{titolo} - pagina {} di {quante}", n + 1);
        scrivi(&mut c, "F2", MARGINE, y, &testata);
        y -= INTERLINEA * 2;
        let linea = |c: &mut Vec<u8>, y: usize| {
            let y = y - 2;
            c.extend(format!("0.3 w {MARGINE} {y} m {} {y} l S\n", PAGINA_L - MARGINE).bytes());
        };
        for t in &nomi {
            scrivi(&mut c, "F2", MARGINE, y, t);
            y -= INTERLINEA;
        }
        linea(&mut c, y + INTERLINEA);
        for (t, fine) in pagina {
            scrivi(&mut c, "F1", MARGINE, y, t);
            if *fine {
                linea(&mut c, y);
            }
            y -= INTERLINEA;
        }
        oggetti.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGINA_L} {PAGINA_A}] /Contents {} 0 R \
                 /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> >>",
                6 + n * 2
            )
            .into_bytes(),
        );
        let mut flusso = format!("<< /Length {} >>\nstream\n", c.len()).into_bytes();
        flusso.extend(c);
        flusso.extend(b"endstream");
        oggetti.push(flusso);
    }
    // file: oggetti numerati, poi la tabella con la posizione di ognuno
    let mut file: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut posizioni = Vec::new();
    for (n, o) in oggetti.iter().enumerate() {
        posizioni.push(file.len());
        file.extend(format!("{} 0 obj\n", n + 1).bytes());
        file.extend(o);
        file.extend(b"\nendobj\n");
    }
    let xref = file.len();
    file.extend(format!("xref\n0 {}\n0000000000 65535 f \n", oggetti.len() + 1).bytes());
    for p in posizioni {
        file.extend(format!("{p:010} 00000 n \n").bytes());
    }
    file.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            oggetti.len() + 1
        )
        .bytes(),
    );
    file
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn testi_lunghi_a_capo_e_colonne_nella_pagina() {
        assert_eq!(spezza("abcde", 2), ["ab", "cd", "e"]);
        let righe = vec![
            vec!["A".to_owned(), "B".to_owned()],
            vec!["x".repeat(500), "corto".to_owned()],
        ];
        let l = larghezze(&righe);
        assert!(l.iter().sum::<usize>() + 2 <= CARATTERI_RIGA);
        assert_eq!(l[1], 5, "la colonna corta non si stringe");
    }

    #[test]
    fn pagine_e_caratteri() {
        let mut righe = vec![vec!["NRO".to_owned(), "NOTA".to_owned()]];
        righe.extend((1..=200).map(|n| vec![n.to_string(), "città (a\\b) €".to_owned()]));
        let file = tabella("PROVA", &righe);
        let testo: String = file.iter().map(|b| char::from(*b)).collect();
        assert!(testo.starts_with("%PDF-1.4") && testo.ends_with("%%EOF\n"));
        assert!(testo.contains("PROVA - pagina 4 di 4"));
        assert!(testo.contains("citt\u{e0} \\(a\\\\b\\) \u{80}"));
    }
}
