use std::collections::HashMap;
use std::sync::Arc;

use party_types::{AvailableAction, GameInfo, PlatformPhase};
use serde_json::Value;

use crate::error::CoreError;
use crate::model::Player;

pub struct GameActionContext<'a> {
    pub player_id: &'a str,
    pub players: &'a [Player],
    pub match_state: &'a mut Value,
    pub payload: &'a Value,
    pub action_id: &'a str,
    consume_once: &'a mut dyn FnMut(&str) -> Result<(), CoreError>,
}

impl GameActionContext<'_> {
    pub fn consume_once(&mut self, action_key: &str) -> Result<(), CoreError> {
        (self.consume_once)(action_key)
    }
}

pub enum GameActionResult {
    Continue,
    Finished,
}

pub struct StartContext<'a> {
    pub room_id: &'a str,
    pub players: &'a [Player],
    pub settings: &'a Value,
}

pub trait GameModule: Send + Sync {
    fn info(&self) -> GameInfo;
    fn start(&self, ctx: StartContext<'_>) -> Result<Value, CoreError>;
    fn on_match_end(&self, room_id: &str, match_state: &Value) -> Result<(), CoreError> {
        let _ = (room_id, match_state);
        Ok(())
    }
    fn handle_action(&self, ctx: GameActionContext<'_>) -> Result<GameActionResult, CoreError>;
    fn public_state(&self, match_state: &Value, phase: &PlatformPhase) -> Value;
    fn player_state(&self, match_state: &Value, player_id: &str, phase: &PlatformPhase) -> Value;
    fn available_actions(
        &self,
        match_state: &Value,
        player_id: &str,
        phase: &PlatformPhase,
    ) -> Vec<AvailableAction>;
    fn results(&self, match_state: &Value) -> Value;
}

#[derive(Clone, Default)]
pub struct GameRegistry {
    games: HashMap<String, Arc<dyn GameModule>>,
}

impl GameRegistry {
    pub fn new() -> Self {
        Self {
            games: HashMap::new(),
        }
    }

    pub fn register(&mut self, module: Arc<dyn GameModule>) {
        let id = module.info().id;
        self.games.insert(id, module);
    }

    pub fn get(&self, id: &str) -> Result<Arc<dyn GameModule>, CoreError> {
        self.games.get(id).cloned().ok_or(CoreError::UnknownGame)
    }

    pub fn list(&self) -> Vec<GameInfo> {
        let mut games: Vec<_> = self.games.values().map(|g| g.info()).collect();
        games.sort_by(|a, b| a.name.cmp(&b.name));
        games
    }
}

pub fn make_action_context<'a>(
    player_id: &'a str,
    players: &'a [Player],
    match_state: &'a mut Value,
    payload: &'a Value,
    action_id: &'a str,
    consume_once: &'a mut dyn FnMut(&str) -> Result<(), CoreError>,
) -> GameActionContext<'a> {
    GameActionContext {
        player_id,
        players,
        match_state,
        payload,
        action_id,
        consume_once,
    }
}
