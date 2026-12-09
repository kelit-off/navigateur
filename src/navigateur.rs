use crate::action::Action;
use serde_json::json;
use tao::{
    event_loop::{ControlFlow, EventLoop, EventLoopProxy}, window::{Window, WindowBuilder},
};
use wry::{
    Rect, WebView, WebViewBuilder,
    dpi::{LogicalPosition, LogicalSize},
};

const BARRE: f64 = 40.0;

struct Onglet {
    id: u32,
    title: String,
    page: WebView,
}

pub struct Navigateur {
    barre: WebView,
    fenetre: Window,
    proxy: EventLoopProxy<Action>,
    onglets: Vec<Onglet>,
    actif: u32,
    prochain_id: u32,
}

impl Navigateur {
    pub fn new(boucle: &EventLoop<Action>) -> wry::Result<Self> {
        let proxy = boucle.create_proxy();
        let proxy_barre = proxy.clone();

        let fenetre = WindowBuilder::new()
            .with_title("Mon Navigateur")
            .with_decorations(false)
            .build(boucle)
            .unwrap();

        let (zone_barre, _) = zones(&fenetre);
        let barre = WebViewBuilder::new()
            .with_bounds(zone_barre)
            .with_devtools(true)
            .with_html(include_str!("barre.html"))
            .with_ipc_handler(move |requete| {
                println!("[barre] {}", requete.body());
                match Action::depuis_message(requete.body()) {
                    Some(action) => { let _ = proxy_barre.send_event(action); }
                    None => eprintln!("Message inconnu : {}", requete.body()),
                    // _ => None,
                }
            })
            .build_as_child(&fenetre)?;

        let mut navigateur = Self {
            fenetre, barre, proxy,
            onglets: Vec::new(),
            actif: 0,
            prochain_id: 1,
        };
        navigateur.nouvel_onglet()?;
        Ok(navigateur)
    }

    pub fn executer(&mut self, action: Action, controle: &mut ControlFlow) {
        
        let resultat = match action {
            Action::Aller(url) => self.aller(&url),
            Action::NouvelOnglet => self.nouvel_onglet(),
            Action::ChangerOnglet(id) => self.changer_onglet(id),
            Action::FermerOnglet(id) => self.fermer_onglet(id, controle),
            Action::TitreChange(id, titre) => self.titre_change(id, titre),
            Action::Pret => self.afficher_onglets(),
            Action::Deplacer => { let _ = self.fenetre.drag_window(); Ok(()) }
            Action::Reduire => { self.fenetre.set_minimized(true); Ok(()) }
            Action::Agrandir => {
                self.fenetre.set_maximized(!self.fenetre.is_maximized());
                Ok(())
            }
            Action::Fermer => { *controle = ControlFlow::Exit; Ok(()) }
        };
        if let Err(e) = resultat {
            eprintln!("Erreur : {e}");
        }
    }

    // ---------- Onglets ----------

    fn nouvel_onglet(&mut self) -> wry::Result<()> {
        let id = self.prochain_id;
        self.prochain_id += 1;

        // Chaque page prévient Rust quand son titre change
        let proxy = self.proxy.clone();
        let (_, zone_page) = zones(&self.fenetre);
        let page = WebViewBuilder::new()
            .with_bounds(zone_page)
            .with_html("<h1>Nouvel onglet</h1>")
            .with_document_title_changed_handler(move |titre| {
                let _ = proxy.send_event(Action::TitreChange(id, titre));
            })
            .build_as_child(&self.fenetre)?;

        self.onglets.push(Onglet { id, title: "Nouvel onglet".into(), page });
        self.changer_onglet(id)
    }

    fn changer_onglet(&mut self, id: u32) -> wry::Result<()> {
        for onglet in &self.onglets {
            onglet.page.set_visible(onglet.id == id)?;
        }
        self.actif = id;
        self.afficher_onglets()
    }

    fn fermer_onglet(&mut self, id: u32, controle: &mut ControlFlow) -> wry::Result<()> {
        // Retirer l'onglet de la liste détruit sa WebView
        self.onglets.retain(|o| o.id != id);

        if self.onglets.is_empty() {
            *controle = ControlFlow::Exit; // comme Chrome : dernier onglet = fermeture
            return Ok(());
        }
        if self.actif == id {
            let dernier = self.onglets.last().unwrap().id;
            return self.changer_onglet(dernier);
        }
        self.afficher_onglets()
    }

    fn titre_change(&mut self, id: u32, titre: String) -> wry::Result<()> {
        if let Some(onglet) = self.onglets.iter_mut().find(|o| o.id == id) {
            onglet.title = titre;
        }
        self.afficher_onglets()
    }

    fn afficher_onglets(&self) -> wry::Result<()> {
        let liste: Vec<_> = self.onglets.iter()
            .map(|o| json!({ "id": o.id, "titre": o.title }))
            .collect();
        let donnees = json!({ "onglets": liste, "actif": self.actif });
        self.barre.evaluate_script(&format!("afficherOnglets({donnees})"))
    }

    // ---------- Page ----------

    fn onglet_actif(&self) -> Option<&Onglet> {
        self.onglets.iter().find(|o| o.id == self.actif)
    }

    fn aller(&self, texte: &str) -> wry::Result<()> {
        let texte = texte.trim();
        let url = if texte.contains("://") {
            texte.to_string()
        } else {
            format!("https://{texte}")
        };
        match self.onglet_actif() {
            Some(onglet) => onglet.page.load_url(&url),
            None => Ok(()),
        }
    }

    pub fn redimensionner(&self) {
        let (zone_barre, zone_page) = zones(&self.fenetre);
        let _ = self.barre.set_bounds(zone_barre);
        for onglet in &self.onglets {
            let _ = onglet.page.set_bounds(zone_page);
        }
    }
}

fn zones(fenetre: &Window) -> (Rect, Rect) {
    let t = fenetre.inner_size().to_logical::<f64>(fenetre.scale_factor());
    let zone = |y: f64, hauteur: f64| Rect {
        position: LogicalPosition::new(0.0, y).into(),
        size: LogicalSize::new(t.width, hauteur).into(),
    };
    (zone(0.0, BARRE), zone(BARRE, (t.height - BARRE).max(0.0)))
}