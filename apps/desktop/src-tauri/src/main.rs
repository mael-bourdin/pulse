//! PULSE sur le bureau (ADR-02) : une fenêtre qui charge le site servi par `pulse-api`.
//!
//! Même origine que le navigateur, donc même cookie de session. Aucune commande Rust n'est
//! exposée au site et la capability `main` ne donne aucune permission native.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Url, WebviewUrl, WebviewWindowBuilder};

/// Adresse par défaut : Vite de `make dev`.
const LOCAL: &str = "http://localhost:5173";

/// `PULSE_URL` au lancement, sinon celle fixée à la compilation du `.app`, sinon le local.
fn pulse_url() -> Result<Url, String> {
    let text = std::env::var("PULSE_URL")
        .ok()
        .or_else(|| option_env!("PULSE_URL").map(String::from))
        .unwrap_or_else(|| LOCAL.into());
    parse_url(&text)
}

/// Seules les adresses http et https sont chargées : pas de `file:` ni d'autre schéma.
fn parse_url(text: &str) -> Result<Url, String> {
    let url = Url::parse(text).map_err(|e| format!("PULSE_URL invalide ({text}) : {e}"))?;
    match url.scheme() {
        "http" | "https" => Ok(url),
        other => Err(format!(
            "PULSE_URL doit commencer par http ou https, pas {other}"
        )),
    }
}

fn main() {
    let url = match pulse_url() {
        Ok(url) => url,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    };
    tauri::Builder::default()
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url.clone()))
                .title("PULSE")
                .inner_size(1280.0, 820.0)
                .min_inner_size(360.0, 640.0)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| {
            eprintln!("PULSE n'a pas pu démarrer : {e}");
            std::process::exit(1);
        });
}

#[cfg(test)]
mod tests {
    use super::{LOCAL, parse_url};

    #[test]
    fn adresses_http_et_https_acceptees() {
        assert_eq!(parse_url(LOCAL).unwrap().as_str(), "http://localhost:5173/");
        assert!(parse_url("https://pulse.up.railway.app").is_ok());
    }

    #[test]
    fn autres_schemas_et_textes_refuses() {
        assert!(parse_url("file:///etc/passwd").is_err());
        assert!(parse_url("javascript:alert(1)").is_err());
        assert!(parse_url("pulse").is_err());
    }
}
