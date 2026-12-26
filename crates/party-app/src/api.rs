use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use party_types::{CreateRoomResponse, GameInfo, JoinRoomResponse, PlayerView, PublicView};
use serde_json::Value;

#[cfg(feature = "ssr")]
fn map_err(err: impl std::fmt::Display) -> ServerFnError {
    ServerFnError::new(err.to_string())
}

#[server]
pub async fn list_games() -> Result<Vec<GameInfo>, ServerFnError> {
    let platform = expect_context::<std::sync::Arc<party_core::Platform>>();
    Ok(platform.list_games())
}

#[server]
pub async fn create_room(game_id: String) -> Result<CreateRoomResponse, ServerFnError> {
    let platform = expect_context::<std::sync::Arc<party_core::Platform>>();
    let hub = expect_context::<std::sync::Arc<crate::hub::Hub>>();
    let (response, mutation) = platform.create_room(&game_id).map_err(map_err)?;
    hub.publish(&mutation);
    Ok(response)
}

#[server]
pub async fn join_room(code: String) -> Result<JoinRoomResponse, ServerFnError> {
    let platform = expect_context::<std::sync::Arc<party_core::Platform>>();
    let hub = expect_context::<std::sync::Arc<crate::hub::Hub>>();
    let (response, mutation) = platform.join_room(&code).map_err(map_err)?;
    hub.publish(&mutation);
    Ok(response)
}

#[server(input = Json, output = Json)]
pub async fn submit_player_action(
    token: String,
    action_id: String,
    payload: Value,
) -> Result<PlayerView, ServerFnError> {
    let platform = expect_context::<std::sync::Arc<party_core::Platform>>();
    let hub = expect_context::<std::sync::Arc<crate::hub::Hub>>();
    let mutation = platform
        .submit_action(&token, &action_id, &payload)
        .map_err(map_err)?;
    hub.publish(&mutation);
    mutation
        .player_views
        .into_iter()
        .find(|(t, _)| t == &token)
        .map(|(_, view)| view)
        .ok_or_else(|| ServerFnError::new("sessão inválida"))
}

#[server]
pub async fn fetch_player_view(token: String) -> Result<PlayerView, ServerFnError> {
    let platform = expect_context::<std::sync::Arc<party_core::Platform>>();
    platform.player_view(&token).map_err(map_err)
}

#[server]
pub async fn fetch_public_view(code: String) -> Result<PublicView, ServerFnError> {
    let platform = expect_context::<std::sync::Arc<party_core::Platform>>();
    platform.public_view(&code).map_err(map_err)
}
