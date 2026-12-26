pub fn token_key(code: &str) -> String {
    format!("party.token.{code}")
}

pub fn save_token(code: &str, token: &str) {
    #[cfg(not(feature = "ssr"))]
    {
        use leptos::prelude::*;
        if let Ok(Some(storage)) = window().local_storage() {
            let _ = storage.set_item(&token_key(code), token);
        }
    }
    #[cfg(feature = "ssr")]
    {
        let _ = (code, token);
    }
}

pub fn load_token(code: &str) -> Option<String> {
    #[cfg(not(feature = "ssr"))]
    {
        use leptos::prelude::*;
        return window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|storage| storage.get_item(&token_key(code)).ok().flatten());
    }
    #[cfg(feature = "ssr")]
    {
        let _ = code;
        None
    }
}

pub fn ws_url(path_and_query: &str) -> Option<String> {
    #[cfg(not(feature = "ssr"))]
    {
        use leptos::prelude::*;
        let loc = window().location();
        let protocol = loc.protocol().ok()?;
        let host = loc.host().ok()?;
        let ws = if protocol == "https:" { "wss:" } else { "ws:" };
        return Some(format!("{ws}//{host}{path_and_query}"));
    }
    #[cfg(feature = "ssr")]
    {
        let _ = path_and_query;
        None
    }
}
