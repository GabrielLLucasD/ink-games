use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::components::{Route, Router, Routes, A};
use leptos_router::hooks::use_params_map;
use leptos_router::path;
use party_types::{GameInfo, PlayerView, PublicView};
#[cfg(not(feature = "ssr"))]
use party_types::WsServerMessage;
use serde_json::json;

use crate::api::{
    create_room, fetch_player_view, fetch_public_view, join_room, list_games, submit_player_action,
};
use crate::games::amigos::{is_amigos, AmigosPlayer, AmigosScreen};
use crate::session::{load_token, save_token};
use crate::theme::{game_icon_src, APP_LOGO_ALT, APP_LOGO_SRC, HOME_SUBTITLE, HOME_TITLE};
#[cfg(not(feature = "ssr"))]
use crate::session::ws_url;

#[cfg(feature = "ssr")]
#[derive(Clone)]
pub struct AppState {
    pub leptos_options: leptos::config::LeptosOptions,
    pub platform: std::sync::Arc<party_core::Platform>,
    pub hub: std::sync::Arc<crate::hub::Hub>,
}

#[cfg(feature = "ssr")]
impl axum::extract::FromRef<AppState> for leptos::config::LeptosOptions {
    fn from_ref(state: &AppState) -> Self {
        state.leptos_options.clone()
    }
}

pub fn shell(options: leptos::config::LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="pt-BR">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Stylesheet id="leptos" href="/pkg/party-app.css"/>
        <Title text="InkGames"/>
        <Router>
            <header class="top">
                <A href="/">
                    <img class="logo" src=APP_LOGO_SRC alt=APP_LOGO_ALT/>
                </A>
            </header>
            <main>
                <Routes fallback=|| view! { <p>"Página não encontrada."</p> }>
                    <Route path=path!("/") view=HomePage/>
                    <Route path=path!("/jogo/:path") view=GameLanding/>
                    <Route path=path!("/sala/:code") view=PlayerRoom/>
                    <Route path=path!("/sala/:code/tela") view=GameScreen/>
                </Routes>
            </main>
        </Router>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    let games = Resource::new(|| (), |_| async move { list_games().await });
    view! {
        <section class="panel">
            <h1>{HOME_TITLE}</h1>
            <p class="lead">{HOME_SUBTITLE}</p>
            <Suspense fallback=move || view! { <p>"Carregando jogos..."</p> }>
                {move || match games.get() {
                    Some(Ok(list)) if list.is_empty() => view! {
                        <p class="empty">"Nenhum jogo registrado. Adicione um módulo e registre-o em register.rs."</p>
                    }.into_any(),
                    Some(Ok(list)) => view! { <GameList games=list/> }.into_any(),
                    Some(Err(err)) => view! { <p class="error">{err.to_string()}</p> }.into_any(),
                    None => view! { <p>"Carregando jogos..."</p> }.into_any(),
                }}
            </Suspense>
        </section>
    }
}

#[component]
fn GameList(games: Vec<GameInfo>) -> impl IntoView {
    view! {
        <ul class="games">
            {games.into_iter().map(|game| {
                let href = format!("/jogo/{}", game.path);
                let icon = game_icon_src(&game.path);
                view! {
                    <li>
                        <A href=href>
                            <img class="game-icon" src=icon alt=""/>
                            <span class="game-copy">
                                <strong>{game.name}</strong>
                                <span>{format!("{}–{} jogadores", game.min_players, game.max_players)}</span>
                            </span>
                        </A>
                    </li>
                }
            }).collect_view()}
        </ul>
    }
}

#[component]
fn GameLanding() -> impl IntoView {
    let params = use_params_map();
    let games = Resource::new(|| (), |_| async move { list_games().await });
    let join_code = RwSignal::new(String::new());
    let error = RwSignal::new(Option::<String>::None);
    let create = Action::new(move |game_id: &String| {
        let game_id = game_id.clone();
        async move { create_room(game_id).await }
    });
    let join = Action::new(move |code: &String| {
        let code = code.clone();
        async move { join_room(code).await }
    });

    Effect::new(move |_| {
        if let Some(Ok(response)) = create.value().get() {
            save_token(&response.room_code, &response.token);
            let url = format!("/sala/{}", response.room_code);
            let _ = window().location().set_href(&url);
        }
        if let Some(Err(err)) = create.value().get() {
            error.set(Some(err.to_string()));
        }
    });
    Effect::new(move |_| {
        if let Some(Ok(response)) = join.value().get() {
            save_token(&response.room_code, &response.token);
            let url = format!("/sala/{}", response.room_code);
            let _ = window().location().set_href(&url);
        }
        if let Some(Err(err)) = join.value().get() {
            error.set(Some(err.to_string()));
        }
    });

    view! {
        <Suspense fallback=move || view! { <p>"Carregando..."</p> }>
            {move || {
                let path = params.read().get("path").unwrap_or_default();
                let game = games.get().and_then(|r| r.ok()).and_then(|list| {
                    list.into_iter().find(|g| g.path == path)
                });
                match game {
                    None => view! { <p class="error">"Jogo não encontrado."</p> }.into_any(),
                    Some(game) => {
                        let game_id = game.id.clone();
                        view! {
                            <section class="panel">
                                <h1>{game.name.clone()}</h1>
                                <p>{format!("{} a {} jogadores", game.min_players, game.max_players)}</p>
                                <button
                                    type="button"
                                    on:click=move |_| { create.dispatch(game_id.clone()); }
                                >
                                    "Criar sala (você será o host)"
                                </button>
                                <form
                                    class="join"
                                    on:submit=move |ev| {
                                        ev.prevent_default();
                                        join.dispatch(join_code.get());
                                    }
                                >
                                    <label>
                                        "Código da sala"
                                        <input
                                            type="text"
                                            maxlength="6"
                                            prop:value=move || join_code.get()
                                            on:input=move |ev| join_code.set(event_target_value(&ev))
                                        />
                                    </label>
                                    <button type="submit">"Entrar"</button>
                                </form>
                                <Show when=move || error.get().is_some()>
                                    <p class="error">{move || error.get().unwrap_or_default()}</p>
                                </Show>
                            </section>
                        }.into_any()
                    }
                }
            }}
        </Suspense>
    }
}

#[component]
fn PlayerRoom() -> impl IntoView {
    let params = use_params_map();
    let view = RwSignal::new(Option::<PlayerView>::None);
    let error = RwSignal::new(Option::<String>::None);
    let nickname = RwSignal::new(String::new());
    let token = RwSignal::new(Option::<String>::None);

    Effect::new(move |_| {
        let code = params.read().get("code").unwrap_or_default();
        if code.is_empty() {
            return;
        }
        if let Some(saved) = load_token(&code) {
            token.set(Some(saved.clone()));
            leptos::task::spawn_local(async move {
                match fetch_player_view(saved).await {
                    Ok(v) => view.set(Some(v)),
                    Err(err) => error.set(Some(err.to_string())),
                }
            });
        }
    });

    #[cfg(not(feature = "ssr"))]
    {
        Effect::new(move |_| {
            let Some(tok) = token.get() else { return };
            let Some(url) = ws_url(&format!("/ws/player?token={tok}")) else { return };
            connect_ws(url, view, error);
        });
    }

    view! {
        <section class="panel">
            {move || match (token.get(), view.get()) {
                (None, _) => {
                    let code = params.read().get("code").unwrap_or_default();
                    view! { <JoinExisting code=code error=error token=token view=view/> }.into_any()
                }
                (Some(_), None) => view! { <p>"Entrando na sala..."</p> }.into_any(),
                (Some(tok), Some(current)) => view! {
                    <PlayerPanel
                        current=current
                        token=tok
                        nickname=nickname
                        error=error
                        view=view
                    />
                }.into_any(),
            }}
        </section>
    }
}

#[component]
fn JoinExisting(
    code: String,
    error: RwSignal<Option<String>>,
    token: RwSignal<Option<String>>,
    view: RwSignal<Option<PlayerView>>,
) -> impl IntoView {
    let join = Action::new(move |code: &String| {
        let code = code.clone();
        async move { join_room(code).await }
    });
    Effect::new(move |_| {
        if let Some(Ok(response)) = join.value().get() {
            save_token(&response.room_code, &response.token);
            token.set(Some(response.token.clone()));
            let t = response.token;
            leptos::task::spawn_local(async move {
                if let Ok(v) = fetch_player_view(t).await {
                    view.set(Some(v));
                }
            });
        }
        if let Some(Err(err)) = join.value().get() {
            error.set(Some(err.to_string()));
        }
    });
    view! {
        <h1>"Sala " {code.clone()}</h1>
        <p>"Você ainda não está nesta sala neste aparelho."</p>
        <button type="button" on:click=move |_| { join.dispatch(code.clone()); }>"Entrar"</button>
        <Show when=move || error.get().is_some()>
            <p class="error">{move || error.get().unwrap_or_default()}</p>
        </Show>
    }
}

#[component]
fn PlayerPanel(
    current: PlayerView,
    token: String,
    nickname: RwSignal<String>,
    error: RwSignal<Option<String>>,
    view: RwSignal<Option<PlayerView>>,
) -> impl IntoView {
    let code = current.public.room_code.clone();
    let screen_href = format!("/sala/{code}/tela");
    let phase_label = format!("{:?}", current.public.phase);
    let players = current.public.players.clone();
    let actions = current.available_actions.clone();
    let private = serde_json::to_string_pretty(&current.game_private).unwrap_or_default();
    let results = current
        .public
        .results
        .as_ref()
        .map(|v| serde_json::to_string_pretty(v).unwrap_or_default());
    let public_game = serde_json::to_string_pretty(&current.public.game_public).unwrap_or_default();
    let token_for_nick = token.clone();
    let token_for_actions = token.clone();
    let amigos = is_amigos(&current.public.game.id);
    let amigos_current = current.clone();
    let token_amigos = token.clone();

    view! {
        <h1>"Sala " {code.clone()}</h1>
        <p class="meta">
            <span>{current.public.game.name.clone()}</span>
            " · "
            <span>{phase_label}</span>
        </p>
        <p>
            <A href=screen_href>"Abrir tela compartilhada"</A>
        </p>
        <h2>"Jogadores"</h2>
        <ul class="players">
            {players.into_iter().map(|p| {
                let nick = p.nickname.clone().unwrap_or_else(|| "(sem apelido)".into());
                let flags = format!(
                    "{}{}",
                    if p.is_host { " host" } else { "" },
                    if p.connected { "" } else { " offline" }
                );
                view! { <li>{nick}{flags}</li> }
            }).collect_view()}
        </ul>
        <form
            on:submit=move |ev| {
                ev.prevent_default();
                let tok = token_for_nick.clone();
                let nick = nickname.get();
                leptos::task::spawn_local(async move {
                    match submit_player_action(tok, "platform:nickname".into(), json!({ "nickname": nick })).await {
                        Ok(v) => { error.set(None); view.set(Some(v)); }
                        Err(err) => error.set(Some(err.to_string())),
                    }
                });
            }
        >
            <label>
                "Apelido"
                <input
                    type="text"
                    maxlength="20"
                    prop:value=move || nickname.get()
                    on:input=move |ev| nickname.set(event_target_value(&ev))
                />
            </label>
            <button type="submit">"Confirmar apelido"</button>
        </form>
        <Show when=move || amigos>
            <AmigosPlayer current=amigos_current.clone() token=token_amigos.clone() view=view error=error/>
        </Show>
        <div class="actions">
            {actions.into_iter().filter(|a| a.id != "platform:nickname" && a.id != "platform:settings" && !amigos).map(|action| {
                let id = action.id.clone();
                let label = action.label.clone();
                let tok = token_for_actions.clone();
                view! {
                    <button
                        type="button"
                        on:click=move |_| {
                            let id = id.clone();
                            let tok = tok.clone();
                            leptos::task::spawn_local(async move {
                                match submit_player_action(tok, id, json!({})).await {
                                    Ok(v) => { error.set(None); view.set(Some(v)); }
                                    Err(err) => error.set(Some(err.to_string())),
                                }
                            });
                        }
                    >
                        {label}
                    </button>
                }
            }).collect_view()}
        </div>
        <Show when=move || !amigos>
            <h2>"Sua tela"</h2>
            <pre class="secret">{private.clone()}</pre>
            <h2>"Público do jogo"</h2>
            <pre>{public_game.clone()}</pre>
            {results.clone().map(|text| view! { <h2>"Resultados"</h2><pre>{text}</pre> })}
        </Show>
        <Show when=move || error.get().is_some()>
            <p class="error">{move || error.get().unwrap_or_default()}</p>
        </Show>
    }
}

#[component]
fn GameScreen() -> impl IntoView {
    let params = use_params_map();
    let view = RwSignal::new(Option::<PublicView>::None);
    let error = RwSignal::new(Option::<String>::None);

    Effect::new(move |_| {
        let code = params.read().get("code").unwrap_or_default();
        if code.is_empty() {
            return;
        }
        leptos::task::spawn_local(async move {
            match fetch_public_view(code).await {
                Ok(v) => view.set(Some(v)),
                Err(err) => error.set(Some(err.to_string())),
            }
        });
    });

    #[cfg(not(feature = "ssr"))]
    {
        Effect::new(move |_| {
            let code = params.read().get("code").unwrap_or_default();
            if code.is_empty() {
                return;
            }
            let Some(url) = ws_url(&format!("/ws/screen?code={code}")) else { return };
            connect_public_ws(url, view, error);
        });
    }

    view! {
        <section class="screen">
            {move || match view.get() {
                None => view! { <p>"Carregando tela compartilhada..."</p> }.into_any(),
                Some(current) => {
                    if is_amigos(&current.game.id) {
                        view! { <AmigosScreen current=current/> }.into_any()
                    } else {
                        let players = current.players.clone();
                        let public_game = serde_json::to_string_pretty(&current.game_public).unwrap_or_default();
                        let results = current.results.as_ref().map(|v| serde_json::to_string_pretty(v).unwrap_or_default());
                        view! {
                            <p class="eyebrow">{current.game.name.clone()}</p>
                            <h1>"Sala " {current.room_code.clone()}</h1>
                            <p class="phase">{format!("{:?}", current.phase)}</p>
                            <ul class="players big">
                                {players.into_iter().map(|p| {
                                    let nick = p.nickname.unwrap_or_else(|| "(sem apelido)".into());
                                    view! { <li>{nick}</li> }
                                }).collect_view()}
                            </ul>
                            <pre>{public_game}</pre>
                            {results.map(|text| view! { <pre class="results">{text}</pre> })}
                        }.into_any()
                    }
                }
            }}
            <Show when=move || error.get().is_some()>
                <p class="error">{move || error.get().unwrap_or_default()}</p>
            </Show>
        </section>
    }
}

#[cfg(not(feature = "ssr"))]
fn connect_ws(
    url: String,
    view: RwSignal<Option<PlayerView>>,
    error: RwSignal<Option<String>>,
) {
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;
    use web_sys::{MessageEvent, WebSocket};

    let Ok(ws) = WebSocket::new(&url) else { return };
    let on_message = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
        let Some(text) = event.data().as_string() else { return };
        match serde_json::from_str::<WsServerMessage>(&text) {
            Ok(WsServerMessage::Player { view: next }) => {
                error.set(None);
                view.set(Some(next));
            }
            Ok(WsServerMessage::Error { message }) => error.set(Some(message)),
            _ => {}
        }
    });
    ws.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    on_message.forget();
}

#[cfg(not(feature = "ssr"))]
fn connect_public_ws(
    url: String,
    view: RwSignal<Option<PublicView>>,
    error: RwSignal<Option<String>>,
) {
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;
    use web_sys::{MessageEvent, WebSocket};

    let Ok(ws) = WebSocket::new(&url) else { return };
    let on_message = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
        let Some(text) = event.data().as_string() else { return };
        match serde_json::from_str::<WsServerMessage>(&text) {
            Ok(WsServerMessage::Public { view: next }) => {
                error.set(None);
                view.set(Some(next));
            }
            Ok(WsServerMessage::Error { message }) => error.set(Some(message)),
            _ => {}
        }
    });
    ws.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    on_message.forget();
}
