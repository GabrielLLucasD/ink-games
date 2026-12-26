pub mod engine;

#[cfg(feature = "server")]
pub mod store;

#[cfg(feature = "server")]
pub mod module;

#[cfg(feature = "admin")]
pub mod admin;

pub use engine::{
    GAME_ID, GAME_NAME, GAME_PATH, MAX_PLAYERS, MIN_PLAYERS, MAX_ROUNDS, MIN_ROUNDS, DEFAULT_ROUNDS,
};
