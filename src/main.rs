use reservation_salles::{
    SystemeReservation,
    TypeSalle,
    Role,
    StatutReservation,
    Salle,
    Utilisateur,
    Reservation
};

use chrono::{Local, NaiveDate, NaiveDateTime, NaiveTime};
use std::io;

static mut UTILISATEUR_CONNECTE: Option<u32> = None;

fn main() -> Result<(), String>{
    let mut systeme = SystemeReservation::new()?;
    println!("Système de réservation chargé");

    charger_donnees_demo(&mut systeme);
    
    if !se_connecter(&mut systeme)?{
        println!("X connecxion échouée");
        return Ok(());
    }

    let result = run(&mut systeme);

    systeme.sauvgarder()?;
    println!("Données sauvgardées");

    result
}

fn se_connecter(systeme: &mut SystemeReservation) -> Result<bool, String>{
    println!("\n Connexion");

    loop{
        println!("1. Se connecter");
        println!("2. créer un compe");
        println!("3. Quitter");

        let choix = lire_input("Votre choix: ");
        
        match choix.trim(){
            "1" => {
                let email = lire_input("Email : ");
                if let Some(utilisateur) = systeme.obtenir_utilisateurs().iter().find(|u| u.email == email){
                    unsafe{UTILISATEUR_CONNECTE = Some(utilisateur.id);}
                    println!("connecté en tant que {}", utilisateur.nom);
                    return Ok(true);
                }else{
                    println!("X Utilisateur non trouvé");
                }
            }
            "2" => {
                let nom = lire_input("Nom : ");
                let email = lire_input("Email : ");
                let departement = lire_input("Département : ");

                let id = systeme.ajouter_utilisateur(nom.clone(), email, departement, None);
                unsafe {UTILISATEUR_CONNECTE = Some(id);}
                println!("compte créé et connecté en tant que {}", nom);
                return Ok(true);
            }
            "3" => return Ok(false),
            _ => println!("X choic invalide ! ")
        }
    }
}

fn get_utilisateur_connecte() -> Option<u32>{
    unsafe {UTILISATEUR_CONNECTE}
}

fn run(systeme: &mut SystemeReservation) -> Result<(), String>{
    loop{
        afficher_menu_principal();

        let choix = lire_input("Votre choix : ");

        match choix.trim(){
            "1" => gerer_salles(systeme)?,
            "2" => gerer_utilisateurs(systeme)?,
            "3" => gerer_reservations(systeme)?,
            "4" => gerer_equipements(systeme)?,
            "5" => afficher_planning(systeme)?,
            "6" => afficher_statistiques(systeme),
            "7" => {
                systeme.sauvgarder()?;
                println!("Données sauvgardées");
            }
            "?" => {
                println!("Au revoire!");
                break;
            }
            _ => println!("X choix invalide !"),
        }
    }
    Ok(())
}

fn afficher_menu_principal(){
    println!("\nSystème de réservation de salles");
    println!("1. gérer les salles");
    println!("2. gérer les utilisateurs");
    println!("3. gérer les réservations");
    println!("4. gérer les équipements");
    println!("5. planning");
    println!("6. Statistiques");
    println!("7. Sauvgarder");
    println!("8. Quitter");
    println!("{}", "=".repeat(40));
}

fn charger_donnees_demo(systeme: &mut SystemeReservation){
    let salle1 = systeme.ajouter_salle("Salle A".to_string(), 10, TypeSalle::Reunion, "Etage 1".to_string());
    let salle2 = systeme.ajouter_salle("Salle B".to_string(), 20, TypeSalle::Conference, "Etage 2".to_string());
    let salle3 = systeme.ajouter_salle("Salle C".to_string(), 8, TypeSalle::Bureau, "Etage 1".to_string());

    let user1 = systeme.ajouter_utilisateur("Aliice Dupont".to_string(), "alice@gmail.com".to_string(), "IT".to_string(), None);
    let user2 = systeme.ajouter_utilisateur("Bob Martin".to_string(), "bob@gmail.com".to_string(), "Marketing".to_string(), None);

    let aujourdhui = Local::now().date_naive();
    let demain = aujourdhui + chrono::Duration::days(1);

    let _ = systeme.creer_reservation(
        salle1, 
        user1, 
        "Réunion équipe".to_string(),
        demain.and_hms_opt(9, 0, 0).unwrap(),
        demain.and_hms_opt(10,30,0).unwrap(),
        5
    );

    let _ = systeme.creer_reservation(
        salle2, 
        user2, 
        "Présentation client".to_string(),
        demain.and_hms_opt(14, 0, 0).unwrap(),
        demain.and_hms_opt(16,30,0).unwrap(),
        15
    );

}

fn afficher_planning(systeme: &SystemeReservation) -> Result<(), String>{
    println!("\nPlanning des salles");

    let salles = systeme.obtenir_salles();
    let date_str = lire_input("Date (YYYY-MM-DD, vide pour aujourd'hui): ");
    let date = if date_str.is_empty(){
        Local::now().date_naive()
    }else{
        NaiveDate::parse_from_str(&date_str, "%Y-%m-%d")
            .map_err(|_| "format de date invalide".to_string())?
    };

    for salle in salles {
        println!("\n{}(Capacité: {})", salle.nom, salle.capacite);
        println!("{}", "-".repeat(50));

        let binding = systeme.creer_gestionnaire_reservation();
        let reservations = binding.reservations_salle(salle.id, date);

        if reservations.is_empty(){
            println!("Aucune réservation aujourd'hui");
        }else{
            for reservation in reservations{
                let statut = match reservation.statut{
                    StatutReservation::Confirmee => "Confirmée",
                    StatutReservation::EnAttente => "En attente",
                    StatutReservation::Annulee => "Annulée",
                    StatutReservation::Terminee => "Terminée"
                };

                println!("{} {} - {} ({} participants)",
                    statut,
                    reservation.date_debut.format("%H:%M"),
                    reservation.titre,
                    reservation.nombre_participants
                );
            }
        }

        let taux_occupation = systeme.taux_occupation(salle.id, date);
        println!("Taux d'occupation : {:.1}%", taux_occupation);
    }

    Ok(())
}

fn afficher_statistiques(systeme:&SystemeReservation){
    println!("\nstatistiques");

    let (nb_salles, nb_uilisateurs, nb_reservations, _) = systeme.statistiques();
    let gestionnaire = systeme.creer_gestionnaire_reservation();

    println!("Salles : {}", nb_salles);
    println!("Utilisateurs : {}", nb_uilisateurs);
    println!("Réservations totales : {}", nb_reservations);

    let reservations_a_venir = gestionnaire.reservations_a_avenir();
    let reservation_en_cours = gestionnaire.reservation_en_cours();

    println!("Résevation à venit : {}", reservations_a_venir.len());
    println!("Réservation en cours : {}", reservation_en_cours.len());

    let aujourdhui = Local::now().date_naive();
    println!("\nTaux d'occupation aujourd'hui:");

    for salle in systeme.obtenir_salles(){
        let taux = systeme.taux_occupation(salle.id, aujourdhui);
        println!("{}: {:.1}%", salle.nom, taux);
    }
}

fn lire_input(prompt: &str) -> String{
    print!("{}", prompt);
    io::Write::flush(&mut io::stdout()).unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn lire_input_u32(prompt:&str) ->Result<u32, String>{
    let input = lire_input(prompt);
    input.parse().map_err(|_| "Nombre invalide".to_string())
}

fn lire_input_date(prompt: &str) -> Result<NaiveDate, String>{
    let input = lire_input(prompt);
    if input.is_empty(){
        return Ok(Local::now().date_naive());
    }

    NaiveDate::parse_from_str(&input, "%Y-%m-%d")
        .map_err(|_| "Forma de date invalide. utilisez YYY-MM-DD".to_string())
}

fn lire_input_datetime(prompt: &str) -> Result<NaiveDate, String>{
    let input = lire_input(prompt);
    NaiveDate::parse_from_str(&input, "%Y-%m-%d %H:%M")
        .map_err(|_| "Format de date/here invalide. utilisez YYY-MM-DD HH:MM".to_string()) 
}

fn gerer_salles(systeme: &mut SystemeReservation) -> Result<(), String>{
    loop{
        println!("\nGestion des salles");
        println!("1. Lister les salles");
        println!("2. Ajouter une salle");
        println!("3. voir les détails d'une salle");
        println!("4. Rechercher des salles disponibes");
        println!("5. Retour au menu principal");

        let choix = lire_input("Votre choix : ");

        match choix.trim(){
            "1" => lister_salles(systeme),
            "2" => ajouter_salle(systeme),
            "3" => voir_details_salle(systeme)?,
            "4" => rechercher_salles_disponibles(&systeme),
            "5" => break,
            _ => println!("X choix invalide!")
        }
    }

    Ok(())
}

fn lister_salles(systeme: &SystemeReservation){
    println!("\nListe des salles");

    let salles = systeme.obtenir_salles();
    if salles.is_empty(){
        println!("Aucune salle disponible");
        return;
    }

    for salle in salles{
        let etat = match salle.etat{
            reservation_salles::EtatSalle::Disponible => "Disponible",
            reservation_salles::EtatSalle::Maintenance => "Maintenance",
            reservation_salles::EtatSalle::Occupee => "Occuppée"
        };

        let type_salle = match salle.type_salle{
            TypeSalle::Reunion => "Réunion",
            TypeSalle::Conference => "Conférence",
            TypeSalle::Formation => "Formation",
            TypeSalle::Bureau => "Bureau"
        };

        println!("{} {} ({}) - Capacité : {} - {}",
            etat,
            salle.nom,
            type_salle,
            salle.capacite,
            salle.localisation
        );
    }
}

fn ajouter_salle(systeme: &mut SystemeReservation){
    println!("\nAjouter une salle");
    let nom = lire_input("Nom de la salle : ");
    if nom.is_empty(){
        println!("le nom ne peut pas etre vide!");
        return;
    }

    let capacite_str = lire_input("Capacité : ");
    let capacite: u16 = match capacite_str.parse(){
        Ok(c) if c > 0 => c,
        _ => {
            println!("X Capacité invalide !");
            return;
        }
    };

    println!("Type de salle : ");
    println!("1. Réunion");
    println!("2. Conférence");
    println!("3. Formation");
    println!("4. Bueau");

    let type_choix = lire_input("choix (1-4) : ");
    let type_salle = match type_choix.trim(){
        "1" => TypeSalle::Reunion,
        "2" => TypeSalle::Conference,
        "3" => TypeSalle::Formation,
        "4" => TypeSalle::Bureau,
        _ => {
            println!("X  choix introuvable !");
            return;
        }
    };

    let localisation = lire_input("Localisation: ");

    let id = systeme.ajouter_salle(nom, capacite, type_salle, localisation);
    println!("salle ajoutée aved l'ID  {}", id)
}

fn voir_details_salle(systeme: &SystemeReservation) -> Result<(), String>{
    println!("\nDétails d'une salle");
    let id = lire_input_u32("ID de la salle : ")?;

    let salle = match systeme.obtenir_salle(id){
        Some(s) => s,
        None => {
            println!("X Salle non trouvée ! ");
            return Ok(());
        }
    };

    println!("\nSalle : {}", salle.nom);
    println!("ID : {}", salle.id);
    println!("capacité: {}", salle.capacite);
    println!("Type: {}", match salle.type_salle{
        TypeSalle::Reunion => "Réunion",
        TypeSalle::Conference => "Conférence",
        TypeSalle::Formation => "Formation",
        TypeSalle::Bureau => "Bureau"
    });

    println!("Etat : {}", match salle.etat{
        reservation_salles::EtatSalle::Disponible => "Disponible",
        reservation_salles::EtatSalle::Maintenance => "Maintenance",
        reservation_salles::EtatSalle::Occupee => "Occupée"
    });
    println!("Localisation : {}", salle.localisation);
    println!("Horaire : {}h - {}h", salle.heure_ouverture, salle.heure_fermeture);

    if let Some(desc) = &salle.desctription {
        println!("Description : {}", desc);
    };

    let aujourdhui = chrono::Local::now().date_naive();
    let binding = systeme.creer_gestionnaire_reservation();
    let reservations = binding
        .reservations_salle(id, aujourdhui);

    println!("\nRésevation aujourd'hui : ");
    if reservations.is_empty(){
        println!("Aucune réservation");
    }else{
        for reservation in reservations{
            let statut = match reservation.statut{
                StatutReservation::Confirmee => "Confirmée",
                StatutReservation::EnAttente => "En attete",
                _ => "X",
            };

            println!("{} {} - {} ({} participants)",
                statut,
                reservation.date_debut.format("%H:%M"),
                reservation.titre,
                reservation.nombre_participants
            );
        }
    }

    Ok(())
}

fn rechercher_salles_disponibles(systeme: &SystemeReservation){
    println!("Rechercher des salles");

    let capacite_str = lire_input("Capacité minimale (vide pour aucune) : ");
    let capacite_min: u16 = capacite_str.parse().unwrap_or(1);

    println!("Type de salle (optinnel) : ");
    println!("1. Réunion");
    println!("2. Conférence");
    println!("3. Formation");
    println!("4. Bueau");
    println!("5. Tous types");

    let type_choix = lire_input("choix (1-5):");
    let type_salle = match type_choix.trim(){
        "1" => Some(TypeSalle::Reunion),
        "2" => Some(TypeSalle::Conference),
        "3" => Some(TypeSalle::Formation),
        "4" => Some(TypeSalle::Bureau),
        _ => None,
    };

    let salles_disponibles = systeme.salles_disponibles(capacite_min, type_salle);

    println!("\n Salles Disponibles : ");
    if salles_disponibles.is_empty(){
        println!("Aucune salle correspondant aux critères");
    }else{
        for salle in salles_disponibles{
            println!("* {} (Capacité : {}, {})", salle.nom, salle.capacite, salle.localisation);
        }
    }
}

fn gerer_utilisateurs(systeme: &mut SystemeReservation) -> Result<(), String>{
    loop{
        println!("\nGestion des utilisateurs");
        println!("1. Lister les utilisateurs");
        println!("2. Ajouter un utilisateur");
        println!("3. voir les détails d'une utilisateur");
        println!("4. Retour au menu principal");

        let choix = lire_input("Votre choix : ");

        match choix.trim(){
            "1" => lister_utilisateurs(systeme),
            "2" => ajouter_utilisateur(systeme),
            "3" => lister_mes_reservations(systeme)?,
            "4" => break,
            _ => println!("X choix invalide!")
        }
    }

    Ok(())
}

fn lister_utilisateurs(systeme: &SystemeReservation){
    println!("\nListe des utilisateurs");

    let utilisateurs = systeme.obtenir_utilisateurs();

    if utilisateurs.is_empty(){
        println!("Aucun utilisateur");
        return;
    }

    for utilisateur in utilisateurs{
        let role = match utilisateur.role{
            Role::Utilisateur => "Utilisateur",
            Role::Gestionnaire => "Gestionnaire",
            Role::Administrateur => "Administrateur"
        };

        let statut = if utilisateur.actif{"Actif"}else{"Inactif"};

        println!("{} {} ({}) - {} - {} réactivations", statut, utilisateur.nom, utilisateur.email, role, utilisateur.reservations_actives);
    }
}

fn ajouter_utilisateur(systeme: &SystemeReservation){

}

fn voir_details_utilisateur(systeme: &SystemeReservation) -> Result<(), String>{
    println!("\ndétails d'un utilisateur");
    let id = lire_input_u32("Id de l'utilisateur : ")?;

    let utilisateur = match systeme.obtenir_utilisateur(id){
        Some(u) => u,
        None => {
            println!("X utilisateur non trouvé");
            return Ok(());
        }
    };

    println!("\nUtilisateurs: {}", utilisateur.nom);
    println!("ID : {}", utilisateur.id);
    println!("Email : {}", utilisateur.email);
    println!("Département : {}", utilisateur.departement);
    println!("Role : {}", match utilisateur.role{
        Role::Administrateur => "Administrateur",
        Role::Gestionnaire => "Gestionnaire",
        Role::Utilisateur => "Utilisateur"
    });
    println!("Statut : {}", if utilisateur.actif{"Actif"}else{"Inactif"});
    println!("Réservations actives : {}", utilisateur.reservations_actives);
    println!("Membre depuis : {}", utilisateur.date_creation.format("%Y-%m-%d"));

    if let Some(tel) = &utilisateur.telephone{
        println!("Téléphone : {}", tel);
    }

    Ok(())
}

fn lister_mes_reservations(systeme: &SystemeReservation) -> Result<(), String>{
    let user_id = match get_utilisateur_connecte(){
        Some(id) => id,
        None => {
            println!("X Acun utilisateur connecté!");
            return Ok(());
        }
    };

    let binding = systeme.creer_gestionnaire_reservation();
    let reservations = binding
        .reservation_utilisateur(user_id);

    println!("\nMes réservations");

    if reservations.is_empty(){
        println!("Aucune réservation");
        return Ok(())
    }

    let reservations_triees: Vec<_> = {
        let mut res: Vec<_> = reservations.into_iter().collect();
        res.sort_by_key(|r| r.date_debut);
        res
    };

    for reservation in reservations_triees{
        let statut = match reservation.statut{
            StatutReservation::Confirmee => "Confirmée",
            StatutReservation::EnAttente => "En Attente",
            StatutReservation::Terminee => "Terminée",
            StatutReservation::Annulee => "Annulée"
        };

        let salle = systeme.obtenir_salle(reservation.salle_id)
            .map(|s| s.nom.clone())
            .unwrap_or_else(|| "Inconnue".to_string());
        println!("\n{} #{}", statut, reservation.id);
        println!("Salle : {}", salle);
        println!("Titre : {}", reservation.titre);
        println!("Date : {}", reservation.date_debut.format("%Y-%m-%d %H:%M"));
        println!("participants : {}", reservation.nombre_participants);
        if let Some(desc) = &reservation.description{
            println!("Déscription : {}", desc);
        }
    }

    Ok(())
}

fn gerer_reservations(systeme: &mut SystemeReservation) -> Result<(), String>{
    loop{
        println!("\nGestion des réservations");
        println!("1. créer une réservation");
        println!("2. Lister les réservations");
        println!("3. Confirmer une réservation");
        println!("4. Annuler une réservation");
        println!("5. Voir les créneaux disponibles");
        println!("6. Retour au menu principal");


        let choix = lire_input("Votre choix : ");

        match choix.trim(){
            "1" => creer_reservation(systeme)?,
            "2" => lister_mes_reservations(systeme)?,
            "3" => confirmer_reservation(systeme)?,
            "4" => annuler_reservation(systeme)?,
            "5" =>voir_creneaux_disponibles(systeme)?,
            "6" => break,
            _ => println!("X choix invalide!")
        }
    }

    Ok(())
}

fn creer_reservation(systeme: &mut SystemeReservation) -> Result<(), String>{
    let user_id = match get_utilisateur_connecte(){
        Some(id) => id,
        None => {
            println!("X Aucun utilisateur connecté !");
            return Ok(());
        }
    };
    println!("\n créer une réservation");
    let salles = systeme.obtenir_salles();
    println!("Salles disponibles : ");
    for salle in &salles{
        if salle.etat == reservation_salles::EtatSalle::Disponible{
            println!("{} - {} (Capacité : {})", salle.id, salle.nom, salle.capacite);
        }
    }

    let salle_id = lire_input_u32("ID de la salle : ")?;
    let titre = lire_input("Titre de pa réservation: ");
    if titre.is_empty(){
        println!("X le titre ne peur pas être vide");
        return Ok(());
    }

    let date_str = lire_input("Date (YYYY-MM-DD): ");
    let heure_debut_str = lire_input("Heure de début (HH:MM) : ");
    let heure_fin_str = lire_input("Heure de fin (HH:MM) : ");
    let participants_str = lire_input("Nombre de participants : ");
    let date = NaiveDate::parse_from_str(&date_str, "%Y-%m-%d")
        .map_err(|_| "Format de date invalide".to_string())?;
    let debut = NaiveTime::parse_from_str(&heure_debut_str, "%H:%M")
        .map_err(|_| "Format d'heure invalide".to_string())?;
    let fin = NaiveTime::parse_from_str(&heure_fin_str, "%H:%M")
        .map_err(|_| "Format d'heure invalide".to_string())?;
    let participants: u16 = participants_str.parse()
        .map_err(|_| "Nombre de participants invalide".to_string())?;
    let date_debut = NaiveDateTime::new(date, debut);
    let date_fin = NaiveDateTime::new(date, fin);

    match systeme.creer_reservation(salle_id, user_id, titre, date_debut, date_fin, participants){
        Ok(reservation_id) => {
            println!("Réservation créée avec l'id {}", reservation_id);
            let notification_service = systeme.creer_service_notificaion();
            if let Some(utilisateur) = systeme.obtenir_utilisateur(user_id) {
                if let Some(reservation) = systeme.obtenir_reservation(reservation_id){
                    let message = notification_service.envoyer_conformation(reservation, utilisateur);
                    println!("{}", message);
                }
            }
        }
        Err(e) => println!("X Erreur : {}", e),
    }

    Ok(())
}

fn confirmer_reservation(systeme: &mut SystemeReservation) -> Result<(), String>{
    let user_id = match get_utilisateur_connecte(){
        Some(id) => id,
        None => {
            println!("X Aucun utilisateur connté!");
            return Ok(())
        }
    };

    println!("\nconfirmer une réservation");
    let reservation_id = lire_input_u32("ID de la réservation à confirmer : ")?;
    match systeme.confirmer_reservation(reservation_id, user_id){
        Ok(()) => println!("Réservation confirmée"),
        Err(e) => println!("X Erreur : {}", e)
    }

    Ok(())
}

fn annuler_reservation(systeme: &mut SystemeReservation) -> Result<(), String>{
    let user_id = match get_utilisateur_connecte(){
        Some(id) => id,
        None => {
            println!("X Aucun utilisateur connecté!");
            return Ok(());
        } 
    };

    println!("\nX Annumer une réservation");

    let reservation_id = lire_input_u32("ID de la réservation à annuler : ")?;
    let raison = lire_input("Raison d'annulation : ");
    match systeme.annuler_reservation(reservation_id, user_id, raison){
        Ok(()) => println!("Réservation annulée"),
        Err(e) => println!("X Erreur : {}", e),
    }

    Ok(())
}

fn voir_creneaux_disponibles(systeme: &mut SystemeReservation) -> Result<(), String>{
    println!("\nCréneax disponibles");
    let salle_id = lire_input_u32("Id de la salle : ")?;
    let date_str = lire_input("Date (YYYY-MM-DD, vide pour aujourd'hui) : ");
    let duree_str = lire_input("Durée en minuts (vide pour 60): ");
    let date = if date_str.is_empty(){
        Local::now().date_naive()
    }else{
        NaiveDate::parse_from_str(&date_str, "%Y-%m-%d")
            .map_err(|_| "Format de date invalide".to_string())?
    };

    let duree: i64 = duree_str.parse().unwrap_or(60);
    let gestionnaire = systeme.creer_gestionnaire_reservation();
    let creneaux = gestionnaire.generer_creneaux_disponibles(salle_id, date, duree);
    println!("\nCréneaux disponibles le {} ({} minutes)", date, duree);

    if creneaux.is_empty(){
        println!("Aucun créneau disponible");
    }else{
        for(debut, fin) in creneaux{
            println!("* {} - {}", debut.format("%H:%M"), fin.format("%H:%M"));
        }
    }

    Ok(())
}

fn gerer_equipements(systeme: &mut SystemeReservation) -> Result<(), String>{
    println!("\nGestion des équipenets");
    println!("Cette conctionnalité sera implémentée dans une version future");
    println!("Gestion des projecteurs, tableaus, blancs, systèmes audio, etc");
    Ok(())
}


