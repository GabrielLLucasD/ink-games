//! Ponto único de registro dos jogos.
//! Incluir um jogo novo: adicionar o crate nas dependências e uma linha aqui.
//! O núcleo (`party-core`) não recebe ramificações específicas de jogo.

#[cfg(feature = "ssr")]
use party_core::GameRegistry;

/// UIs de jogo no frontend. Cada módulo de jogo pode acrescentar a sua.
pub fn game_uis() -> Vec<GameUiMeta> {
    Vec::new()
}

#[derive(Clone, Copy)]
pub struct GameUiMeta {
    pub id: &'static str,
    pub path: &'static str,
}

#[cfg(feature = "ssr")]
pub fn game_modules() -> GameRegistry {
    GameRegistry::new()
}
