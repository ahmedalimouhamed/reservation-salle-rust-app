use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EtatSalle{
    Disponible,
    Maintenance,
    Occupee
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TypeSalle{
    Reunion,
    Conference,
    Formation, 
    Bureau
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Salle{
    pub id: u32,
    pub nom: String,
    pub capacite: u16,
    pub type_salle: TypeSalle,
    pub etat: EtatSalle,
    pub equipements: Vec<u32>,
    pub localisation: String,
    pub desctription: Option<String>,
    pub date_creation: DateTime<Local>,
    pub heure_ouverture: u8,
    pub heure_fermeture: u8
}

impl Salle{
    pub fn new(
        id: u32,
        nom: String,
        capacite: u16,
        type_salle: TypeSalle,
        localisation: String
    )-> Self{
        Salle{
            id,
            nom,
            capacite,
            type_salle,
            etat: EtatSalle::Disponible,
            equipements: Vec::new(),
            localisation,
            desctription: None,
            date_creation: Local::now(),
            heure_ouverture: 8,
            heure_fermeture: 18
        }
    }

    pub fn est_ouverte(&self, heure: u8) -> bool{
        heure >= self.heure_ouverture && heure < self.heure_fermeture
    }

    pub fn peut_accueillir(&self, nombre_personnes: u16) -> bool{
        nombre_personnes <= self.capacite && self.etat == EtatSalle::Disponible
    }

    pub fn ajouter_equipement(&mut self, equipement_id: u32){
        if !self.equipements.contains(&equipement_id){
            self.equipements.push(equipement_id);
        }
    }

    pub fn retirer_equipent(&mut self, equipement_id: u32){
        self.equipements.retain(|&id| id != equipement_id);
    }
}