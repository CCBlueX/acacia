//! Java Edition sign-in: an XSTS token for Minecraft services becomes a Java access token and profile.

use reqwest::header::CONTENT_TYPE;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::account::Account;
use super::client::AuthClient;
use super::http::Http;
use super::tokens::CachedTokens;
use super::xbox::XboxToken;
use crate::jwt::now_unix;
use crate::{Error, Result};

pub const JAVA_RELYING_PARTY: &str = "rp://api.minecraftservices.com/";
const JOIN: &str = "https://sessionserver.mojang.com/session/minecraft/join";

/// A signed-in Java Edition player.
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JavaProfile {
    pub access_token: String,
    /// Undashed, as the session server wants it.
    pub uuid: String,
    pub name: String,
    /// Unix seconds.
    pub expires_at: i64,
}

impl JavaProfile {
    fn is_valid(&self) -> bool {
        self.expires_at - 60 > now_unix()
    }
}

impl std::fmt::Debug for JavaProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JavaProfile")
            .field("uuid", &self.uuid)
            .field("name", &self.name)
            .field("expires_at", &self.expires_at)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
struct Login {
    access_token: String,
    expires_in: i64,
}

#[derive(Deserialize)]
struct Profile {
    id: String,
    name: String,
}

async fn profile(http: &Http, xsts: &XboxToken) -> Result<JavaProfile> {
    let body = json!({ "identityToken": xsts.authorization() }).to_string();
    let ep = &http.endpoints;
    let login: Login = http.json(http.client.post(&ep.java_login).header(CONTENT_TYPE, "application/json").body(body), &ep.java_login).await?;
    let p: Profile = http.json(http.client.get(&ep.java_profile).bearer_auth(&login.access_token), &ep.java_profile).await?;
    Ok(JavaProfile { access_token: login.access_token, uuid: p.id, name: p.name, expires_at: now_unix() + login.expires_in })
}

impl AuthClient {
    pub async fn java_profile_with(&self, state: &mut CachedTokens) -> Result<JavaProfile> {
        if let Some(p) = state.java_profile.clone().filter(JavaProfile::is_valid) {
            return Ok(p);
        }
        let xsts = self.xsts_with(state, JAVA_RELYING_PARTY).await?;
        let p = profile(self.http(), &xsts).await?;
        state.java_profile = Some(p.clone());
        Ok(p)
    }
}

impl Account {
    /// The account's Java profile. The account must be signed in under [`Title::NintendoSwitch`]: Minecraft services
    /// refuses the Android title with HTTP 403. Fails with HTTP 404 from the profile endpoint without Java Edition.
    ///
    /// [`Title::NintendoSwitch`]: super::Title::NintendoSwitch
    pub async fn java_profile(&self) -> Result<JavaProfile> {
        self.with_tokens(async |t| self.client().java_profile_with(t).await).await
    }

    /// Tells the session server this player is joining the server identified by `server_hash`.
    pub async fn join_java_session(&self, player: &JavaProfile, server_hash: &str) -> Result<()> {
        let body = json!({ "accessToken": player.access_token, "selectedProfile": player.uuid, "serverId": server_hash }).to_string();
        let resp = self.client().http().client.post(JOIN).header(CONTENT_TYPE, "application/json").body(body).send().await?;
        let status = resp.status();
        if status.is_success() {
            return Ok(());
        }
        let body = super::http::read_body(resp, JOIN).await.unwrap_or_default();
        Err(Error::Status { endpoint: JOIN.into(), status: status.as_u16(), body: super::http::summary(&body) })
    }
}
