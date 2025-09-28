use crate::models::{Reservation, Utilisateur};
use chrono::{Local, Duration};

pub struct NotificationService;

impl NotificationService{
    pub fn new() -> Self{
        NotificationService
    }

    pub fn envoyer_conformation(&self, reservation: &Reservation, utilisateur: &Utilisateur) -> String{
        format!(
            "Confirmation de réservation #{} pour {}\nsalle: {}, De {} à {}",
            reservation.id,
            reservation.titre,
            reservation.salle_id,
            reservation.date_debut.format("%Y-%m-%d %H:%M"),
            reservation.date_fin.format("%Y-%m-%d %H:%M")
        )
    }

    pub fn envoyer_rappel(&self, reservation: &Reservation, utilisateur: &Utilisateur) -> String{
        format!(
            "Rappel : Réservation #{} demain à {} pour {}",
            reservation.id,
            reservation.date_debut.format("%H:%M"),
            reservation.titre
        )
    }

    pub fn envoyer_annulation(&self, reservation: &Reservation, utilisateur: &Utilisateur, raison: &str) -> String{
        format!(
            "Annulation réservation #{}: {}",
            reservation.id,
            raison
        )
    }

    pub fn eservation_a_rappeler<'a>(&self, reservations: Vec<&'a Reservation>) -> Vec<&'a Reservation>{
        let maintenant = Local::now();
        let demain = maintenant + Duration::days(1);

        reservations.into_iter()
            .filter(|r| {
                let date_raservation = r.date_debut.date();
                let date_demain = demain.date_naive();
                date_raservation == date_demain
            })
            .collect()
    }
}