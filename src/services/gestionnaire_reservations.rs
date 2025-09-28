use crate::models::{Reservation, Salle, Utilisateur, Equipement, StatutReservation};
use chrono::{Duration, Local, NaiveDateTime, Timelike};
use std::collections::HashMap;

pub struct GestionnaireReservations<'a>{
    reservations: &'a HashMap<u32, Reservation>,
    salles: &'a HashMap<u32, Salle>,
    utilisateurs: &'a HashMap<u32, Utilisateur>,
    equipements: &'a HashMap<u32, Equipement>,
}

impl <'a> GestionnaireReservations<'a>{
    pub fn new(
        reservations: &'a HashMap<u32, Reservation>,
        salles: &'a HashMap<u32, Salle>,
        utilisateurs: &'a HashMap<u32, Utilisateur>,
        equipements: &'a HashMap<u32, Equipement>
    )-> Self{
        GestionnaireReservations{
            reservations,
            salles,
            utilisateurs,
            equipements
        }
    }

    pub fn verifier_disponibilite(
        &self,
        salle_id: u32,
        date_debut: NaiveDateTime,
        date_fin: NaiveDateTime,
        reservation_exclue: Option<u32>
    ) -> Result<(), String>{
        let salle = self.salles.get(&salle_id)
            .ok_or("Salle non trouvée")?;

        if salle.etat != crate::models::EtatSalle::Disponible{
            return Err("Salle non disponible".to_string())
        }

        let heure_debut = date_debut.hour() as u8;
        let heure_fin = date_fin.hour() as u8;

        if !salle.est_ouverte(heure_debut) || !salle.est_ouverte(heure_fin){
            return Err("La réservation est en dehors des heures d'ouverture".to_string())
        }

        let reservation_test = Reservation::new(0, salle_id, 0, "Test".to_string(), date_debut, date_fin, 1);

        for reservation in self.reservations.values() {
            if Some(reservation.id) == reservation_exclue {
                continue;
            }

            // On considère qu'une réservation EnAttente bloque aussi le créneau
            if matches!(reservation.statut, StatutReservation::Confirmee | StatutReservation::EnAttente)
                && reservation.chevauche(&reservation_test)
            {
                return Err("Conflit de réservation".to_string());
            }
        }

        Ok(())
    } 

    pub fn verifier_capacite(&self, salle_id: u32, nombre_participants: u16) -> Result<(), String>{
        let salle = self.salles.get(&salle_id)
            .ok_or("Salle non trouvée")?;

        if !salle.peut_accueillir(nombre_participants){
            return Err(format!("La salle ne peut accueillir que {} personnes", salle.capacite))
        }

        Ok(())
    }

    pub fn verifier_equipements(
        &self,
        equipements_demandes: &[(u32, u16)],
    )-> Result<(), String>{
        for &(equipement_id, quantite) in equipements_demandes{
            let equipement = self.equipements.get(&equipement_id)
                .ok_or_else(|| format!("Equipement {} non trouvé", equipement_id))?;

            if !equipement.est_disponible(quantite){
                return Err(format!("Equipement {} non disponible en quantité suffisante", equipement.nom));
            }
        }

        Ok(())
    }

    pub fn generer_creneaux_disponibles(
        &self,
        salle_id: u32,
        date: chrono::NaiveDate,
        duree_minutes: i64
    )-> Vec<(NaiveDateTime, NaiveDateTime)>{
        let mut creneaux = Vec::new();
        let salle = match self.salles.get(&salle_id){
            Some(s) => s,
            None => return creneaux
        };

        let mut heure_courante = date.and_hms_opt(salle.heure_ouverture as u32, 0, 0).unwrap();
        let heure_fermeture = date.and_hms_opt(salle.heure_fermeture as u32, 0, 0).unwrap();
        let duree = Duration::minutes(duree_minutes);

        while heure_courante + duree <= heure_fermeture{
            let fin_creneau = heure_courante + duree;

            if self.verifier_disponibilite(salle_id, heure_courante, fin_creneau, None).is_ok(){
                creneaux.push((heure_courante, fin_creneau));
            }

            heure_courante += Duration::minutes(30);
        }

        creneaux
    }

    pub fn reservation_utilisateur(&self, utilisateur_id:u32)-> Vec<&Reservation>{
        self.reservations.values()
            .filter(|r| r.utilisateur_id == utilisateur_id)
            .collect()
    }

    pub fn reservations_salle(&self, salle_id: u32, date: chrono::NaiveDate) -> Vec<&Reservation>{
        self.reservations.values()
            .filter(|r| r.salle_id == salle_id && r.date_debut.date() == date)
            .filter(|r| matches!(r.statut, StatutReservation::Confirmee | StatutReservation::EnAttente))
            .collect() 
    }

    pub fn reservations_a_avenir(&self) -> Vec<&Reservation>{
        let maintenant = Local::now().naive_local();

        self.reservations.values()
            .filter(|r| r.date_debut > maintenant)
            .filter(|r| matches!(r.statut, StatutReservation::Confirmee | StatutReservation::EnAttente))
            .collect()
    }

    pub fn reservation_en_cours(&self) -> Vec<&Reservation>{
        self.reservations.values()
            .filter(|r| r.est_en_cours())
            .filter(|r| r.statut == StatutReservation::Confirmee)
            .collect()
    }
}