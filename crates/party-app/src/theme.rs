pub const HOME_TITLE: &str = "Jogos";
pub const HOME_SUBTITLE: &str = "Ink Jogos para animar os roles";
pub const APP_LOGO_SRC: &str = "/inkgames_logo.png";
pub const APP_LOGO_ALT: &str = "InkGames";
pub const LINK_COLOR: &str = "#7EB6FF";
pub const BUTTON_COLOR: &str = "#175daf";
pub const BACKGROUND_COLOR: &str = "#121015";

pub fn game_icon_src(path: &str) -> &'static str {
    match path {
        "amigos-de-merda" => "/sociosmerda_logo.png",
        _ => APP_LOGO_SRC,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn crate_file(rel: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
    }

    #[test]
    fn home_copy_matches_contract() {
        assert_eq!(HOME_TITLE, "Jogos");
        assert_eq!(HOME_SUBTITLE, "Ink Jogos para animar os roles");
    }

    #[test]
    fn socios_card_uses_game_logo() {
        assert_eq!(game_icon_src("amigos-de-merda"), "/sociosmerda_logo.png");
    }

    #[test]
    fn unknown_game_inherits_app_logo() {
        assert_eq!(game_icon_src("jogo-novo"), APP_LOGO_SRC);
    }

    #[test]
    fn stylesheet_centralizes_theme_tokens() {
        let css = std::fs::read_to_string(crate_file("style/main.css")).unwrap();
        assert!(css.contains(BACKGROUND_COLOR), "fundo escuro");
        assert!(css.contains(LINK_COLOR), "links azul claro");
        assert!(css.contains(BUTTON_COLOR), "botões azuis");
        assert!(css.contains("justify-content: center"), "logo centralizada");
        assert!(css.contains(".game-icon"), "card com imagem");
        assert!(!css.contains("#e85d4c"), "botão antigo removido");
        assert!(!css.contains("#ffb347"), "link antigo removido");
    }

    #[test]
    fn public_logos_are_in_the_app() {
        assert!(crate_file("public/inkgames_logo.png").is_file());
        assert!(crate_file("public/sociosmerda_logo.png").is_file());
    }
}
