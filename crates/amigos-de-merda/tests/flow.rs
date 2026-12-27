use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use amigos_de_merda::engine::{ACTION_CLOSE_VOTING, ACTION_NEXT_ROUND, ACTION_VOTE, GAME_ID};
use amigos_de_merda::module::AmigosDeMerda;
use amigos_de_merda::store::QuestionStore;
use party_core::{CoreError, GameRegistry, Platform, PlatformPhase};
use serde_json::json;

static SEQ: AtomicU64 = AtomicU64::new(0);

fn db() -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!("amigos-flow-{}-{n}.sqlite", std::process::id()))
}

fn seed(path: &PathBuf, n: usize) -> QuestionStore {
    let store = QuestionStore::open(path).unwrap();
    let texts: Vec<String> = (1..=n).map(|i| format!("Pergunta {i}?")).collect();
    store.insert_many(&texts).unwrap();
    store
}

fn three_players(path: PathBuf) -> (Platform, String, String, String, String) {
    let mut games = GameRegistry::new();
    games.register(Arc::new(AmigosDeMerda::new(path.clone()).unwrap()));
    let p = Platform::open(&path, games).unwrap();
    let (created, _) = p.create_room(GAME_ID).unwrap();
    let (b, _) = p.join_room(&created.room_code).unwrap();
    let (c, _) = p.join_room(&created.room_code).unwrap();
    p.set_nickname(&created.token, "Ana").unwrap();
    p.set_nickname(&b.token, "Bia").unwrap();
    p.set_nickname(&c.token, "Caio").unwrap();
    p.set_settings(&created.token, json!({ "rounds": 10 }))
        .unwrap();
    (p, created.room_code, created.token, b.token, c.token)
}

#[test]
fn start_blocked_without_enough_questions() {
    let path = db();
    seed(&path, 9);
    let (p, _, host, _, _) = three_players(path);
    let err = p.start_match(&host).unwrap_err();
    assert!(matches!(err, CoreError::Game(_)));
}

#[test]
fn play_round_hides_votes_and_scores_on_reveal() {
    let path = db();
    seed(&path, 12);
    let (p, code, host, b, c) = three_players(path);
    p.start_match(&host).unwrap();
    let host_id = p.player_view(&host).unwrap().player_id;
    let b_id = p.player_view(&b).unwrap().player_id;
    let c_id = p.player_view(&c).unwrap().player_id;
    p.submit_action(&host, ACTION_VOTE, &json!({ "target_id": b_id }))
        .unwrap();
    let public = p.public_view(&code).unwrap();
    let encoded = public.game_public.to_string();
    assert!(encoded.contains("pending"));
    assert!(!encoded.contains(&format!("\"{host_id}\":\"{b_id}\"")));
    assert_eq!(
        p.player_view(&host).unwrap().game_private["submitted"],
        json!(true)
    );
    p.submit_action(&b, ACTION_VOTE, &json!({ "target_id": c_id }))
        .unwrap();
    p.submit_action(&c, ACTION_VOTE, &json!({ "target_id": b_id }))
        .unwrap();
    let public = p.public_view(&code).unwrap();
    assert_eq!(public.game_public["stage"], "reveal");
    assert_eq!(public.game_public["round_tally"][b_id].as_u64(), Some(2));
    let b_private = p.player_view(&b).unwrap().game_private;
    assert_eq!(b_private["scored_questions"][0]["points"], json!(2));
    assert!(public.game_public.get("scored_questions").is_none());
}

#[test]
fn host_closes_empty_then_can_advance() {
    let path = db();
    seed(&path, 12);
    let (p, _, host, _, _) = three_players(path);
    p.start_match(&host).unwrap();
    let first = p.player_view(&host).unwrap().public.game_public["question_id"].clone();
    p.submit_action(&host, ACTION_CLOSE_VOTING, &json!({}))
        .unwrap();
    let view = p.player_view(&host).unwrap();
    assert_eq!(view.public.game_public["stage"], "reveal");
    assert!(view.public.game_public["round_leaders"]
        .as_array()
        .unwrap()
        .is_empty());
    p.submit_action(&host, ACTION_NEXT_ROUND, &json!({}))
        .unwrap();
    let second = p.player_view(&host).unwrap().public.game_public["question_id"].clone();
    assert_ne!(first, second);
}

#[test]
fn end_mid_vote_keeps_question_used_on_restart() {
    let path = db();
    seed(&path, 12);
    let (p, _, host, _, _) = three_players(path);
    p.start_match(&host).unwrap();
    let first = p.player_view(&host).unwrap().public.game_public["question_id"]
        .as_i64()
        .unwrap();
    p.end_match(&host).unwrap();
    assert_eq!(
        p.player_view(&host).unwrap().public.phase,
        PlatformPhase::Results
    );
    p.restart_match(&host).unwrap();
    let second = p.player_view(&host).unwrap().public.game_public["question_id"]
        .as_i64()
        .unwrap();
    assert_ne!(first, second);
}

#[test]
fn guest_cannot_close_voting() {
    let path = db();
    seed(&path, 12);
    let (p, _, host, guest, _) = three_players(path);
    p.start_match(&host).unwrap();
    let err = p
        .submit_action(&guest, ACTION_CLOSE_VOTING, &json!({}))
        .unwrap_err();
    assert!(matches!(err, CoreError::NotHost));
}

#[test]
fn closed_room_keeps_results_for_ranking() {
    let path = db();
    seed(&path, 12);
    let (p, code, host, b, _) = three_players(path);
    p.start_match(&host).unwrap();
    p.end_match(&host).unwrap();
    p.close_room(&host).unwrap();
    let public = p.public_view(&code).unwrap();
    assert_eq!(public.phase, PlatformPhase::Closed);
    assert!(public.results.is_some());
    let guest = p.player_view(&b).unwrap();
    assert_eq!(guest.public.phase, PlatformPhase::Closed);
    assert!(guest.game_private.get("scored_questions").is_some());
}
