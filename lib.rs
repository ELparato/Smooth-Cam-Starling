//! SmoothCam: liga a câmera cinematográfica do jogo (movimento com inércia).
//! Baseado no projeto SuperCam, de Zekrenlight (MIT).

use mod_api::{CalculatePlayerTurnEvent, ClientHost, Hooks};

#[derive(Default)]
struct SmoothCam;

#[mod_api::sunrise_mod]
impl Hooks for SmoothCam {
    fn calculate_player_turn(&self, _host: &dyn ClientHost, event: &mut CalculatePlayerTurnEvent) {
        event.cinematic_camera_enabled = true;
    }
}
