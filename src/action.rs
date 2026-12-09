pub enum Action {
    Aller(String),
    NouvelOnglet,
    ChangerOnglet(u32),
    FermerOnglet(u32),
    TitreChange(u32, String),
    Pret,

    // Action logiciel
    Deplacer,
    Reduire,
    Agrandir,
    Fermer,
}

impl Action {
    pub fn depuis_message(message: &str) -> Option<Action> {
        let (nom, valeur) = message.split_once(':').unwrap_or((message, ""));
        match nom {
            // Onglet
            "aller" => Some(Action::Aller(valeur.to_string())),
            "nouvel_onglet" => Some(Action::NouvelOnglet),
            "changer" => valeur.parse().ok().map(Action::ChangerOnglet),
            "fermer_onglet" => valeur.parse().ok().map(Action::FermerOnglet),

            // Action logiciel
            "deplacer" => Some(Action::Deplacer),
            "reduire" => Some(Action::Reduire),
            "agrandir" => Some(Action::Agrandir),
            "fermer" => Some(Action::Fermer),
            _ => None
        }
    }
}