mod action;
mod navigateur;

use action::Action;
use navigateur::Navigateur;
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
};

fn main() -> wry::Result<()> {
    let boucle = EventLoopBuilder::<Action>::with_user_event().build();
    let mut navigateur = Navigateur::new(&boucle)?;

    boucle.run(move |evenement, _, controle| {
        *controle = ControlFlow::Wait;

        match evenement {
            Event::UserEvent(action) => navigateur.executer(action, controle),
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => navigateur.redimensionner(),
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                navigateur.executer(Action::Fermer, controle)
            }
            _ => {}
        }
    });
}