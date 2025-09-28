use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Equipement{
    pub id:u32,
    pub nom: String,
    pub description: String,
    pub quantite_disponible: u16,
    pub quantite_totale: u16,
    pub maintenance: bool,
    pub date_achat: Option<chrono::NaiveDate>
}

impl Equipement{
    pub fn new(
        id: u32,
        nom: String,
        description: String,
        quantite_totale: u16
    )-> Self{
        Equipement{
            id,
            nom,
            description,
            quantite_disponible: quantite_totale,
            quantite_totale,
            maintenance: false,
            date_achat: None
        }
    }

    pub fn est_disponible(&self, quantite: u16) -> bool{
        !self.maintenance && self.quantite_disponible >= quantite
    }

    pub fn reserver(&mut self, quantite: u16) -> Result<(), String>{
        if !self.est_disponible(quantite){
            return Err("Quantité non disponible".to_string());
        }
        self.quantite_disponible -= quantite;
        Ok(())
    }

    pub fn liberer(&mut self, quantite: u16){
        self.quantite_disponible = (self.quantite_disponible + quantite).min(self.quantite_totale);
    }
}