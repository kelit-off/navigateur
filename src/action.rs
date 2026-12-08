pub enum Action {
    Aller(String),
    Deplacer,
    Reduire,
    Agrandir,
    Fermer,
}

impl Action {
    pub fn depuis_message(message: &str) -> Action {
        match message {
            "deplacer" => Action::Deplacer,
            "reduire" => Action::Reduire,
            "agrandir" => Action::Agrandir,
            "fermer" => Action::Fermer,
            url => Action::Aller(url.to_string()),
        }
    }
}