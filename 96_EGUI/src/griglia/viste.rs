//! Viste delle colonne salvate (per esempio `VISUALIZZA_3_CAMPI`) e finestra delle colonne.
//!
//! - Ogni tabella (nome dei dati, [`super::DatiGriglia::nome`]) ha le sue viste; la vista di base è
//!   [`VISTA_TUTTO`]: tutte le colonne, che si possono comunque nascondere e spostare.
//! - Si salvano nel file scelto con [`imposta_file_viste`] (di solito `Config\VISTE_GRIGLIA.txt` accanto
//!   all'eseguibile), una riga per vista: `tabella;vista;colonna:visibile:larghezza;...` nell'ordine delle colonne.
//!   Le colonne si salvano per **nome**, così una vista resta valida anche se la tabella cambia ordine.
//!   Una riga `tabella;@SCELTA;nome` ricorda l'ultima vista scelta.
//! - Finestra delle colonne: per ogni colonna i 3 trattini per trascinarla, il numero d'ordine (1, 2, 3... si
//!   cambia per spostarla), la spunta vero/falso e la larghezza; in alto la casella combinata delle viste.

use super::stato::{LARGHEZZA_MINIMA, StatoGriglia, VISTA_TUTTO, Vista};
use egui_custom::egui::{self, RichText, Ui};
use std::path::PathBuf;
use std::sync::Mutex;

/// File delle viste; `None` = le viste durano finché il programma è aperto.
static FILE_VISTE: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Nome riservato della riga che ricorda l'ultima vista scelta di una tabella.
const SCELTA: &str = "@SCELTA";

/// Sceglie il file dove si salvano le viste delle colonne di tutte le griglie.
pub fn imposta_file_viste(file: impl Into<PathBuf>) {
    if let Ok(mut f) = FILE_VISTE.lock() {
        *f = Some(file.into());
    }
}

/// Righe del file delle viste (vuoto se il file non c'è o non è scelto).
fn righe_file() -> Vec<String> {
    let file = FILE_VISTE.lock().ok().and_then(|f| f.clone());
    file.and_then(|f| std::fs::read_to_string(f).ok())
        .map(|t| t.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Riscrive nel file le righe della `tabella` (le altre tabelle restano come sono).
fn scrivi_tabella(tabella: &str, nuove: &[String]) -> Result<(), String> {
    let Some(file) = FILE_VISTE.lock().ok().and_then(|f| f.clone()) else {
        return Ok(());
    };
    let prefisso = format!("{tabella};");
    let mut righe: Vec<String> = righe_file()
        .into_iter()
        .filter(|r| !r.starts_with(&prefisso))
        .collect();
    righe.extend_from_slice(nuove);
    if let Some(cartella) = file.parent() {
        std::fs::create_dir_all(cartella).map_err(|e| e.to_string())?;
    }
    std::fs::write(&file, righe.join("\n") + "\n").map_err(|e| e.to_string())
}

/// Una vista come riga del file.
fn in_riga(tabella: &str, vista: &Vista, titoli: &[String]) -> String {
    let colonne: Vec<String> = vista
        .ordine
        .iter()
        .map(|c| {
            format!(
                "{}:{}:{:.0}",
                titoli.get(*c).map_or("", String::as_str),
                u8::from(vista.visibili.get(*c).copied().unwrap_or(true)),
                vista.larghezza(*c)
            )
        })
        .collect();
    format!("{tabella};{};{}", vista.nome, colonne.join(";"))
}

/// Legge una vista da una riga del file (senza `tabella;`): le colonne che non ci sono più si saltano, quelle
/// nuove vanno in fondo, visibili.
fn da_riga(parti: &[&str], titoli: &[String], larghezze: &[f32]) -> Option<Vista> {
    let (nome, colonne) = parti.split_first()?;
    let mut vista = Vista::tutto(larghezze.to_vec());
    vista.nome = (*nome).to_owned();
    let mut ordine = Vec::new();
    for c in colonne {
        let mut pezzi = c.rsplitn(3, ':');
        let (Some(larghezza), Some(visibile), Some(titolo)) =
            (pezzi.next(), pezzi.next(), pezzi.next())
        else {
            continue;
        };
        let Some(i) = titoli.iter().position(|t| t == titolo) else {
            continue;
        };
        if ordine.contains(&i) {
            continue;
        }
        ordine.push(i);
        if let Some(v) = vista.visibili.get_mut(i) {
            *v = visibile != "0";
        }
        if let (Some(l), Ok(x)) = (vista.larghezze.get_mut(i), larghezza.parse::<f32>()) {
            *l = x.max(LARGHEZZA_MINIMA);
        }
    }
    let mancanti: Vec<usize> = (0..titoli.len()).filter(|i| !ordine.contains(i)).collect();
    ordine.extend(mancanti);
    vista.ordine = ordine;
    Some(vista)
}

/// Le viste salvate della `tabella`, con le sue colonne (`titoli`) e larghezze di partenza.
pub fn carica(tabella: &str, titoli: &[String], larghezze: &[f32]) -> Vec<Vista> {
    let prefisso = format!("{tabella};");
    righe_file()
        .iter()
        .filter_map(|r| r.strip_prefix(&prefisso))
        .filter(|r| !r.starts_with(SCELTA))
        .filter_map(|r| da_riga(&r.split(';').collect::<Vec<_>>(), titoli, larghezze))
        .collect()
}

/// L'ultima vista scelta della `tabella`, fra quelle `viste`.
pub fn scelta(tabella: &str, viste: &[Vista]) -> Option<Vista> {
    let riga = format!("{tabella};{SCELTA};");
    let nome = righe_file()
        .iter()
        .find_map(|r| r.strip_prefix(&riga).map(str::to_owned))?;
    viste.iter().find(|v| v.nome == nome).cloned()
}

/// Salva nel file le viste della `tabella` e la vista in uso come ultima scelta.
pub fn salva(tabella: &str, stato: &StatoGriglia, titoli: &[String]) -> Result<(), String> {
    let mut righe: Vec<String> = stato
        .viste
        .iter()
        .map(|v| in_riga(tabella, v, titoli))
        .collect();
    righe.push(format!("{tabella};{SCELTA};{}", stato.vista.nome));
    scrivi_tabella(tabella, &righe)
}

/// Mette la vista in uso fra quelle salvate (sostituisce quella con lo stesso nome).
fn registra_vista(stato: &mut StatoGriglia) {
    let vista = stato.vista.clone();
    match stato.viste.iter_mut().find(|v| v.nome == vista.nome) {
        Some(v) => *v = vista,
        None => stato.viste.push(vista),
    }
}

/// Finestra delle colonne: casella combinata delle viste, salva come, elimina; per ogni colonna i 3 trattini
/// (trascina), il numero d'ordine, la spunta e la larghezza. Ogni modifica si salva subito nella vista in uso.
/// Restituisce un errore di scrittura del file, se c'è.
pub fn finestra_colonne(
    ctx: &egui::Context,
    id: &str,
    stato: &mut StatoGriglia,
    tabella: &str,
    titoli: &[String],
) -> Option<String> {
    let mut aperta = stato.finestra_colonne;
    let mut cambiata = false;
    egui::Window::new(format!("Colonne - {tabella}"))
        .id(egui::Id::unique((id, "finestra_colonne")))
        .open(&mut aperta)
        .resizable(true)
        .default_width(460.0)
        .show(ctx, |ui| {
            cambiata |= scelta_vista(ui, id, stato, titoli);
            ui.separator();
            cambiata |= elenco_colonne(ui, stato, titoli);
        });
    stato.finestra_colonne = aperta;
    if cambiata {
        registra_vista(stato);
        return salva(tabella, stato, titoli).err();
    }
    None
}

/// Casella combinata delle viste, "Salva come" con un nome nuovo, "Elimina" e "Tutte le colonne".
/// Restituisce `true` se la vista in uso è cambiata.
fn scelta_vista(ui: &mut Ui, id: &str, stato: &mut StatoGriglia, titoli: &[String]) -> bool {
    let mut cambiata = false;
    ui.horizontal(|ui| {
        ui.label("Vista:");
        let mut nomi: Vec<String> = stato.viste.iter().map(|v| v.nome.clone()).collect();
        if !nomi.iter().any(|n| n == VISTA_TUTTO) {
            nomi.insert(0, VISTA_TUTTO.to_owned());
        }
        egui::ComboBox::from_id_salt((id, "vista"))
            .selected_text(RichText::new(&stato.vista.nome).strong())
            .width(220.0)
            .show_ui(ui, |ui| {
                for nome in nomi {
                    if ui
                        .selectable_label(stato.vista.nome == nome, &nome)
                        .clicked()
                    {
                        let larghezze = stato.vista.larghezze.clone();
                        stato.vista = stato
                            .viste
                            .iter()
                            .find(|v| v.nome == nome)
                            .cloned()
                            .unwrap_or_else(|| Vista::tutto(larghezze));
                        cambiata = true;
                    }
                }
            });
        let base = stato.vista.nome == VISTA_TUTTO;
        if ui
            .add_enabled(!base, egui::Button::new("🗑 Elimina"))
            .on_hover_text("Elimina questa vista (la vista di base non si elimina)")
            .clicked()
        {
            let nome = stato.vista.nome.clone();
            stato.viste.retain(|v| v.nome != nome);
            let larghezze = stato.vista.larghezze.clone();
            stato.vista = stato
                .viste
                .iter()
                .find(|v| v.nome == VISTA_TUTTO)
                .cloned()
                .unwrap_or_else(|| Vista::tutto(larghezze));
            cambiata = true;
        }
    });
    ui.horizontal(|ui| {
        ui.label("Salva come:");
        ui.add(
            egui::TextEdit::singleline(&mut stato.nome_nuova_vista)
                .hint_text("VISUALIZZA_3_CAMPI")
                .desired_width(220.0),
        );
        let nome = stato
            .nome_nuova_vista
            .trim()
            .to_uppercase()
            .replace([' ', ';', ':'], "_");
        if ui
            .add_enabled(!nome.is_empty(), egui::Button::new("💾 Salva"))
            .on_hover_text("Salva le colonne di adesso con questo nome e passa alla nuova vista")
            .clicked()
        {
            stato.vista.nome = nome;
            stato.nome_nuova_vista.clear();
            cambiata = true;
        }
        if ui
            .button("Tutte le colonne")
            .on_hover_text(
                "Mostra tutte le colonne, nell'ordine della tabella (nella vista in uso)",
            )
            .clicked()
        {
            let nome = stato.vista.nome.clone();
            stato.vista = Vista::tutto(stato.vista.larghezze.clone());
            stato.vista.nome = nome;
            cambiata = true;
        }
    });
    ui.label(
        RichText::new(format!(
            "{} colonne su {} visibili",
            stato.vista.mostrate().len(),
            titoli.len()
        ))
        .weak(),
    );
    cambiata
}

/// Elenco delle colonne nell'ordine della vista: ≡ da trascinare, numero d'ordine, spunta, nome, larghezza.
/// Restituisce `true` se qualcosa è cambiato.
fn elenco_colonne(ui: &mut Ui, stato: &mut StatoGriglia, titoli: &[String]) -> bool {
    let mut cambiata = false;
    let mut sposta: Option<(usize, usize)> = None;
    let totale = stato.vista.ordine.len();
    egui::ScrollArea::vertical()
        .max_height(460.0)
        .show(ui, |ui| {
            egui::Grid::new("lib_egui_elenco_colonne")
                .num_columns(5)
                .striped(true)
                .show(ui, |ui| {
                    ui.label("");
                    ui.label(RichText::new("N.").strong());
                    ui.label(RichText::new("Vede").strong());
                    ui.label(RichText::new("Colonna").strong());
                    ui.label(RichText::new("Larghezza").strong());
                    ui.end_row();
                    for posizione in 0..totale {
                        let Some(&colonna) = stato.vista.ordine.get(posizione) else {
                            continue;
                        };
                        // i 3 trattini: si trascinano su un'altra riga per portare qui la colonna
                        let maniglia = ui
                            .add(
                                egui::Label::new(RichText::new("≡").size(18.0))
                                    .sense(egui::Sense::drag()),
                            )
                            .on_hover_cursor(egui::CursorIcon::Grab)
                            .on_hover_text("Trascina su un'altra riga per spostare la colonna");
                        maniglia.dnd_set_drag_payload(colonna);
                        if let Some(trascinata) = maniglia.dnd_release_payload::<usize>() {
                            sposta = Some((*trascinata, posizione));
                        }
                        let mut numero = posizione + 1;
                        if ui
                            .add(egui::DragValue::new(&mut numero).range(1..=totale))
                            .on_hover_text(
                                "Numero d'ordine: scrivi un altro numero per spostare la colonna",
                            )
                            .changed()
                        {
                            sposta = Some((colonna, numero - 1));
                        }
                        if let Some(v) = stato.vista.visibili.get_mut(colonna) {
                            cambiata |= ui
                                .checkbox(v, "")
                                .on_hover_text("Vero: la colonna si vede; falso: è nascosta")
                                .changed();
                        }
                        let titolo = titoli.get(colonna).map_or("", String::as_str);
                        let riga = ui.label(titolo);
                        if let Some(trascinata) = riga.dnd_release_payload::<usize>() {
                            sposta = Some((*trascinata, posizione));
                        }
                        if let Some(l) = stato.vista.larghezze.get_mut(colonna) {
                            cambiata |= ui
                                .add(
                                    egui::DragValue::new(l)
                                        .range(LARGHEZZA_MINIMA..=1200.0)
                                        .suffix(" px"),
                                )
                                .changed();
                        }
                        ui.end_row();
                    }
                });
        });
    if let Some((colonna, posizione)) = sposta {
        stato.vista.sposta(colonna, posizione);
        cambiata = true;
    }
    cambiata
}

#[cfg(test)]
mod test {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn riga_della_vista_avanti_e_indietro() {
        let titoli: Vec<String> = ["ID", "NOME", "NOTE"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let mut v = Vista::tutto(vec![60.0, 200.0, 120.0]);
        v.nome = "VISUALIZZA_2_CAMPI".into();
        v.visibili[2] = false;
        v.sposta(1, 0);
        let riga = in_riga("T", &v, &titoli);
        assert_eq!(riga, "T;VISUALIZZA_2_CAMPI;NOME:1:200;ID:1:60;NOTE:0:120");
        let parti: Vec<&str> = riga.strip_prefix("T;").unwrap().split(';').collect();
        let letta = da_riga(&parti, &titoli, &[60.0, 200.0, 120.0]).unwrap();
        assert_eq!(letta, v);
    }

    #[test]
    fn colonne_nuove_in_fondo_e_sparite_saltate() {
        let titoli: Vec<String> = ["A", "B", "C"].iter().map(|s| (*s).to_owned()).collect();
        let parti = ["V", "C:1:50", "X:1:50", "A:0:70"];
        let v = da_riga(&parti, &titoli, &[10.0, 20.0, 30.0]).unwrap();
        assert_eq!(v.ordine, [2, 0, 1], "X non c'è più; B è nuova, in fondo");
        assert_eq!(v.mostrate(), [2, 1]);
    }
}
