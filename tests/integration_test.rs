use reservation_salles::{
    Role, StatutReservation, SystemeReservation, TypeSalle
};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use tempfile::tempdir;


#[test]
fn test_reservation_complete(){
    let temp_dir = tempdir().unwrap();
    let mut systeme = creer_systeme_test(&temp_dir);

    let salle_id = systeme.ajouter_salle(
        "Salle Test".to_string(),
        10,
        TypeSalle::Reunion,
        "Test".to_string()
    );

    let user_id = systeme.ajouter_utilisateur(
        "Test User".to_string(),
        "test@test.com".to_string(),
        "test".to_string(),
        Some(Role::Administrateur),
    );

    let debut = NaiveDateTime::new(
        NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
        NaiveTime::from_hms_opt(10, 0, 0).unwrap()
    );

    let fin = NaiveDateTime::new(
        NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
        NaiveTime::from_hms_opt(11, 10, 0).unwrap()
    );

    let reservation_id = systeme.creer_reservation(
        salle_id,
        user_id,
        "Réunion test".to_string(),
        debut,
        fin,
        5
    ).unwrap();

    let binding = systeme.creer_gestionnaire_reservation();
    let reservation = binding
        .reservation_utilisateur(user_id);

    assert_eq!(reservation.len(), 1);
    assert_eq!(reservation[0].titre,"Réunion test");

    systeme.confirmer_reservation(reservation_id, user_id).unwrap();
    
    let binding = systeme.creer_gestionnaire_reservation();
    let reservation = binding
        .reservation_utilisateur(user_id);

    assert_eq!(reservation[0].statut, StatutReservation::Confirmee);
}

#[test]
fn test_conflit_reservation(){
    let temp_dir = tempdir().unwrap();
    let mut systeme = creer_systeme_test(&temp_dir);

    let salle_id = systeme.ajouter_salle("Salle".to_string(), 10, TypeSalle::Reunion, "Test".to_string());
    let user_id = systeme.ajouter_utilisateur("User".to_string(), "test@test.com".to_string(), "Test".to_string(), None);

    let debut = NaiveDateTime::new(
        NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
        NaiveTime::from_hms_opt(10, 0, 0).unwrap()
    );
    let fin = NaiveDateTime::new(
        NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
        NaiveTime::from_hms_opt(11, 0, 0).unwrap()
    );

    systeme.creer_reservation(salle_id, user_id, "test 1".to_string(), debut, fin, 5).unwrap();

    let result = systeme.creer_reservation(
        salle_id,
        user_id, 
        "Test 2".to_string(),
        debut + chrono::Duration::minutes(30),
        fin + chrono::Duration::minutes(30),
        5
    );

    assert!(result.is_err());
}

#[test]
fn test_planning_creneaux(){
    let temp_dir = tempdir().unwrap();
    let mut systeme = creer_systeme_test(&temp_dir);

    let salle_id = systeme.ajouter_salle("Salle".to_string(), 10, TypeSalle::Reunion, "Test".to_string());
    let date = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();
    let gestionnaire = systeme.creer_gestionnaire_reservation();
    let creneaux = gestionnaire.generer_creneaux_disponibles(salle_id, date, 60);

    assert!(!creneaux.is_empty());
    for (debut, fin) in &creneaux{
        assert_eq!((*fin - *debut).num_minutes(), 60)
    }
}

fn creer_systeme_test(temp_dir: &tempfile::TempDir) -> SystemeReservation{
    let data_dir = temp_dir.path().to_str().unwrap();
    unsafe { std::env::set_var("DATA_DIR_RESERVATIONS", data_dir) };
    SystemeReservation::new().unwrap()
}