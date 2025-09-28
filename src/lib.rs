mod models;
mod services;
mod storage;

pub use models::{Salle, Utilisateur, Reservation, Equipement, TypeSalle, Role, StatutReservation, EtatSalle};
pub use services::{GestionnaireReservations, NotificationService};
pub use storage::Database;

use std::collections::HashMap;
use chrono::{NaiveDateTime, Local};

pub struct SystemeReservation{
    salles: HashMap<u32, Salle>,
    utilisateurs: HashMap<u32, Utilisateur>,
    reservations: HashMap<u32, Reservation>,
    equipements: HashMap<u32, Equipement>,

    prochain_id_salle: u32,
    prochain_id_utilisateur: u32,
    prochain_id_reservation: u32,
    prochain_id_equipement: u32,

    storage: storage::Database,
}

impl SystemeReservation{
    pub fn new() -> Result<Self, String>{
        let storage = storage::Database::new("data_reservation")?;
        let (salles, utilisateurs, reservations, equipements, next_ids) = storage.charger_donnees()?;

        Ok(SystemeReservation {
            salles,
            utilisateurs,
            reservations,
            equipements,
            prochain_id_salle: next_ids.0,
            prochain_id_utilisateur: next_ids.1,
            prochain_id_reservation: next_ids.2,
            prochain_id_equipement: next_ids.3,
            storage,
        })
    }

    pub fn sauvgarder(&self) -> Result<(), String>{
        self.storage.sauvgarder_donnees(
            &self.salles,
            &self.utilisateurs,
            &self.reservations,
            &self.equipements,
            (
                self.prochain_id_salle,
                self.prochain_id_utilisateur,
                self.prochain_id_reservation,
                self.prochain_id_equipement,
            )
        )
    }

    pub fn ajouter_salle(&mut self, nom: String, capacite: u16, type_salle: TypeSalle, localisation: String) -> u32{
        let id = self.prochain_id_salle;
        let salle = Salle::new(id, nom, capacite, type_salle, localisation);
        self.salles.insert(id, salle);
        self.prochain_id_salle += 1;

        id
    }

    pub fn obtenir_salles(&self) -> Vec<&Salle>{
        self.salles.values().collect()
    }

    pub fn obtenir_salle(&self, id: u32) -> Option<&Salle>{
        self.salles.get(&id)
    }

    pub fn salles_disponibles(&self, capacite_min:u16, type_salle: Option<TypeSalle>) -> Vec<&Salle>{
        self.salles.values()
            .filter(|s| s.capacite >= capacite_min && s.etat == EtatSalle::Disponible)
            .filter(|s| type_salle.map(|t| s.type_salle == t).unwrap_or(true))
            .collect()
    }

    pub fn ajouter_utilisateur(&mut self, nom: String, email: String, departement: String, role:Option<Role>) -> u32{
        let id = self.prochain_id_utilisateur;
        let utilisateur = Utilisateur::new(id, nom, email, departement, role);
        self.utilisateurs.insert(id, utilisateur);
        self.prochain_id_utilisateur += 1;
        id
    }

    pub fn obtenir_utilisateurs(&self) -> Vec<&Utilisateur>{
        self.utilisateurs.values().collect()
    }

    pub fn obtenir_utilisateur(&self, id: u32) -> Option<&Utilisateur>{
        self.utilisateurs.get(&id)
    }

    pub fn creer_reservation(
        &mut self,
        salle_id: u32,
        utilisateur_id: u32,
        titre: String,
        date_debut: NaiveDateTime,
        date_fin: NaiveDateTime,
        nombre_participants: u16
    )-> Result<u32, String>{
        let gestionnaire = self.creer_gestionnaire_reservation();

        gestionnaire.verifier_disponibilite(salle_id, date_debut, date_fin, None)?;
        gestionnaire.verifier_capacite(salle_id, nombre_participants)?;

        let utilisateur = self.utilisateurs.get(&utilisateur_id)
            .ok_or("utilisateur non trouvé")?;

        if !utilisateur.peut_reserver(){
            return Err("Utilisateur ne peut pas faire de réservation ".to_string());
        }

        let id = self.prochain_id_reservation;
        let reservation = Reservation::new(id, salle_id, utilisateur_id, titre, date_debut, date_fin, nombre_participants);

        self.reservations.insert(id, reservation);
        self.prochain_id_reservation += 1;

        Ok(id)
    }

    pub fn obtenir_reservation(&self, id:u32) -> Option<&Reservation>{
        self.reservations.get(&id)
    }
    
    pub fn confirmer_reservation(&mut self, reservation_id: u32, utilisateur_id: u32) -> Result<(), String>{
        let utilisateur = self.utilisateurs.get(&utilisateur_id)
            .ok_or("utilisateur non trouvé")?;

        if !utilisateur.est_gestionnaire(){
            return Err("Droits insuffisants".to_string());
        }

        let reservation = self.reservations.get_mut(&reservation_id)
            .ok_or("Réservation non trouvée")?;

        reservation.statut = StatutReservation::Confirmee;
        reservation.date_modification = Local::now();

        Ok(())
    }

    pub fn annuler_reservation(&mut self, reservation_id: u32, utilisateur_id: u32, raison: String) -> Result<(), String>{
        let reservation = self.reservations.get_mut(&reservation_id)
            .ok_or("Réservation non trouvée")?;

        let utilisateur = self.utilisateurs.get(&utilisateur_id)
            .ok_or("utilisateur non trouvé")?;

        if reservation.utilisateur_id != utilisateur_id && !utilisateur.est_gestionnaire(){
            return Err("Droits insuffisants".to_string());
        }

        reservation.statut = StatutReservation::Annulee;
        reservation.date_modification = Local::now();

        Ok(())
    }

    pub fn creer_gestionnaire_reservation(&self) -> GestionnaireReservations<'_>{
        GestionnaireReservations::new(
            &self.reservations,
            &self.salles,
            &self.utilisateurs,
            &self.equipements
        )
    }

    pub fn creer_service_notificaion(&self) -> NotificationService{
        NotificationService::new()
    }

    pub fn statistiques(&self) -> (usize, usize, usize, usize) {
        (
            self.salles.len(),
            self.utilisateurs.len(),
            self.reservations.len(),
            self.equipements.len()
        )
    }

    pub fn taux_occupation(&self, salle_id: u32, date: chrono::NaiveDate) -> f64{
        let binding = self.creer_gestionnaire_reservation();
        let reservations = binding
            .reservations_salle(salle_id, date);

        let mut minutes_occupees = 0;
        let salle = match self.salles.get(&salle_id){
            Some(s) => s,
            None => return 0.0
        };

        let minutes_ouverture = (salle.heure_fermeture - salle.heure_ouverture) as i64 * 60;

        for reservation in reservations{
            let duree = reservation.duree_minutes();
            minutes_occupees += duree;
        }

        (minutes_occupees as f64 / minutes_ouverture as f64) * 100.0
    }

}