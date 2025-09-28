use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::models::{Salle, Utilisateur, Reservation, Equipement};

#[derive(Serialize, Deserialize)]
struct DonneesReservation{
    salles: HashMap<u32, Salle>,
    utilisateurs: HashMap<u32, Utilisateur>,
    reservations: HashMap<u32, Reservation>,
    equipements:  HashMap<u32, Equipement>,
    prochain_id_utilisateur: u32,
    prochain_id_salle: u32,
    prochain_id_reservation: u32,
    prochain_id_equipement: u32
}

pub struct Database{
    dossier: String
}

impl Database{
    pub fn new(dossier: &str) -> Result<Self, String>{
        if !Path::new(dossier).exists(){
            fs::create_dir_all(dossier)
                .map_err(|e| format!("Erreur création dossier : {}", e))?;
        }

        Ok(Database{
            dossier: dossier.to_string()
        })
    }

    pub fn charger_donnees(&self) -> Result<(
        HashMap<u32, Salle>,
        HashMap<u32, Utilisateur>,
        HashMap<u32, Reservation>,
        HashMap<u32, Equipement>,
        (u32, u32, u32, u32),
    ), String>{
        let chemin = format!("{}/reservations_data.json", self.dossier);

        if !Path::new(&chemin).exists(){
            return Ok((
                HashMap::new(),
                HashMap::new(),
                HashMap::new(),
                HashMap::new(),
                (1, 1, 1, 1)
            ));
        }

        let contenu = fs::read_to_string(&chemin)
            .map_err(|e| format!("Erreur lecture fichier : {}", e))?;

        let donnees: DonneesReservation = serde_json::from_str(&contenu)
            .map_err(|e| format!("Erreur parsing JSON: {}", e))?;

        Ok((
            donnees.salles,
            donnees.utilisateurs,
            donnees.reservations,
            donnees.equipements,
            (
                donnees.prochain_id_salle,
                donnees.prochain_id_utilisateur,
                donnees.prochain_id_reservation,
                donnees.prochain_id_equipement
            )
        ))
    }

    pub fn sauvgarder_donnees(
        &self,
        salles: &HashMap<u32, Salle>,
        utilisateurs: &HashMap<u32, Utilisateur>,
        reservations: &HashMap<u32, Reservation>,
        equipements: &HashMap<u32, Equipement>,
        prochains_ids: (u32, u32, u32, u32),
    )-> Result<(), String>{
        let donnees = DonneesReservation{
            salles: salles.clone(),
            utilisateurs: utilisateurs.clone(),
            reservations: reservations.clone(),
            equipements: equipements.clone(),
            prochain_id_salle: prochains_ids.0,
            prochain_id_utilisateur: prochains_ids.1,
            prochain_id_reservation: prochains_ids.2,
            prochain_id_equipement: prochains_ids.3
        };

        let contenu = serde_json::to_string_pretty(&donnees)
            .map_err(|e| format!("Ereur sérialisation JSON: {}", e))?;

        let chemin = format!("{}/reservations_data.json", self.dossier);
        fs::write(&chemin, contenu)
            .map_err(|e| format!("Ereur écriture fichier : {}", e))?;

        self. sauvgarder_backup()?;

        Ok(())
    }

    fn sauvgarder_backup(&self) -> Result<(), String>{
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let chemin_backup = format!("{}/backup_reservations_{}.json", self.dossier, timestamp);
        let chemin_principal = format!("{}/reservations_data.json", self.dossier);
        if Path::new(&chemin_principal).exists(){
            fs::copy(&chemin_principal, &chemin_backup)
                .map_err(|e| format!("Erreur création backup : {}", e))?;
        }

        Ok(())
    }

    pub fn restaurer_backup(&self, timestamp: &str) -> Result<(), String>{
        let chemin_backup = format!("{}/backup_reservations_{}.json", self.dossier, timestamp);
        let chemin_princial = format!("{}/reservatios_data.json", self.dossier);

        if !Path::new(&chemin_backup).exists(){
            return Err("Backup non trouvé".to_string());
        }

        fs::copy(&chemin_backup, &chemin_princial)
            .map_err(|e| format!("Erreur retauration: {}", e))?;

        Ok(())
    } 

    pub fn lister_backups(&self) -> Result<Vec<String>, String>{
        let mut backups = Vec::new();

        let entries = fs::read_dir(&self.dossier)
            .map_err(|e| format!("Erreur lecture dossir: {}", e))?;

        for entry in entries{
            let entry = entry.map_err(|e| format!("Erreur entrée : {}", e))?;
            let file_name = entry.file_name();
            let file_name_str = file_name.to_string_lossy();

            if file_name_str.starts_with("backup_reservations_") && file_name_str.ends_with(".json"){
                if let Some(timestamp) = file_name_str.strip_prefix("backup_eservation_").and_then(|s| s.strip_suffix(".json")){
                    backups.push(timestamp.to_string());
                }
            }
        }

        backups.sort();
        backups.reverse();
        Ok(backups)
    }
}