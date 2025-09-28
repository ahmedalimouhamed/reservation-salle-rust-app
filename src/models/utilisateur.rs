use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Role{
    Utilisateur,
    Gestionnaire,
    Administrateur
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Utilisateur{
    pub id: u32,
    pub nom: String,
    pub email: String,
    pub role: Role,
    pub departement: String,
    pub telephone: Option<String>,
    pub actif: bool,
    pub date_creation: DateTime<Local>,
    pub reservations_actives: u32
}

impl Utilisateur{
    pub fn new(
        id: u32,
        nom: String,
        email: String,
        departement: String,
        role: Option<Role>,
    ) -> Self {
        Utilisateur{
            id,
            nom,
            email,
            role: role.unwrap_or(Role::Utilisateur),
            departement,
            telephone: None,
            actif: true,
            date_creation: Local::now(),
            reservations_actives: 0
        }
    }

    pub fn peut_reserver(&self) -> bool{
        self.actif && self.reservations_actives < 10
    }

    pub fn est_administrateur(&self) -> bool{
        self.role == Role::Administrateur
    }

    pub fn est_gestionnaire(&self) -> bool{
        self.role == Role::Gestionnaire || self.role == Role::Administrateur
    }
}