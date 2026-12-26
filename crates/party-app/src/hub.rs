use std::collections::HashMap;
use std::sync::Mutex;

use party_core::Mutation;
use party_types::{PlayerView, PublicView};
use tokio::sync::broadcast;

pub struct Hub {
    screens: Mutex<HashMap<String, broadcast::Sender<PublicView>>>,
    players: Mutex<HashMap<String, broadcast::Sender<PlayerView>>>,
}

impl Hub {
    pub fn new() -> Self {
        Self {
            screens: Mutex::new(HashMap::new()),
            players: Mutex::new(HashMap::new()),
        }
    }

    pub fn publish(&self, mutation: &Mutation) {
        if let Some(tx) = self
            .screens
            .lock()
            .expect("hub")
            .get(&mutation.public.room_code)
        {
            let _ = tx.send(mutation.public.clone());
        }
        let players = self.players.lock().expect("hub");
        for (token, view) in &mutation.player_views {
            if let Some(tx) = players.get(token) {
                let _ = tx.send(view.clone());
            }
        }
    }

    pub fn subscribe_screen(&self, room_code: String) -> broadcast::Receiver<PublicView> {
        let mut map = self.screens.lock().expect("hub");
        map.entry(room_code)
            .or_insert_with(|| broadcast::channel(64).0)
            .subscribe()
    }

    pub fn subscribe_player(&self, token: String) -> broadcast::Receiver<PlayerView> {
        let mut map = self.players.lock().expect("hub");
        map.entry(token)
            .or_insert_with(|| broadcast::channel(64).0)
            .subscribe()
    }
}

impl Default for Hub {
    fn default() -> Self {
        Self::new()
    }
}
