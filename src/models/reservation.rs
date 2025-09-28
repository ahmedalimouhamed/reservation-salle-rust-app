use chrono::{DateTime, Local, NaiveDateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum StatutReservation{
    Confirmee,
    EnAttente,
    Annulee,
    Terminee
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reservation{
    pub id: u32,
    pub salle_id: u32,
    pub utilisateur_id: u32,
    pub titre: String,
    pub description: Option<String>,
    pub date_debut: NaiveDateTime,
    pub date_fin: NaiveDateTime,
    pub statut: StatutReservation,
    pub nombre_participants: u16,
    pub equipements_supplementaires: Vec<u32>,
    pub date_creation: DateTime<Local>,
    pub date_modification: DateTime<Local>,
    pub recurrence: Option<Recurrence>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recurrence{
    pub type_reccuence: TypeRecurrence,
    pub fin_recurrence: NaiveDateTime,
    pub exceptions: Vec<NaiveDateTime>
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TypeRecurrence{
    Quotidienne,
    Hebdomadaire,
    Mensuelle,
    Annuelle
}

impl Reservation{
    pub fn new(
        id: u32,
        salle_id:u32,
        utilisateur_id: u32,
        titre: String,
        date_debut: NaiveDateTime,
        date_fin: NaiveDateTime,
        nombre_participants: u16
    )-> Self{
        Reservation{
            id,
            salle_id,
            utilisateur_id, 
            titre, 
            description: None,
            date_debut,
            date_fin,
            statut: StatutReservation::EnAttente,
            nombre_participants,
            equipements_supplementaires: Vec::new(),
            date_creation: Local::now(),
            date_modification: Local::now(),
            recurrence: None
        }
    }

    pub fn duree_minutes(&self) -> i64{
        (self.date_fin - self.date_debut).num_minutes()
    }

    pub fn est_en_cours(&self) -> bool{
        let maintenant = Local::now().naive_local();
        maintenant >= self.date_debut && maintenant <= self.date_fin
    }

    pub fn est_a_venir(&self) -> bool{
        Local::now().naive_local() < self.date_debut
    }

    pub fn est_terminnee(&self) -> bool{
        Local::now().naive_local() > self.date_fin
    }
 
    pub fn chevauche(&self, autre: &Reservation) -> bool{
        self.salle_id == autre.salle_id &&
        self.date_debut < autre.date_fin &&
        self.date_fin > autre.date_debut
    }

    pub fn ajouter_equipement(&mut self, equipement_id: u32){
        if !self.equipements_supplementaires.contains(&equipement_id){
            self.equipements_supplementaires.push(equipement_id)
        }
    
    }
}