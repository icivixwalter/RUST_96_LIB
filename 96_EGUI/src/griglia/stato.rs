//! Stato di una griglia, senza disegno: record corrente, cella attiva, selezione, filtri per colonna, ordinamento,
//! vista delle colonne (ordine, colonne mostrate, larghezze) e grandezza del carattere.
//!
//! Le righe che si vedono sono un **indice** sulle righe dei dati (`indice`): prima i filtri, poi l'ordinamento.
//! L'indice si ricalcola solo quando cambia qualcosa (dati, filtri, ordinamento), non a ogni fotogramma.

use super::DatiGriglia;
use base_err::Risultato;
use egui_custom::prelude::{SearchWords, normalize_for_search};
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap};
use std::hash::{Hash, Hasher};

/// Grandezza del carattere all'apertura.
pub const CARATTERE_INIZIALE: f32 = 14.0;
/// Grandezza minima del carattere (pulsante `-` della testata).
pub const CARATTERE_MINIMO: f32 = 10.0;
/// Grandezza massima del carattere (pulsante `+` della testata).
pub const CARATTERE_MASSIMO: f32 = 32.0;
/// Larghezza minima di una colonna.
pub const LARGHEZZA_MINIMA: f32 = 30.0;
/// Nome della vista di base: tutte le colonne, nell'ordine della tabella.
pub const VISTA_TUTTO: &str = "VISUALIZZA_TUTTO";

/// Verso dell'ordinamento di una colonna.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verso {
    /// Dalla A alla Z (e dal numero più piccolo al più grande).
    Crescente,
    /// Dalla Z alla A.
    Decrescente,
}

/// Che cosa è selezionato nella griglia, oltre al record corrente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Selezione {
    /// Niente oltre alla cella attiva (o al record corrente, se non c'è una cella attiva).
    #[default]
    Nessuna,
    /// Il record corrente intero (clic sul selettore a sinistra).
    Record,
    /// Una colonna intera (clic sul suo titolo), con l'indice della colonna nei dati.
    Colonna(usize),
    /// Tutta la griglia (clic sull'angolo in alto a sinistra).
    Tutto,
}

/// Filtro di una colonna: testo anche parziale e valori tolti dall'elenco a spunte.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filtro {
    /// Testo cercato nella colonna (parti di parola, senza maiuscole e accenti); vuoto = nessun filtro di testo.
    pub testo: String,
    /// Valori tolti con le spunte: le righe con questi valori non si vedono.
    pub esclusi: BTreeSet<String>,
}

impl Filtro {
    /// Il filtro toglie qualcosa.
    pub fn attivo(&self) -> bool {
        !self.testo.trim().is_empty() || !self.esclusi.is_empty()
    }
}

/// Vista delle colonne: quali si vedono, in che ordine e con che larghezza. Si salva con un nome
/// (per esempio `VISUALIZZA_3_CAMPI`); la vista di base è [`VISTA_TUTTO`].
#[derive(Debug, Clone, PartialEq)]
pub struct Vista {
    /// Nome della vista.
    pub nome: String,
    /// Indici delle colonne dei dati, nell'ordine in cui si vedono (tutte, anche quelle nascoste).
    pub ordine: Vec<usize>,
    /// Per ogni colonna dei dati: si vede (`true`) o è nascosta.
    pub visibili: Vec<bool>,
    /// Per ogni colonna dei dati: larghezza in pixel.
    pub larghezze: Vec<f32>,
}

impl Vista {
    /// La vista di base: tutte le colonne, nell'ordine dei dati, con le larghezze date.
    pub fn tutto(larghezze: Vec<f32>) -> Self {
        Self {
            nome: VISTA_TUTTO.to_owned(),
            ordine: (0..larghezze.len()).collect(),
            visibili: vec![true; larghezze.len()],
            larghezze,
        }
    }

    /// Le colonne che si vedono, nell'ordine della vista.
    pub fn mostrate(&self) -> Vec<usize> {
        self.ordine
            .iter()
            .copied()
            .filter(|c| self.visibili.get(*c).copied().unwrap_or(false))
            .collect()
    }

    /// Larghezza della colonna `colonna` dei dati.
    pub fn larghezza(&self, colonna: usize) -> f32 {
        self.larghezze.get(colonna).copied().unwrap_or(120.0)
    }

    /// Porta la colonna `colonna` dei dati alla posizione `posizione` (da 0) dell'ordine.
    pub fn sposta(&mut self, colonna: usize, posizione: usize) {
        if let Some(da) = self.ordine.iter().position(|c| *c == colonna) {
            let c = self.ordine.remove(da);
            let a = posizione.min(self.ordine.len());
            self.ordine.insert(a, c);
        }
    }

    /// Sposta la colonna di un posto fra quelle che si vedono: `-1` a sinistra, `+1` a destra.
    pub fn sposta_di_uno(&mut self, colonna: usize, verso_destra: bool) {
        let mostrate = self.mostrate();
        let Some(qui) = mostrate.iter().position(|c| *c == colonna) else {
            return;
        };
        let vicina = if verso_destra {
            mostrate.get(qui + 1)
        } else {
            qui.checked_sub(1).and_then(|i| mostrate.get(i))
        };
        if let Some(&vicina) = vicina
            && let Some(posizione) = self.ordine.iter().position(|c| *c == vicina)
        {
            self.sposta(colonna, posizione);
        }
    }

    /// Mette la vista d'accordo con `quante` colonne dei dati: se il numero è cambiato (un'altra tabella, una colonna
    /// in più) torna alla vista di base con le `larghezze` date, tenendo il nome.
    pub fn riconcilia(&mut self, larghezze: &[f32]) {
        let n = larghezze.len();
        let mut ordinate = self.ordine.clone();
        ordinate.sort_unstable();
        if self.visibili.len() != n
            || self.larghezze.len() != n
            || ordinate != (0..n).collect::<Vec<_>>()
        {
            let nome = std::mem::take(&mut self.nome);
            *self = Self::tutto(larghezze.to_vec());
            self.nome = nome;
        }
    }
}

/// Stato di una griglia: lo tiene chi la mostra, uno per griglia.
#[derive(Debug, Clone)]
pub struct StatoGriglia {
    /// Posizione del record corrente fra le righe che si vedono (da 0).
    pub corrente: usize,
    /// Il record corrente è la riga "(Nuovo)" in fondo.
    pub nuovo: bool,
    /// Al prossimo disegno la griglia scorre fino al record corrente (dopo un comando del navigatore).
    pub(super) scorri: bool,
    /// Colonna dei dati della cella attiva (clic su una cella; frecce su e giù restano nella colonna).
    pub cella: Option<usize>,
    /// Testo della cella in modifica, finché non si conferma (Invio) o si annulla (Esc).
    pub(super) modifica: Option<String>,
    /// La modifica è appena cominciata: al prossimo disegno il testo si seleziona tutto.
    pub(super) seleziona_testo: bool,
    /// Valore della cella quando è cominciata la modifica: finché il testo è uguale, le frecce ⇦ ⇨ cambiano campo;
    /// dopo che si è scritto, muovono il cursore nel testo (come Access).
    pub(super) originale: Option<String>,
    /// Al prossimo disegno la griglia scorre in orizzontale fino alla cella attiva (dopo ⇦ ⇨, Fine, Home).
    pub(super) scorri_cella: bool,
    /// Scorrimento orizzontale attuale della griglia (letto a ogni disegno): serve a scorrere solo quanto basta.
    pub(super) scorrimento_x: f32,
    /// Scorrimento verticale attuale delle righe e altezza della parte che si vede (letti a ogni disegno).
    pub(super) scorrimento_y: f32,
    /// Altezza della parte visibile delle righe; 0 prima del primo disegno.
    pub(super) vista_y: f32,
    /// Selezione di colonna o di tutto.
    pub selezione: Selezione,
    /// Ordinamento: colonna dei dati e verso.
    pub ordine: Option<(usize, Verso)>,
    /// Filtri per colonna dei dati.
    pub filtri: HashMap<usize, Filtro>,
    /// Ricerca su tutte le colonne insieme (casella in alto del programma); vuota = nessuna ricerca.
    ricerca: String,
    /// Dopo un cambio di filtro: la riga dei dati che era corrente, da ritrovare fra quelle rimaste.
    segui: Option<usize>,
    /// Vista delle colonne in uso.
    pub vista: Vista,
    /// Viste salvate per questa tabella (compresa, se salvata, quella di base).
    pub viste: Vec<Vista>,
    /// Grandezza del carattere delle celle.
    pub carattere: f32,
    /// La finestra delle colonne è aperta.
    pub finestra_colonne: bool,
    /// Nome per "Salva come" nella finestra delle colonne.
    pub(super) nome_nuova_vista: String,
    /// Avviso da mostrare nella testata (sola lettura, errore di scrittura); si toglie al clic successivo.
    pub avviso: Option<String>,
    /// Che cosa ha copiato l'ultimo Ctrl+C, da mostrare nella testata; si toglie al clic successivo.
    pub(super) copiato: Option<String>,
    /// Righe dei dati che si vedono, in ordine (filtri e ordinamento applicati).
    indice: Vec<usize>,
    /// Impronta di dati, filtri e ordinamento con cui è stato calcolato `indice`.
    impronta: Option<u64>,
    /// Si alza a ogni cambio di filtri, ordinamento o valori: obbliga a ricalcolare l'indice.
    generazione: u64,
    /// Tabella (nome dei dati) per cui sono state caricate le viste.
    tabella: Option<String>,
    /// Doppio clic su una cella-collegamento (colonna con `DatiGriglia::link` vera): `(riga dei dati, colonna)`.
    /// Vale per un solo disegno (la griglia lo azzera all'inizio di `mostra`); chi mostra la griglia lo legge
    /// dopo `mostra` per aprire l'indirizzo. `None` = nessun doppio clic su un collegamento.
    pub link_attivato: Option<(usize, usize)>,
}

impl Default for StatoGriglia {
    fn default() -> Self {
        Self {
            corrente: 0,
            nuovo: false,
            scorri: false,
            cella: None,
            modifica: None,
            seleziona_testo: false,
            originale: None,
            scorri_cella: false,
            scorrimento_x: 0.0,
            scorrimento_y: 0.0,
            vista_y: 0.0,
            selezione: Selezione::Nessuna,
            ordine: None,
            filtri: HashMap::new(),
            ricerca: String::new(),
            segui: None,
            vista: Vista::tutto(Vec::new()),
            viste: Vec::new(),
            carattere: CARATTERE_INIZIALE,
            finestra_colonne: false,
            nome_nuova_vista: String::new(),
            avviso: None,
            copiato: None,
            indice: Vec::new(),
            impronta: None,
            generazione: 0,
            tabella: None,
            link_attivato: None,
        }
    }
}

/// Uno spostamento del navigatore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spostamento {
    /// `<<`: primo record.
    Primo,
    /// `<`: record precedente.
    Precedente,
    /// `>`: record successivo.
    Successivo,
    /// `>|`: ultimo record.
    Ultimo,
    /// Al record in posizione data (da 0), scritto nel contatore o scelto con un clic.
    Vai(usize),
}

impl StatoGriglia {
    /// Le righe dei dati che si vedono, in ordine (dopo [`Self::aggiorna`]).
    pub fn indice(&self) -> &[usize] {
        &self.indice
    }

    /// Quante righe si vedono.
    pub fn visibili(&self) -> usize {
        self.indice.len()
    }

    /// La riga dei dati del record corrente; `None` sulla riga "(Nuovo)" o senza righe.
    pub fn riga_corrente(&self) -> Option<usize> {
        if self.nuovo {
            None
        } else {
            self.indice.get(self.corrente).copied()
        }
    }

    /// Almeno un filtro è attivo (di colonna, o la ricerca su tutta la tabella).
    pub fn filtrata(&self) -> bool {
        !self.ricerca.trim().is_empty() || self.filtri.values().any(Filtro::attivo)
    }

    /// Il testo della ricerca su tutte le colonne.
    pub fn ricerca(&self) -> &str {
        &self.ricerca
    }

    /// Cerca `testo` in tutte le colonne: restano le righe con tutte le parole, anche parziali e in colonne diverse.
    pub fn cerca(&mut self, testo: &str) {
        if self.ricerca != testo {
            testo.clone_into(&mut self.ricerca);
            self.filtro_cambiato();
        }
    }

    /// Filtro di testo della colonna `colonna` dei dati: restano le righe che contengono le parole, anche parziali.
    pub fn filtra_colonna(&mut self, colonna: usize, testo: &str) {
        testo.clone_into(&mut self.filtri.entry(colonna).or_default().testo);
        self.filtro_cambiato();
    }

    /// Un filtro è cambiato: si ricalcolano le righe e il record corrente resta lo stesso, se si vede ancora
    /// (altrimenti il primo). Senza, la cella attiva finirebbe su un altro record.
    pub fn filtro_cambiato(&mut self) {
        self.segui = self.riga_corrente().or(self.segui);
        self.cambiato();
    }

    /// Obbliga a ricalcolare le righe che si vedono (dopo un cambio di filtri, ordinamento o valori).
    pub fn cambiato(&mut self) {
        self.generazione += 1;
    }

    /// Toglie tutti i filtri.
    pub fn togli_filtri(&mut self) {
        self.filtri.clear();
        self.ricerca.clear();
        self.filtro_cambiato();
    }

    /// Ordina per `colonna` dei dati nel `verso` dato (`None`: toglie l'ordinamento).
    pub fn ordina(&mut self, ordine: Option<(usize, Verso)>) {
        self.ordine = ordine;
        self.cambiato();
    }

    /// Mette d'accordo stato e dati: vista delle colonne (se la tabella è cambiata carica le viste salvate) e
    /// righe che si vedono, ricalcolate solo se dati, filtri o ordinamento sono cambiati.
    pub fn aggiorna(&mut self, dati: &dyn DatiGriglia) {
        let colonne = dati.colonne();
        let larghezze: Vec<f32> = colonne.iter().map(|c| c.larghezza).collect();
        let nome = dati.nome();
        if self.tabella.as_deref() != Some(nome.as_str()) {
            // un'altra tabella: niente filtri, ordinamento e selezione della precedente; le sue viste salvate
            self.tabella = Some(nome.clone());
            self.filtri.clear();
            self.ricerca.clear();
            self.segui = None;
            self.ordine = None;
            self.selezione = Selezione::Nessuna;
            self.cella = None;
            self.modifica = None;
            self.corrente = 0;
            self.nuovo = false;
            let titoli: Vec<String> = colonne.iter().map(|c| c.titolo.clone()).collect();
            self.viste = super::viste::carica(&nome, &titoli, &larghezze);
            self.vista = super::viste::scelta(&nome, &self.viste)
                .unwrap_or_else(|| Vista::tutto(larghezze.clone()));
        }
        self.vista.riconcilia(&larghezze);
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (
            nome,
            dati.righe(),
            colonne.len(),
            dati.versione(),
            self.generazione,
        )
            .hash(&mut h);
        let impronta = h.finish();
        if self.impronta != Some(impronta) {
            self.indice = calcola_indice(dati, &self.filtri, &self.ricerca, self.ordine);
            self.impronta = Some(impronta);
            if let Some(riga) = self.segui.take() {
                let posizione = self.indice.iter().position(|r| *r == riga);
                if posizione.is_none() {
                    // il record non si vede più: niente cella attiva né modifica su un altro record
                    self.modifica = None;
                    self.cella = None;
                }
                self.corrente = posizione.unwrap_or(0);
                self.scorri = true;
            }
            self.corrente = self.corrente.min(self.indice.len().saturating_sub(1));
        }
    }

    /// Applica uno spostamento, sempre dentro le righe che si vedono (con zero righe resta 0); lascia la riga
    /// "(Nuovo)" e fa scorrere la griglia fino al nuovo record corrente.
    pub fn sposta(&mut self, spostamento: Spostamento, totale: usize) {
        let ultimo = totale.saturating_sub(1);
        self.corrente = match spostamento {
            Spostamento::Primo => 0,
            Spostamento::Precedente if self.nuovo => ultimo,
            Spostamento::Precedente => self.corrente.saturating_sub(1),
            Spostamento::Successivo => self.corrente + 1,
            Spostamento::Ultimo => ultimo,
            Spostamento::Vai(n) => n,
        }
        .min(ultimo);
        self.nuovo = false;
        self.modifica = None;
        self.scorri = true;
    }

    /// `>>`: un record nuovo vuoto. Se i dati si modificano lo aggiunge e lo rende corrente (con la prima colonna
    /// attiva); se sono in sola lettura porta sulla riga "(Nuovo)" e lo dice nell'avviso.
    pub fn nuovo_record(&mut self, dati: &mut dyn DatiGriglia) -> Risultato<()> {
        if let Some(motivo) = dati.sola_lettura() {
            self.nuovo = true;
            self.scorri = true;
            self.avviso = Some(format!("Nuovo record non permesso: {motivo}"));
            return Ok(());
        }
        let riga = dati.aggiungi()?;
        // il record nuovo deve vedersi anche con i filtri: si tolgono
        self.filtri.clear();
        self.ricerca.clear();
        self.cambiato();
        self.aggiorna(dati);
        let posizione = self.indice.iter().position(|r| *r == riga).unwrap_or(0);
        self.sposta(Spostamento::Vai(posizione), self.indice.len());
        // la prima colonna che si può scrivere (il numero progressivo no)
        self.cella = self
            .vista
            .mostrate()
            .into_iter()
            .find(|c| !dati.colonna_fissa(*c));
        self.selezione = Selezione::Nessuna;
        Ok(())
    }

    /// Elimina il record corrente; il corrente resta nella stessa posizione o va sull'ultimo.
    pub fn elimina(&mut self, dati: &mut dyn DatiGriglia) -> Risultato<()> {
        let Some(riga) = self.riga_corrente() else {
            return Ok(());
        };
        dati.elimina(riga)?;
        self.cambiato();
        self.aggiorna(dati);
        self.sposta(Spostamento::Vai(self.corrente), self.indice.len());
        Ok(())
    }

    /// Comincia a modificare la cella attiva del record corrente: il testo si selezionerà tutto. In sola lettura
    /// lo dice nell'avviso e non comincia.
    pub fn comincia_modifica(&mut self, dati: &dyn DatiGriglia) {
        let (Some(riga), Some(colonna)) = (self.riga_corrente(), self.cella) else {
            return;
        };
        if let Some(motivo) = dati.sola_lettura() {
            self.avviso = Some(format!("Sola lettura: {motivo}"));
            return;
        }
        if dati.colonna_fissa(colonna) {
            return; // la cella resta attiva (si copia), ma non si scrive
        }
        if dati.casella(riga, colonna).is_some() {
            return; // casella di spunta: si cambia con un clic o con Spazio, non scrivendo
        }
        let valore = dati.valore(riga, colonna);
        self.originale = Some(valore.clone());
        self.modifica = Some(valore);
        self.seleziona_testo = true;
    }

    /// Tasti Fine (`fine`) e Home: l'ultimo o il primo campo del record corrente; con `tabella` (Ctrl) anche l'ultimo
    /// o il primo record, come il foglio dati di Access. La modifica in corso va confermata prima: qui si chiude.
    pub fn campo_estremo(&mut self, fine: bool, tabella: bool) {
        let mostrate = self.vista.mostrate();
        let estremo = if fine {
            mostrate.last()
        } else {
            mostrate.first()
        };
        let Some(&colonna) = estremo else {
            return;
        };
        if tabella {
            let verso = if fine {
                Spostamento::Ultimo
            } else {
                Spostamento::Primo
            };
            self.sposta(verso, self.visibili());
        }
        self.modifica = None;
        self.cella = Some(colonna);
        self.scorri_cella = true;
    }

    /// Scorrimento orizzontale che mostra la cella attiva (larghezza `vista` della parte visibile): uguale a quello
    /// attuale se la cella si vede già, altrimenti quanto basta perché entri da destra o da sinistra. `selettore` è
    /// la larghezza della colonna del selettore, a sinistra delle celle.
    pub(super) fn scorrimento_per_cella(&self, selettore: f32, vista: f32) -> f32 {
        let Some(cella) = self.cella else {
            return self.scorrimento_x;
        };
        let mostrate = self.vista.mostrate();
        let prima: f32 = mostrate
            .iter()
            .take_while(|c| **c != cella)
            .map(|c| self.vista.larghezza(*c))
            .sum();
        let (sinistra, destra) = (
            selettore + prima,
            selettore + prima + self.vista.larghezza(cella),
        );
        if sinistra < self.scorrimento_x + selettore {
            // fuori a sinistra (o sotto il selettore): la cella comincia al bordo sinistro
            (sinistra - selettore).max(0.0)
        } else if destra > self.scorrimento_x + vista {
            // fuori a destra: la cella finisce al bordo destro
            destra - vista
        } else {
            self.scorrimento_x
        }
    }

    /// Scorrimento verticale che mostra il record corrente, con righe alte `altezza` in una vista alta `vista`: quello
    /// attuale se il record si vede già, altrimenti quanto basta. Lascia vedere anche la riga prima e quella dopo e non
    /// supera mai la fine della tabella: sull'ultimo record la griglia resta ferma.
    pub(super) fn scorrimento_per_record(&self, altezza: f32, vista: f32) -> f32 {
        let posizione = if self.nuovo {
            self.visibili()
        } else {
            self.corrente
        };
        #[allow(clippy::cast_precision_loss)]
        let (riga, totale) = (
            posizione as f32 * altezza,
            (self.visibili() + 1) as f32 * altezza, // con la riga "(Nuovo)"
        );
        let y = if riga - altezza < self.scorrimento_y {
            riga - altezza
        } else if riga + 2.0 * altezza > self.scorrimento_y + vista {
            riga + 2.0 * altezza - vista
        } else {
            self.scorrimento_y
        };
        y.min(totale - vista).max(0.0)
    }

    /// Il record a `righe` di distanza dal corrente (negativo = verso l'inizio), fermandosi al primo e all'ultimo;
    /// `None` se si è già lì: il tasto tenuto premuto non fa più niente.
    pub(super) fn record_a(&self, righe: isize) -> Option<usize> {
        let ultimo = self.visibili().checked_sub(1)?;
        let da = if self.nuovo {
            self.visibili()
        } else {
            self.corrente
        };
        let a = da.saturating_add_signed(righe).min(ultimo);
        (self.nuovo && righe < 0 || !self.nuovo && a != self.corrente).then_some(a)
    }

    /// Nella cella in modifica si è scritto qualcosa (il testo non è più quello di partenza).
    pub(super) fn scritto(&self) -> bool {
        self.modifica.is_some() && self.modifica != self.originale
    }

    /// ⇨ (`avanti`) o ⇦: il campo successivo o precedente del record corrente, fra le colonne che si vedono e
    /// nel loro ordine; dopo l'ultimo campo il primo del record successivo, prima del primo l'ultimo del precedente
    /// (come il foglio dati di Access). Senza cella attiva comincia dal primo campo. La modifica in corso va
    /// confermata prima ([`Self::conferma_modifica`]): qui si chiude.
    pub fn campo(&mut self, avanti: bool) {
        let mostrate = self.vista.mostrate();
        let (Some(&primo), Some(&ultimo)) = (mostrate.first(), mostrate.last()) else {
            return;
        };
        self.modifica = None;
        self.scorri_cella = true;
        let posizione = self
            .cella
            .and_then(|c| mostrate.iter().position(|m| *m == c));
        let totale = self.visibili();
        self.cella = Some(match (posizione, avanti) {
            (None, _) => primo,
            (Some(p), true) if p + 1 < mostrate.len() => mostrate[p + 1],
            (Some(p), false) if p > 0 => mostrate[p - 1],
            // fine del record: si passa al record vicino, se c'è
            (Some(_), true) if self.corrente + 1 < totale && !self.nuovo => {
                self.sposta(Spostamento::Successivo, totale);
                primo
            }
            (Some(_), false) if self.corrente > 0 && !self.nuovo => {
                self.sposta(Spostamento::Precedente, totale);
                ultimo
            }
            (Some(p), _) => mostrate[p],
        });
    }

    /// Conferma la modifica in corso: scrive il valore nei dati (se è cambiato) e ricalcola l'ordine.
    pub fn conferma_modifica(&mut self, dati: &mut dyn DatiGriglia) -> Risultato<()> {
        let Some(testo) = self.modifica.take() else {
            return Ok(());
        };
        let (Some(riga), Some(colonna)) = (self.riga_corrente(), self.cella) else {
            return Ok(());
        };
        self.originale = None;
        if dati.valore(riga, colonna) != testo {
            dati.scrivi(riga, colonna, &testo)?;
            self.cambiato();
        }
        Ok(())
    }

    /// Valori diversi di una colonna dei dati, in ordine, per l'elenco a spunte del filtro (al massimo `massimo`).
    pub fn valori_distinti(dati: &dyn DatiGriglia, colonna: usize, massimo: usize) -> Vec<String> {
        let mut valori = BTreeSet::new();
        for r in 0..dati.righe() {
            valori.insert(dati.cella(r, colonna));
            if valori.len() >= massimo {
                break;
            }
        }
        let mut valori: Vec<String> = valori.into_iter().collect();
        valori.sort_by(|a, b| confronta(a, b));
        valori
    }

    /// Ctrl+C: il testo da copiare ([`Self::testo_da_copiare`]) e, nella testata, che cosa si è copiato.
    pub(super) fn copia(&mut self, dati: &dyn DatiGriglia) -> String {
        self.copiato = Some(match self.selezione {
            Selezione::Tutto => format!("copiati {} record", self.indice.len()),
            Selezione::Colonna(c) => format!(
                "copiata la colonna {} ({} valori)",
                dati.colonne()
                    .get(c)
                    .map_or("", |colonna| colonna.titolo.as_str()),
                self.indice.len()
            ),
            Selezione::Nessuna if self.cella.is_some() => "copiata la cella".to_owned(),
            Selezione::Record | Selezione::Nessuna => "copiato il record".to_owned(),
        });
        self.testo_da_copiare(dati)
    }

    /// Il testo da copiare con Ctrl+C: tutta la griglia, la colonna selezionata, il record o la cella attiva, con le
    /// sole colonne che si vedono, separate da tabulazioni (si incolla in Excel). Sono i valori veri
    /// ([`DatiGriglia::valore`]): una password si copia anche quando a video ci sono i pallini.
    pub fn testo_da_copiare(&self, dati: &dyn DatiGriglia) -> String {
        let mostrate = self.vista.mostrate();
        let righe: Vec<usize> = match self.selezione {
            Selezione::Tutto | Selezione::Colonna(_) => self.indice.clone(),
            Selezione::Record | Selezione::Nessuna => self.riga_corrente().into_iter().collect(),
        };
        let colonne: Vec<usize> = match self.selezione {
            Selezione::Colonna(c) => vec![c],
            Selezione::Nessuna => self.cella.map_or(mostrate, |c| vec![c]),
            Selezione::Tutto | Selezione::Record => mostrate,
        };
        let una_cella = righe.len() == 1 && colonne.len() == 1;
        righe
            .iter()
            .map(|r| {
                colonne
                    .iter()
                    .map(|c| {
                        let v = dati.valore(*r, *c);
                        // un a capo o una tabulazione dentro un valore sposterebbe le celle in Excel
                        if una_cella {
                            v
                        } else {
                            v.replace(['\t', '\r', '\n'], " ")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\t")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Confronto di due valori per l'ordinamento: numeri come numeri (anche con la virgola), il resto come testo senza
/// maiuscole e accenti; i valori vuoti vengono prima.
pub fn confronta(a: &str, b: &str) -> Ordering {
    let numero = |s: &str| s.trim().replace(',', ".").parse::<f64>().ok();
    match (a.trim().is_empty(), b.trim().is_empty()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Less,
        (false, true) => return Ordering::Greater,
        _ => {}
    }
    match (numero(a), numero(b)) {
        (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
        _ => normalize_for_search(a).cmp(&normalize_for_search(b)),
    }
}

/// Le righe dei dati che passano tutti i filtri e la ricerca, nell'ordine scelto (stabile: a parità resta l'ordine
/// dei dati). Il filtro di testo di una colonna nascosta (password) cerca nel valore vero, perché a video ci sono i
/// pallini; la ricerca su tutta la tabella guarda solo quello che si legge.
fn calcola_indice(
    dati: &dyn DatiGriglia,
    filtri: &HashMap<usize, Filtro>,
    ricerca: &str,
    ordine: Option<(usize, Verso)>,
) -> Vec<usize> {
    // le parole si preparano una volta sola, non per ogni riga
    let attivi: Vec<(usize, &Filtro, SearchWords)> = filtri
        .iter()
        .filter(|(_, f)| f.attivo())
        .map(|(c, f)| (*c, f, SearchWords::new(&f.testo)))
        .collect();
    let passa = |r: usize| {
        attivi.iter().all(|(c, f, parole)| {
            let cella = dati.cella(r, *c);
            if f.esclusi.contains(&cella) {
                return false;
            }
            if dati.nascosta(r, *c) {
                parole.matches(&dati.valore(r, *c))
            } else {
                parole.matches(&cella)
            }
        })
    };
    let ovunque = SearchWords::new(ricerca);
    let colonne = dati.colonne().len();
    let trovata = |r: usize| {
        ovunque.is_empty() || {
            // una colonna per riga: una parola non si trova mai a cavallo di due colonne
            let celle: Vec<String> = (0..colonne).map(|c| dati.cella(r, c)).collect();
            ovunque.matches(&celle.join("\n"))
        }
    };
    let mut indice: Vec<usize> = (0..dati.righe())
        .filter(|r| passa(*r) && trovata(*r))
        .collect();
    if let Some((colonna, verso)) = ordine {
        let mut chiavi: Vec<(usize, String)> = indice
            .iter()
            .map(|r| (*r, dati.cella(*r, colonna)))
            .collect();
        chiavi.sort_by(|(_, a), (_, b)| {
            let o = confronta(a, b);
            if verso == Verso::Decrescente {
                o.reverse()
            } else {
                o
            }
        });
        indice = chiavi.into_iter().map(|(r, _)| r).collect();
    }
    indice
}

#[cfg(test)]
mod test {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::griglia::{Colonna, GrigliaInMemoria};

    /// Griglia di prova: codice, nome, importo.
    fn dati() -> GrigliaInMemoria {
        GrigliaInMemoria::con_righe(
            "PROVA_STATO",
            vec![
                Colonna::nuova("Codice", 80.0),
                Colonna::nuova("Nome", 200.0),
                Colonna::nuova("Importo", 90.0),
            ],
            &[
                &["A3", "Tester Carla", "10"],
                &["A1", "Sempronio Gianni", "9,5"],
                &["A2", "Bianchi Ugo", "100"],
                &["A4", "", "2"],
            ],
        )
    }

    /// Stato già allineato ai dati.
    fn stato(d: &GrigliaInMemoria) -> StatoGriglia {
        let mut s = StatoGriglia::default();
        s.aggiorna(d);
        s
    }

    #[test]
    fn ordina_a_z_e_z_a_con_numeri_e_vuoti() {
        let d = dati();
        let mut s = stato(&d);
        s.ordina(Some((2, Verso::Crescente)));
        s.aggiorna(&d);
        assert_eq!(
            s.indice(),
            [3, 1, 0, 2],
            "2 < 9,5 < 10 < 100: numeri come numeri"
        );
        s.ordina(Some((1, Verso::Crescente)));
        s.aggiorna(&d);
        assert_eq!(s.indice(), [3, 2, 1, 0], "il vuoto prima, poi B, S, T");
        s.ordina(Some((1, Verso::Decrescente)));
        s.aggiorna(&d);
        assert_eq!(s.indice(), [0, 1, 2, 3]);
    }

    #[test]
    fn filtro_di_testo_parziale_e_a_spunte() {
        let d = dati();
        let mut s = stato(&d);
        s.filtri.entry(1).or_default().testo = "gian".into();
        s.cambiato();
        s.aggiorna(&d);
        assert_eq!(s.indice(), [1]);
        assert!(s.filtrata());
        s.filtri.clear();
        s.filtri.entry(0).or_default().esclusi.insert("A1".into());
        s.cambiato();
        s.aggiorna(&d);
        assert_eq!(s.indice(), [0, 2, 3], "A1 tolto con la spunta");
        s.togli_filtri();
        s.aggiorna(&d);
        assert_eq!(s.visibili(), 4);
    }

    #[test]
    fn vista_ordine_visibili_e_sposta() {
        let mut v = Vista::tutto(vec![80.0, 200.0, 90.0]);
        v.visibili[1] = false;
        assert_eq!(v.mostrate(), [0, 2]);
        v.sposta(2, 0);
        assert_eq!(v.ordine, [2, 0, 1]);
        v.sposta_di_uno(0, false);
        assert_eq!(
            v.mostrate(),
            [0, 2],
            "a sinistra di un posto fra le mostrate"
        );
        v.riconcilia(&[50.0, 50.0]);
        assert_eq!(v.mostrate(), [0, 1], "un'altra tabella: di nuovo tutte");
        assert_eq!(v.nome, VISTA_TUTTO);
    }

    #[test]
    fn navigatore_nuovo_record_e_modifica() {
        let mut d = dati();
        let mut s = stato(&d);
        s.sposta(Spostamento::Ultimo, s.visibili());
        assert_eq!(s.corrente, 3);
        s.sposta(Spostamento::Successivo, s.visibili());
        assert_eq!(s.corrente, 3, "dopo l'ultimo resta sull'ultimo");
        s.nuovo_record(&mut d).unwrap();
        assert_eq!(d.righe(), 5, ">> aggiunge un record vuoto");
        assert_eq!(s.riga_corrente(), Some(4));
        s.cella = Some(1);
        s.comincia_modifica(&d);
        s.modifica = Some("Nuovo nome".into());
        s.conferma_modifica(&mut d).unwrap();
        assert_eq!(d.cella(4, 1), "Nuovo nome");
        s.sposta(Spostamento::Primo, s.visibili());
        assert_eq!(s.corrente, 0, "<< torna al primo");
    }

    #[test]
    fn frecce_destra_e_sinistra_nei_campi_del_record() {
        let mut d = GrigliaInMemoria::esempio(3);
        let mut s = StatoGriglia::default();
        s.aggiorna(&d);
        let mostrate = s.vista.mostrate();
        let n = mostrate.len();
        s.cella = mostrate.first().copied();
        s.campo(true);
        assert_eq!(
            s.cella,
            mostrate.get(1).copied(),
            "⇨: campo successivo dello stesso record"
        );
        assert_eq!(s.corrente, 0);
        s.campo(false);
        s.campo(false);
        assert_eq!(
            s.cella,
            mostrate.first().copied(),
            "⇦ sul primo campo del primo record: resta"
        );
        s.cella = mostrate.last().copied();
        s.campo(true);
        assert_eq!(
            (s.corrente, s.cella),
            (1, mostrate.first().copied()),
            "dopo l'ultimo campo: record successivo"
        );
        s.campo(false);
        assert_eq!(
            (s.corrente, s.cella),
            (0, mostrate.get(n - 1).copied()),
            "prima del primo: record precedente"
        );
        // il campo raggiunto si modifica con il testo di partenza: finché non si scrive, le frecce cambiano campo
        s.comincia_modifica(&d);
        assert!(!s.scritto());
        s.modifica = Some("scritto".into());
        assert!(s.scritto());
        s.conferma_modifica(&mut d).unwrap();
        assert!(!s.scritto());
        // Fine e Home: ultimo e primo campo del record; con Ctrl anche ultimo e primo record
        s.campo_estremo(true, false);
        assert_eq!((s.corrente, s.cella), (0, mostrate.last().copied()), "Fine");
        s.campo_estremo(false, false);
        assert_eq!(
            (s.corrente, s.cella),
            (0, mostrate.first().copied()),
            "Home"
        );
        s.campo_estremo(true, true);
        assert_eq!(
            (s.corrente, s.cella),
            (2, mostrate.last().copied()),
            "Ctrl+Fine"
        );
        s.campo_estremo(false, true);
        assert_eq!(
            (s.corrente, s.cella),
            (0, mostrate.first().copied()),
            "Ctrl+Home"
        );
    }

    #[test]
    fn sola_lettura_non_modifica() {
        let mut d = dati();
        d.blocca("Access è il proprietario");
        let mut s = stato(&d);
        s.cella = Some(0);
        s.comincia_modifica(&d);
        assert!(s.modifica.is_none());
        assert!(s.avviso.as_deref().unwrap().contains("Access"));
        s.nuovo_record(&mut d).unwrap();
        assert_eq!(d.righe(), 4, "nessun record aggiunto");
        assert!(s.nuovo, "il cursore va sulla riga (Nuovo)");
    }

    #[test]
    fn copia_record_colonna_e_tutto() {
        let d = dati();
        let mut s = stato(&d);
        assert_eq!(s.testo_da_copiare(&d), "A3\tTester Carla\t10");
        s.cella = Some(1);
        assert_eq!(s.testo_da_copiare(&d), "Tester Carla", "la cella attiva");
        s.selezione = Selezione::Record;
        assert_eq!(s.testo_da_copiare(&d), "A3\tTester Carla\t10");
        s.selezione = Selezione::Colonna(0);
        assert_eq!(s.testo_da_copiare(&d), "A3\nA1\nA2\nA4");
        s.selezione = Selezione::Tutto;
        assert_eq!(s.testo_da_copiare(&d).lines().count(), 4);
    }

    #[test]
    fn valori_distinti_in_ordine() {
        let d = dati();
        assert_eq!(
            StatoGriglia::valori_distinti(&d, 0, 100),
            ["A1", "A2", "A3", "A4"]
        );
    }

    #[test]
    fn ricerca_su_tutte_le_colonne_e_record_corrente() {
        let mut g = GrigliaInMemoria::con_righe(
            "PROVA_RICERCA",
            vec![Colonna::nuova("A", 80.0), Colonna::nuova("B", 80.0)],
            &[&["rosso", "uno"], &["verde", "due"], &["rosa", "tre"]],
        );
        let mut s = StatoGriglia::default();
        s.aggiorna(&g);
        s.sposta(Spostamento::Vai(2), s.visibili());
        s.cella = Some(1);
        s.comincia_modifica(&g);
        // due parole parziali in colonne diverse; il record corrente resta lo stesso, anche se cambia posizione
        s.cerca("tr RO");
        s.aggiorna(&g);
        assert_eq!((s.indice(), s.riga_corrente()), (&[2][..], Some(2)));
        assert!(s.filtrata());
        // si aggiunge al filtro di colonna
        s.cerca("ro");
        s.filtra_colonna(0, "oss");
        s.aggiorna(&g);
        assert_eq!(s.indice(), [0]);
        // il record in modifica non si vede più: la modifica non finisce su un altro record
        s.conferma_modifica(&mut g).unwrap();
        assert_eq!(g.cella(0, 1), "uno");
        s.togli_filtri();
        s.aggiorna(&g);
        assert_eq!((s.visibili(), s.ricerca()), (3, ""));
    }
}
