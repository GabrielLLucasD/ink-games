use leptos::prelude::*;
use party_types::{PlayerPublic, PlayerView, PublicView};
use serde_json::{json, Value};

use crate::api::submit_player_action;
use amigos_de_merda::engine::{ACTION_CLOSE_VOTING, ACTION_NEXT_ROUND, ACTION_VOTE, DEFAULT_ROUNDS};

pub fn is_amigos(game_id: &str) -> bool {
    game_id == amigos_de_merda::GAME_ID
}

#[component]
pub fn AmigosPlayer(
    current: PlayerView,
    token: String,
    view: RwSignal<Option<PlayerView>>,
    error: RwSignal<Option<String>>,
) -> impl IntoView {
    let public = current.public.clone();
    let rounds = current_rounds(&public.settings);
    let rounds_signal = RwSignal::new(rounds);
    let nick_by_id = nick_map(&public.players);
    let question = public
        .game_public
        .get("question")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let stage = public
        .game_public
        .get("stage")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let submitted = current
        .game_private
        .get("submitted")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let pending = string_list(&public.game_public["pending"]);
    let voted = string_list(&public.game_public["voted"]);
    let standings = public
        .game_public
        .get("standings")
        .cloned()
        .unwrap_or(json!([]));
    let leaders = string_list(&public.game_public["round_leaders"]);
    let tally = public
        .game_public
        .get("round_tally")
        .cloned()
        .unwrap_or(json!({}));
    let others: Vec<PlayerPublic> = public
        .players
        .iter()
        .filter(|p| p.id != current.player_id)
        .cloned()
        .collect();
    let host_actions: Vec<_> = current
        .available_actions
        .iter()
        .filter(|a| {
            a.id == ACTION_CLOSE_VOTING
                || a.id == ACTION_NEXT_ROUND
                || (a.id.starts_with("platform:") && a.id != "platform:settings" && a.id != "platform:nickname")
        })
        .cloned()
        .collect();
    let token_settings = token.clone();
    let token_vote = token.clone();
    let token_host = token;
    let show_lobby_config = public.phase == party_types::PlatformPhase::Lobby && current.is_host;
    let in_results = public.phase == party_types::PlatformPhase::Results;
    let results = public.results.clone();
    let players = public.players.clone();

    let lobby = if show_lobby_config {
        view! {
            <label>
                "Rodadas (10 a 50)"
                <input
                    type="number"
                    min="10"
                    max="50"
                    prop:value=move || rounds_signal.get().to_string()
                    on:input=move |ev| {
                        if let Ok(n) = event_target_value(&ev).parse::<u32>() {
                            rounds_signal.set(n);
                        }
                    }
                />
            </label>
            <button
                type="button"
                on:click=move |_| {
                    let tok = token_settings.clone();
                    let n = rounds_signal.get();
                    leptos::task::spawn_local(async move {
                        match submit_player_action(tok, "platform:settings".into(), json!({ "rounds": n })).await {
                            Ok(v) => { error.set(None); view.set(Some(v)); }
                            Err(err) => error.set(Some(err.to_string())),
                        }
                    });
                }
            >
                "Salvar rodadas"
            </button>
        }
        .into_any()
    } else {
        view! { <></> }.into_any()
    };

    let question_view = if question.is_empty() {
        view! { <></> }.into_any()
    } else {
        view! { <h2 class="question">{question}</h2> }.into_any()
    };

    let body = if stage == "voting" {
        let pending_items = pending
            .iter()
            .map(|id| {
                let name = nick_by_id.get(id).cloned().unwrap_or_else(|| id.clone());
                view! { <li>{name}" — pendente"</li> }
            })
            .collect_view();
        let vote_ui = if submitted {
            view! { <p>"Seu voto foi registrado."</p> }.into_any()
        } else {
            let buttons = others
                .into_iter()
                .map(|p| {
                    let tok = token_vote.clone();
                    let target = p.id.clone();
                    let name = p.nickname.clone().unwrap_or_else(|| "(sem apelido)".into());
                    view! {
                        <button
                            type="button"
                            on:click=move |_| {
                                let tok = tok.clone();
                                let target = target.clone();
                                leptos::task::spawn_local(async move {
                                    match submit_player_action(tok, ACTION_VOTE.into(), json!({ "target_id": target })).await {
                                        Ok(v) => { error.set(None); view.set(Some(v)); }
                                        Err(err) => error.set(Some(err.to_string())),
                                    }
                                });
                            }
                        >
                            {name}
                        </button>
                    }
                })
                .collect_view();
            view! { <div class="votes">{buttons}</div> }.into_any()
        };
        view! {
            <p>{format!("Votos: {} feitos, {} pendentes", voted.len(), pending.len())}</p>
            <ul class="pending">{pending_items}</ul>
            {vote_ui}
        }
        .into_any()
    } else if stage == "reveal" {
        let items = players
            .iter()
            .map(|p| {
                let count = tally.get(&p.id).and_then(Value::as_u64).unwrap_or(0);
                let name = p.nickname.clone().unwrap_or_else(|| "(sem apelido)".into());
                let leader = if leaders.contains(&p.id) {
                    " • liderou a rodada"
                } else {
                    ""
                };
                view! { <li>{format!("{name}: {count} voto(s){leader}")}</li> }
            })
            .collect_view();
        view! { <h2>"Revelação"</h2><ul>{items}</ul> }.into_any()
    } else {
        view! { <></> }.into_any()
    };

    let final_results = if in_results {
        results
            .map(|r| view! { <FinalResults results=r players=players.clone()/> }.into_any())
            .unwrap_or_else(|| view! { <></> }.into_any())
    } else {
        view! { <></> }.into_any()
    };

    let host_buttons = host_actions
        .into_iter()
        .map(|action| {
            let id = action.id.clone();
            let label = action.label.clone();
            let tok = token_host.clone();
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
        })
        .collect_view();

    view! {
        {lobby}
        {question_view}
        {body}
        <Standings standings=standings players=players/>
        {final_results}
        <div class="actions">{host_buttons}</div>
    }
}

#[component]
pub fn AmigosScreen(current: PublicView) -> impl IntoView {
    let question = current
        .game_public
        .get("question")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let stage = current
        .game_public
        .get("stage")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let pending = string_list(&current.game_public["pending"]);
    let voted = string_list(&current.game_public["voted"]);
    let leaders = string_list(&current.game_public["round_leaders"]);
    let tally = current
        .game_public
        .get("round_tally")
        .cloned()
        .unwrap_or(json!({}));
    let standings = current
        .game_public
        .get("standings")
        .cloned()
        .unwrap_or(json!([]));
    let nick_by_id = nick_map(&current.players);
    let results = current.results.clone();
    let players = current.players.clone();
    let name = current.game.name.clone();

    let stage_view = if stage == "voting" {
        let items = pending
            .iter()
            .map(|id| {
                let n = nick_by_id.get(id).cloned().unwrap_or_else(|| id.clone());
                view! { <li>{n}" — pendente"</li> }
            })
            .collect_view();
        view! {
            <p>{format!("{} votaram · {} pendentes", voted.len(), pending.len())}</p>
            <ul class="players big">{items}</ul>
        }
        .into_any()
    } else if stage == "reveal" {
        let items = players
            .iter()
            .map(|p| {
                let count = tally.get(&p.id).and_then(Value::as_u64).unwrap_or(0);
                let n = p.nickname.clone().unwrap_or_else(|| "(sem apelido)".into());
                let mark = if leaders.contains(&p.id) { " ★" } else { "" };
                view! { <li>{format!("{n}: {count}{mark}")}</li> }
            })
            .collect_view();
        view! { <ul class="players big">{items}</ul> }.into_any()
    } else {
        view! { <></> }.into_any()
    };

    view! {
        <p class="eyebrow">{name}</p>
        <h1>{question}</h1>
        {stage_view}
        <Standings standings=standings players=players.clone()/>
        {results.map(|r| view! { <FinalResults results=r players=players/> })}
    }
}

#[component]
fn Standings(standings: Value, players: Vec<PlayerPublic>) -> impl IntoView {
    let nick_by_id = nick_map(&players);
    let rows = standings.as_array().cloned().unwrap_or_default();
    let items = rows
        .into_iter()
        .map(|row| {
            let id = row
                .get("player_id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let score = row.get("score").and_then(Value::as_u64).unwrap_or(0);
            let name = nick_by_id.get(&id).cloned().unwrap_or(id);
            view! { <li>{format!("{name}: {score}")}</li> }
        })
        .collect_view();
    view! {
        <h2>"Placar"</h2>
        <ol class="standings">{items}</ol>
    }
}

#[component]
fn FinalResults(results: Value, players: Vec<PlayerPublic>) -> impl IntoView {
    let nick_by_id = nick_map(&players);
    let winners = results
        .get("winners")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let prefix = if winners.len() > 1 {
        "Vencedores: "
    } else {
        "Vencedor: "
    };
    let names = winners
        .into_iter()
        .map(|row| {
            let id = row
                .get("player_id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            nick_by_id.get(&id).cloned().unwrap_or(id)
        })
        .collect::<Vec<_>>()
        .join(", ");
    view! {
        <h2>"Resultado final"</h2>
        <p class="winners">{prefix}{names}</p>
    }
}

fn current_rounds(settings: &Value) -> u32 {
    settings
        .get("rounds")
        .and_then(Value::as_u64)
        .map(|n| n as u32)
        .unwrap_or(DEFAULT_ROUNDS)
}

fn nick_map(players: &[PlayerPublic]) -> std::collections::HashMap<String, String> {
    players
        .iter()
        .map(|p| {
            (
                p.id.clone(),
                p.nickname.clone().unwrap_or_else(|| "(sem apelido)".into()),
            )
        })
        .collect()
}

fn string_list(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(|s| s.to_string())
                .collect()
        })
        .unwrap_or_default()
}
