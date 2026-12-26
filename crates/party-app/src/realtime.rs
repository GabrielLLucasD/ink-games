use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::response::IntoResponse;
use futures_util::{SinkExt, StreamExt};
use party_types::WsServerMessage;
use serde::Deserialize;

use crate::app::AppState;

#[derive(Deserialize)]
pub struct PlayerQuery {
    token: String,
}

#[derive(Deserialize)]
pub struct ScreenQuery {
    code: String,
}

pub async fn player_ws(
    ws: WebSocketUpgrade,
    Query(query): Query<PlayerQuery>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_player(socket, state, query.token))
}

pub async fn screen_ws(
    ws: WebSocketUpgrade,
    Query(query): Query<ScreenQuery>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_screen(socket, state, query.code))
}

async fn handle_player(socket: WebSocket, state: AppState, token: String) {
    let platform = state.platform.clone();
    let hub = state.hub.clone();
    let snapshot = match platform.reconnect(&token) {
        Ok(mutation) => {
            hub.publish(&mutation);
            mutation
                .player_views
                .into_iter()
                .find(|(t, _)| t == &token)
                .map(|(_, v)| v)
        }
        Err(err) => {
            let mut socket = socket;
            let payload = serde_json::to_string(&WsServerMessage::Error {
                message: err.to_string(),
            })
            .unwrap_or_default();
            let _ = socket.send(Message::Text(payload.into())).await;
            return;
        }
    };
    let Some(view) = snapshot else {
        return;
    };
    let mut rx = hub.subscribe_player(token.clone());
    if socket_loop_player(socket, view, &mut rx).await {
        if let Ok(mutation) = platform.disconnect(&token) {
            hub.publish(&mutation);
        }
    }
    let _ = Arc::strong_count(&platform);
}

async fn handle_screen(socket: WebSocket, state: AppState, code: String) {
    let view = match state.platform.public_view(&code) {
        Ok(view) => view,
        Err(err) => {
            let mut socket = socket;
            let payload = serde_json::to_string(&WsServerMessage::Error {
                message: err.to_string(),
            })
            .unwrap_or_default();
            let _ = socket.send(Message::Text(payload.into())).await;
            return;
        }
    };
    let mut rx = state.hub.subscribe_screen(view.room_code.clone());
    socket_loop_screen(socket, view, &mut rx).await;
}

async fn socket_loop_player(
    socket: WebSocket,
    initial: party_types::PlayerView,
    rx: &mut tokio::sync::broadcast::Receiver<party_types::PlayerView>,
) -> bool {
    let (mut sender, mut receiver) = socket.split();
    let payload = serde_json::to_string(&WsServerMessage::Player { view: initial })
        .unwrap_or_default();
    if sender.send(Message::Text(payload.into())).await.is_err() {
        return true;
    }
    loop {
        tokio::select! {
            incoming = receiver.next() => {
                match incoming {
                    None | Some(Err(_)) => return true,
                    Some(Ok(Message::Close(_))) => return true,
                    Some(Ok(_)) => {}
                }
            }
            event = rx.recv() => {
                match event {
                    Ok(view) => {
                        let payload = serde_json::to_string(&WsServerMessage::Player { view })
                            .unwrap_or_default();
                        if sender.send(Message::Text(payload.into())).await.is_err() {
                            return true;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => return true,
                }
            }
        }
    }
}

async fn socket_loop_screen(
    socket: WebSocket,
    initial: party_types::PublicView,
    rx: &mut tokio::sync::broadcast::Receiver<party_types::PublicView>,
) {
    let (mut sender, mut receiver) = socket.split();
    let payload = serde_json::to_string(&WsServerMessage::Public { view: initial })
        .unwrap_or_default();
    if sender.send(Message::Text(payload.into())).await.is_err() {
        return;
    }
    loop {
        tokio::select! {
            incoming = receiver.next() => {
                match incoming {
                    None | Some(Err(_)) | Some(Ok(Message::Close(_))) => return,
                    Some(Ok(_)) => {}
                }
            }
            event = rx.recv() => {
                match event {
                    Ok(view) => {
                        let payload = serde_json::to_string(&WsServerMessage::Public { view })
                            .unwrap_or_default();
                        if sender.send(Message::Text(payload.into())).await.is_err() {
                            return;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => return,
                }
            }
        }
    }
}
