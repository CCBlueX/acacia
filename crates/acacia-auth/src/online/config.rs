use std::time::Duration;

/// The Xbox title the login impersonates. Values from gophertunnel `auth.AndroidConfig` /
/// `auth.NintendoConfig` (client IDs match prismarine-auth `Titles.js`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Title {
    /// Minecraft for Android. gophertunnel's default; the Mojang chain's `titleId` is 1739947436.
    #[default]
    Android,
    /// Minecraft for Nintendo Switch (prismarine-auth / bedrock-protocol default).
    NintendoSwitch,
}

impl Title {
    /// MSA OAuth client ID (also the SISU `AppId`).
    pub fn client_id(self) -> &'static str {
        match self {
            Title::Android => "0000000048183522",
            Title::NintendoSwitch => "00000000441cc96b",
        }
    }

    pub fn title_id(self) -> u64 {
        match self {
            Title::Android => 1_739_947_436,
            Title::NintendoSwitch => 2_047_319_603,
        }
    }

    /// `User-Agent` for live.com refresh and Xbox auth requests.
    pub fn user_agent(self) -> &'static str {
        match self {
            Title::Android => "XAL Android 2025.04.20250326.000",
            Title::NintendoSwitch => "XAL",
        }
    }

    /// `(DeviceType, Version)` for the device token request.
    pub fn device(self) -> (&'static str, &'static str) {
        match self {
            Title::Android => ("Android", "13"),
            Title::NintendoSwitch => ("Nintendo", "0.0.0"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub title: Title,
    /// Proxy URL for every auth request (`http://`, `https://`, or `socks5://` with the `socks`
    /// feature).
    pub proxy: Option<String>,
    pub timeout: Duration,
    /// Game version sent to discovery, `Client-Version` and session/start.
    pub game_version: String,
    pub endpoints: Endpoints,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            title: Title::default(),
            proxy: None,
            timeout: Duration::from_secs(30),
            game_version: GAME_VERSION.into(),
            endpoints: Endpoints::default(),
        }
    }
}

/// The current vanilla release on protocol 2225; keep equal to acacia-proto's `GAME_VERSION`
/// (tools/codegen/data/version.json).
pub const GAME_VERSION: &str = "1.26.60";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoints {
    pub live_device_code: String,
    pub live_token: String,
    pub device_auth: String,
    pub title_auth: String,
    pub user_auth: String,
    pub sisu_authorize: String,
    pub xsts_authorize: String,
    pub nsal_titles: String,
    pub mojang_chain: String,
    pub discovery: String,
    pub playfab: Option<String>,
    pub java_login: String,
    pub java_profile: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        Self {
            live_device_code: endpoints::LIVE_DEVICE_CODE.into(),
            live_token: endpoints::LIVE_TOKEN.into(),
            device_auth: endpoints::DEVICE_AUTH.into(),
            title_auth: endpoints::TITLE_AUTH.into(),
            user_auth: endpoints::USER_AUTH.into(),
            sisu_authorize: endpoints::SISU_AUTHORIZE.into(),
            xsts_authorize: endpoints::XSTS_AUTHORIZE.into(),
            nsal_titles: endpoints::NSAL_TITLES.into(),
            mojang_chain: endpoints::MOJANG_CHAIN.into(),
            discovery: endpoints::DISCOVERY.into(),
            playfab: None,
            java_login: endpoints::JAVA_LOGIN.into(),
            java_profile: endpoints::JAVA_PROFILE.into(),
        }
    }
}

pub(crate) mod endpoints {
    pub const LIVE_DEVICE_CODE: &str = "https://login.live.com/oauth20_connect.srf";
    pub const LIVE_TOKEN: &str = "https://login.live.com/oauth20_token.srf";
    pub const LIVE_SCOPE: &str = "service::user.auth.xboxlive.com::MBI_SSL";
    pub const DEVICE_AUTH: &str = "https://device.auth.xboxlive.com/device/authenticate";
    pub const TITLE_AUTH: &str = "https://title.auth.xboxlive.com/title/authenticate";
    pub const USER_AUTH: &str = "https://user.auth.xboxlive.com/user/authenticate";
    pub const SISU_AUTHORIZE: &str = "https://sisu.xboxlive.com/authorize";
    pub const XSTS_AUTHORIZE: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
    pub const NSAL_TITLES: &str = "https://title.mgt.xboxlive.com/titles";
    pub const MOJANG_CHAIN: &str = "https://multiplayer.minecraft.net/authentication";
    pub const DISCOVERY: &str =
        "https://client.discovery.minecraft-services.net/api/v1.0/discovery/MinecraftPE/builds";

    pub const RP_XBOXLIVE: &str = "http://xboxlive.com";
    /// Fallbacks when NSAL resolution fails (prismarine-auth / default NSAL title values).
    pub const RP_MULTIPLAYER_FALLBACK: &str = "https://multiplayer.minecraft.net/";
    pub const RP_PLAYFAB_FALLBACK: &str = "http://playfab.xboxlive.com/";

    /// User-Agent gophertunnel sends to *.minecraft-services.net (libHttpClient).
    pub const SERVICES_USER_AGENT: &str = "libhttpclient/1.0.0.0";
    pub const JAVA_LOGIN: &str = "https://api.minecraftservices.com/authentication/login_with_xbox";
    pub const JAVA_PROFILE: &str = "https://api.minecraftservices.com/minecraft/profile";
}
