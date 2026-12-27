use party_types::{PlatformPhase, PlayerPublic};
use serde_json::Value;

use amigos_de_merda::engine::{ACTION_CLOSE_VOTING, ACTION_NEXT_ROUND, ACTION_VOTE};

pub const REVEAL_HOLD_MS: u64 = 2000;
pub const SOCIOS_PATH: &str = "amigos-de-merda";

pub fn is_socios_landing(path: &str) -> bool {
    path == SOCIOS_PATH
}

pub fn landing_shows_player_range(path: &str) -> bool {
    !is_socios_landing(path)
}

pub fn landing_section_order(path: &str) -> Vec<&'static str> {
    if is_socios_landing(path) {
        vec!["join", "divider", "create"]
    } else {
        vec!["create", "join"]
    }
}

pub fn lobby_section_order(is_host: bool) -> Vec<&'static str> {
    if is_host {
        vec!["host_manage", "nickname", "players"]
    } else {
        vec!["nickname", "players"]
    }
}

pub fn show_host_manage(is_host: bool) -> bool {
    is_host
}

pub fn show_end_match(phase: &PlatformPhase) -> bool {
    *phase == PlatformPhase::Playing
}

pub fn is_vote_action(action_id: &str) -> bool {
    action_id == ACTION_VOTE
}

pub fn is_host_manage_action(action_id: &str, phase: &PlatformPhase) -> bool {
    match phase {
        PlatformPhase::Lobby => action_id == "platform:start" || action_id == "platform:close",
        PlatformPhase::Playing => {
            action_id == ACTION_CLOSE_VOTING
                || action_id == ACTION_NEXT_ROUND
                || action_id == "platform:end"
                || action_id == "platform:close"
        }
        PlatformPhase::Results => action_id == "platform:restart" || action_id == "platform:close",
        PlatformPhase::Closed => false,
    }
}

pub fn should_hold_reveal(
    stage: &str,
    pending: &[String],
    voted: &[String],
    player_count: usize,
) -> bool {
    stage == "reveal" && pending.is_empty() && player_count > 0 && voted.len() == player_count
}

pub fn reveal_round_key(game_public: &Value) -> i64 {
    game_public
        .get("question_id")
        .and_then(Value::as_i64)
        .or_else(|| game_public.get("round").and_then(Value::as_i64))
        .unwrap_or(0)
}

pub fn string_list(value: &Value) -> Vec<String> {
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

pub fn leader_names(leaders: &[String], players: &[PlayerPublic]) -> Vec<String> {
    leaders
        .iter()
        .map(|id| {
            players
                .iter()
                .find(|p| p.id == *id)
                .and_then(|p| p.nickname.clone())
                .unwrap_or_else(|| "(sem apelido)".into())
        })
        .collect()
}

pub fn leader_headline(leaders: &[String], players: &[PlayerPublic]) -> String {
    let names = leader_names(leaders, players);
    match names.len() {
        0 => "Ninguém liderou a rodada".into(),
        1 => format!("Mais votado: {}", names[0]),
        _ => format!("Mais votados: {}", names.join(", ")),
    }
}

pub fn public_hides_vote_targets(game_public: &Value) -> bool {
    let encoded = game_public.to_string();
    game_public.get("votes").is_none()
        && game_public.get("choices").is_none()
        && !encoded.contains("target_id")
}

#[cfg(test)]
mod tests {
    use super::*;
    use party_types::PlayerPublic;
    use serde_json::json;

    fn player(id: &str, nick: &str) -> PlayerPublic {
        PlayerPublic {
            id: id.into(),
            nickname: Some(nick.into()),
            is_host: id == "a",
            connected: true,
        }
    }

    #[test]
    fn socios_landing_joins_first_then_divider_then_create() {
        assert_eq!(
            landing_section_order(SOCIOS_PATH),
            vec!["join", "divider", "create"]
        );
        assert!(!landing_shows_player_range(SOCIOS_PATH));
    }

    #[test]
    fn lobby_order_is_manage_then_nickname_then_players() {
        assert_eq!(
            lobby_section_order(true),
            vec!["host_manage", "nickname", "players"]
        );
        assert_eq!(lobby_section_order(false), vec!["nickname", "players"]);
        assert!(show_host_manage(true));
        assert!(!show_host_manage(false));
    }

    #[test]
    fn end_match_only_after_start() {
        assert!(!show_end_match(&PlatformPhase::Lobby));
        assert!(show_end_match(&PlatformPhase::Playing));
        assert!(!is_host_manage_action(
            "platform:end",
            &PlatformPhase::Lobby
        ));
        assert!(is_host_manage_action(
            "platform:end",
            &PlatformPhase::Playing
        ));
        assert!(is_host_manage_action(
            "platform:start",
            &PlatformPhase::Lobby
        ));
        assert!(is_vote_action(ACTION_VOTE));
        assert!(!is_host_manage_action(ACTION_VOTE, &PlatformPhase::Playing));
        assert!(is_host_manage_action(
            ACTION_CLOSE_VOTING,
            &PlatformPhase::Playing
        ));
    }

    #[test]
    fn hold_reveal_only_when_everyone_voted() {
        let voted = vec!["a".into(), "b".into()];
        assert!(should_hold_reveal("reveal", &[], &voted, 2));
        assert!(!should_hold_reveal(
            "reveal",
            &["b".into()],
            &["a".into()],
            2
        ));
        assert!(!should_hold_reveal("voting", &[], &voted, 2));
        assert_eq!(REVEAL_HOLD_MS, 2000);
    }

    #[test]
    fn leaders_highlight_ties() {
        let players = vec![player("a", "Ana"), player("b", "Bia"), player("c", "Caio")];
        assert_eq!(leader_headline(&["b".into()], &players), "Mais votado: Bia");
        assert_eq!(
            leader_headline(&["a".into(), "c".into()], &players),
            "Mais votados: Ana, Caio"
        );
        assert_eq!(leader_headline(&[], &players), "Ninguém liderou a rodada");
    }

    #[test]
    fn public_reveal_does_not_expose_who_voted_whom() {
        let public = json!({
            "stage": "reveal",
            "voted": ["a", "b"],
            "pending": [],
            "round_tally": { "a": 1, "b": 1 },
            "round_leaders": ["a", "b"]
        });
        assert!(public_hides_vote_targets(&public));
        let leaked = json!({
            "votes": { "a": "b" },
            "target_id": "b"
        });
        assert!(!public_hides_vote_targets(&leaked));
    }

    #[test]
    fn module_css_keeps_shell_and_adds_game_visuals() {
        let css = std::fs::read_to_string(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("style/main.css"),
        )
        .unwrap();
        assert!(css.contains("#121015"));
        assert!(css.contains("#175daf"));
        assert!(css.contains("#7EB6FF"));
        assert!(css.contains(".landing-divider"));
        assert!(css.contains(".host-manage"));
        assert!(css.contains(".score-card"));
        assert!(css.contains(".reveal-loading"));
        assert!(css.contains("@keyframes turn-in"));
        assert!(css.contains("@keyframes spin"));
    }

    #[test]
    fn socios_landing_markup_puts_join_before_create() {
        let src = std::fs::read_to_string(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/app.rs"),
        )
        .unwrap();
        let landing = src
            .split("if is_socios_landing(&path)")
            .nth(1)
            .expect("landing socios");
        let join_at = landing.find("landing-join").expect("seção entrar");
        let divider_at = landing.find("landing-divider").expect("divider");
        let create_at = landing.find("landing-create").expect("seção criar");
        assert!(join_at < divider_at && divider_at < create_at);
        let socios_block = landing.split("} else {").next().unwrap();
        assert!(!socios_block.contains("jogadores"));
        assert!(!socios_block.contains("min_players"));
    }
}
