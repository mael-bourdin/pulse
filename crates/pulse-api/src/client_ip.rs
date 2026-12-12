//! IP du client pour la limite de connexion (F1-R30, ADR-16).
//!
//! Pas de `SmartIpKeyExtractor` : il prend la première entrée de `X-Forwarded-For`, que le
//! client écrit lui-même, et un faux en-tête suffirait à contourner la limite.

use std::net::{IpAddr, SocketAddr};

use axum::extract::ConnectInfo;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::Request;
use tower_governor::GovernorError;
use tower_governor::key_extractor::KeyExtractor;

#[derive(Clone, Copy)]
pub struct ClientIp {
    /// `TRUST_PROXY` : derrière le proxy de Railway, qui remplit `X-Real-IP`.
    pub trust_proxy: bool,
}

impl KeyExtractor for ClientIp {
    type Key = IpAddr;

    fn extract<T>(&self, request: &Request<T>) -> Result<IpAddr, GovernorError> {
        // `X-Forwarded-For` n'est jamais lu.
        let real_ip = self
            .trust_proxy
            .then(|| request.headers().get("x-real-ip"))
            .flatten()
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse().ok());
        // Repli : IP de la connexion TCP. `ConnectInfo` n'existe que si le serveur est lancé
        // avec `into_make_service_with_connect_info` ; dans les tests `oneshot`, c'est la
        // couche `MockConnectInfo` qui la fournit.
        let extensions = request.extensions();
        real_ip
            .or_else(|| {
                extensions
                    .get::<ConnectInfo<SocketAddr>>()
                    .map(|c| c.0.ip())
            })
            .or_else(|| {
                extensions
                    .get::<MockConnectInfo<SocketAddr>>()
                    .map(|c| c.0.ip())
            })
            .ok_or(GovernorError::UnableToExtractKey)
    }
}
