use leptos::prelude::*;
use party_types::{AvailableAction, PlatformPhase, PlayerPublic, PlayerView, PublicView};
use serde_json::{json, Value};

use crate::api::submit_player_action;
use crate::games::amigos_ui::{
    is_host_manage_action, leader_headline, reveal_round_key, should_hold_reveal, string_list,
};
use amigos_de_merda::engine::{ACTION_VOTE, DEFAULT_ROUNDS};

pub fn is_amigos(game_id: &str) -> bool {
    game_id == amigos_de_merda::GAME_ID
}

pub fn view_should_hold_reveal(game_public: &Value, player_count: usize) -> bool {
    let stage = game_public
        .get("stage")
        .and_then(Value::as_str)
        .unwrap_or("");
    let pending = string_list(&game_public["pending"]);
    let voted = string_list(&game_public["voted"]);
    should_hold_reveal(stage, &pending, &voted, player_count)
}

pub fn view_reveal_round_key(game_public: &Value) -> i64 {
    reveal_round_key(game_public)
}

#[component]
pub fn AmigosLobbyHost(
    current: PlayerView,
    token: String,
    view: RwSignal<Option<PlayerView>>,
    error: RwSignal<Option<String>>,
) -> impl IntoView {
    let rounds = current_rounds(&current.public.settings);
    let rounds_signal = RwSignal::new(rounds);
    let token_settings = token.clone();
    let token_start = token.clone();
    let start_action = current
        .available_actions
        .iter()
        .find(|a| a.id == "platform:start")
        .cloned();
    let close_room = current
        .available_actions
        .iter()
        .find(|a| a.id == "platform:close")
        .cloned();

    view! {
        <section class="host-manage">
            <h2>"Gerenciamento"</h2>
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
            {start_action.map(|action| {
                let tok = token_start.clone();
                let id = action.id.clone();
                view! {
                    <button
                        type="button"
                        on:click=move |_| {
                            let tok = tok.clone();
                            let id = id.clone();
                            leptos::task::spawn_local(async move {
                                match submit_player_action(tok, id, json!({})).await {
                                    Ok(v) => { error.set(None); view.set(Some(v)); }
                                    Err(err) => error.set(Some(err.to_string())),
                                }
                            });
                        }
                    >
                        {action.label}
                    </button>
                }
            })}
            {close_room.map(|action| host_action_button(action, token, view, error))}
        </section>
    }
}

#[component]
pub fn AmigosHostManage(
    current: PlayerView,
    token: String,
    view: RwSignal<Option<PlayerView>>,
    error: RwSignal<Option<String>>,
) -> impl IntoView {
    let phase = current.public.phase.clone();
    let buttons = current
        .available_actions
        .iter()
        .filter(|a| is_host_manage_action(&a.id, &phase))
        .cloned()
        .map(|action| host_action_button(action, token.clone(), view, error))
        .collect_view();
    view! {
        <section class="host-manage compact">
            <h2>"Gerenciamento"</h2>
            <div class="actions">{buttons}</div>
        </section>
    }
}

fn host_action_button(
    action: AvailableAction,
    token: String,
    view: RwSignal<Option<PlayerView>>,
    error: RwSignal<Option<String>>,
) -> impl IntoView {
    let id = action.id.clone();
    let label = action.label.clone();
    view! {
        <button
            type="button"
            on:click=move |_| {
                let id = id.clone();
                let tok = token.clone();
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
}

#[component]
pub fn AmigosPlayer(
    current: PlayerView,
    token: String,
    view: RwSignal<Option<PlayerView>>,
    error: RwSignal<Option<String>>,
    hold_reveal: bool,
) -> impl IntoView {
    let public = current.public.clone();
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
    let token_vote = token;
    let in_results = public.phase == PlatformPhase::Results;
    let results = public.results.clone();
    let players = public.players.clone();
    let round = public
        .game_public
        .get("round")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let rounds_total = public
        .game_public
        .get("rounds_total")
        .and_then(Value::as_u64)
        .unwrap_or(0);

    let question_view = if question.is_empty() {
        view! { <></> }.into_any()
    } else {
        view! {
            <div class="turn-stage">
                <p class="phase">{format!("Rodada {round} de {rounds_total}")}</p>
                <h2 class="question">{question}</h2>
            </div>
        }
        .into_any()
    };

    let body = if hold_reveal {
        reveal_loading()
    } else if stage == "voting" {
        let pending_items = pending
            .iter()
            .map(|id| {
                let name = nick_by_id.get(id).cloned().unwrap_or_else(|| id.clone());
                view! { <li>{name}" — pendente"</li> }
            })
            .collect_view();
        let vote_ui = if submitted {
            view! { <p class="vote-status">"Seu voto foi registrado."</p> }.into_any()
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
            view! { <div class="votes game-actions">{buttons}</div> }.into_any()
        };
        view! {
            <div class="turn-stage">
                <p>{format!("Votos: {} feitos, {} pendentes", voted.len(), pending.len())}</p>
                <ul class="pending">{pending_items}</ul>
                {vote_ui}
            </div>
        }
        .into_any()
    } else if stage == "reveal" {
        reveal_board(&players, &tally, &leaders)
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

    view! {
        {question_view}
        {body}
        <Standings standings=standings players=players/>
        {final_results}
    }
}

#[component]
pub fn AmigosScreen(current: PublicView, hold_reveal: bool) -> impl IntoView {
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
    let round = current
        .game_public
        .get("round")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let rounds_total = current
        .game_public
        .get("rounds_total")
        .and_then(Value::as_u64)
        .unwrap_or(0);

    let stage_view = if hold_reveal {
        reveal_loading()
    } else if stage == "voting" {
        let items = pending
            .iter()
            .map(|id| {
                let n = nick_by_id.get(id).cloned().unwrap_or_else(|| id.clone());
                view! { <li>{n}" — pendente"</li> }
            })
            .collect_view();
        view! {
            <div class="turn-stage">
                <p>{format!("{} votaram · {} pendentes", voted.len(), pending.len())}</p>
                <ul class="players big">{items}</ul>
            </div>
        }
        .into_any()
    } else if stage == "reveal" {
        reveal_board(&players, &tally, &leaders)
    } else {
        view! { <></> }.into_any()
    };

    view! {
        <p class="eyebrow">{name}</p>
        <div class="turn-stage">
            <p class="phase">{format!("Rodada {round} de {rounds_total}")}</p>
            <h1>{question}</h1>
        </div>
        {stage_view}
        <Standings standings=standings players=players.clone()/>
        {results.map(|r| view! { <FinalResults results=r players=players/> })}
    }
}

fn reveal_loading() -> AnyView {
    view! {
        <div class="reveal-loading turn-stage" role="status">
            <div class="spinner"></div>
            <p>"Contando os votos..."</p>
        </div>
    }
    .into_any()
}

fn reveal_board(players: &[PlayerPublic], tally: &Value, leaders: &[String]) -> AnyView {
    let headline = leader_headline(leaders, players);
    let items = players
        .iter()
        .map(|p| {
            let count = tally.get(&p.id).and_then(Value::as_u64).unwrap_or(0);
            let name = p.nickname.clone().unwrap_or_else(|| "(sem apelido)".into());
            let leader = leaders.contains(&p.id);
            let class = if leader {
                "score-card leader"
            } else {
                "score-card"
            };
            view! {
                <article class=class>
                    <span class="score-name">{name}</span>
                    <strong class="score-value">{format!("{count}")}</strong>
                    <span class="score-label">"votos"</span>
                </article>
            }
        })
        .collect_view();
    view! {
        <div class="turn-stage reveal-board">
            <h2>"Revelação"</h2>
            <p class="leader-highlight">{headline}</p>
            <div class="score-cards">{items}</div>
        </div>
    }
    .into_any()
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
            view! {
                <article class="score-card">
                    <span class="score-name">{name}</span>
                    <strong class="score-value">{format!("{score}")}</strong>
                    <span class="score-label">"pontos"</span>
                </article>
            }
        })
        .collect_view();
    view! {
        <h2>"Placar"</h2>
        <div class="score-cards">{items}</div>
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
        <p class="winners leader-highlight">{prefix}{names}</p>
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::amigos_ui::{public_hides_vote_targets, REVEAL_HOLD_MS};
    use serde_json::json;

    #[test]
    fn hold_uses_public_pending_and_voted() {
        let voting = json!({
            "stage": "voting",
            "pending": ["b"],
            "voted": ["a"],
            "question_id": 3
        });
        assert!(!view_should_hold_reveal(&voting, 2));
        let closed_by_host = json!({
            "stage": "reveal",
            "pending": ["b"],
            "voted": ["a"],
            "question_id": 3,
            "round_tally": { "a": 0, "b": 1 }
        });
        assert!(!view_should_hold_reveal(&closed_by_host, 2));
        let all_voted = json!({
            "stage": "reveal",
            "pending": [],
            "voted": ["a", "b"],
            "question_id": 3,
            "round_tally": { "a": 1, "b": 1 }
        });
        assert!(view_should_hold_reveal(&all_voted, 2));
        assert_eq!(view_reveal_round_key(&all_voted), 3);
        assert_eq!(REVEAL_HOLD_MS, 2000);
        assert!(public_hides_vote_targets(&all_voted));
    }
}
