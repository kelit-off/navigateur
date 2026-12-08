use crate::action::Action;
use tao::{
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};
use wry::{
    Rect, WebView, WebViewBuilder,
    dpi::{LogicalPosition, LogicalSize},
};

const BARRE: f64 = 40.0;

pub struct Navigateur {
    barre: WebView,
    page: WebView,
    fenetre: Window,
}

impl Navigateur {
    pub fn new(boucle: &EventLoop<Action>) -> wry::Result<Self> {
        let proxy = boucle.create_proxy();

        let fenetre = WindowBuilder::new()
            .with_title("Mon Navigateur")
            .with_decorations(false)
            .build(boucle)
            .unwrap();

        let (zone_barre, zone_page) = zones(&fenetre);

        let barre = WebViewBuilder::new()
            .with_bounds(zone_barre)
            .with_html(include_str!("barre.html"))
            .with_ipc_handler(move |requete| {
                let _ = proxy.send_event(Action::depuis_message(requete.body()));
            })
            .build_as_child(&fenetre)?;

        let page = WebViewBuilder::new()
            .with_bounds(zone_page)
            .with_html("<h1>Accueil</h1>")
            .build_as_child(&fenetre)?;

        Ok(Self { barre, page, fenetre })
    }

    pub fn executer(&mut self, action: Action, controle: &mut ControlFlow) {
        match action {
            Action::Aller(url) => self.aller(&url),
            Action::Deplacer => { let _ = self.fenetre.drag_window(); }
            Action::Reduire => self.fenetre.set_minimized(true),
            Action::Agrandir => self.fenetre.set_maximized(!self.fenetre.is_maximized()),
            Action::Fermer => *controle = ControlFlow::Exit,
        }
    }

    pub fn redimensionner(&self) {
        let (zone_barre, zone_page) = zones(&self.fenetre);
        let _ = self.barre.set_bounds(zone_barre);
        let _ = self.page.set_bounds(zone_page);
    }

    fn aller(&self, url: &str) {
        if let Err(e) = self.page.load_url(url) {
            eprintln!("Impossible d'ouvrir {url} : {e}");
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