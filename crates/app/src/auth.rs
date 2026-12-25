use crate::i18n::{Key, Lang, t};
use leptos::{prelude::*, task::spawn_local};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Account {
    pub enabled: bool,
    /// Email codes need custom SMTP in Supabase, so they stay hidden until AUTH_EMAIL is set.
    pub email_codes: bool,
    pub email: Option<String>,
}

impl Account {
    pub fn needs_sign_in(&self) -> bool {
        self.enabled && self.email.is_none()
    }
}

#[server]
pub async fn auth_status() -> Result<Account, ServerFnError> {
    let Some(cfg) = ssr::config() else {
        return Ok(Account::default());
    };
    Ok(Account {
        enabled: true,
        email_codes: cfg.email_codes(),
        email: ssr::session(&cfg).await.map(|u| u.email),
    })
}

#[server]
pub async fn send_code(email: String) -> Result<(), ServerFnError> {
    let cfg = ssr::email_config()?;
    let email = ssr::clean_email(&email).ok_or_else(|| ServerFnError::new("bad email"))?;
    cfg.send_code(&email).await.map_err(ServerFnError::new)
}

#[server]
pub async fn verify_code(email: String, code: String) -> Result<(), ServerFnError> {
    let cfg = ssr::email_config()?;
    let email = ssr::clean_email(&email).ok_or_else(|| ServerFnError::new("bad email"))?;
    let code: String = code.chars().filter(char::is_ascii_digit).take(10).collect();
    let user = cfg
        .verify_code(&email, &code)
        .await
        .map_err(ServerFnError::new)?;
    ssr::set_cookie(cfg.session_cookie(&user));
    Ok(())
}

#[server]
pub async fn sign_out() -> Result<(), ServerFnError> {
    if let Some(cfg) = ssr::config() {
        ssr::set_cookie(cfg.cookie(ssr::SESSION, "", 0));
    }
    Ok(())
}

fn reload() {
    #[cfg(feature = "hydrate")]
    if let Some(w) = web_sys::window() {
        let _ = w.location().reload();
    }
}

#[component]
pub fn SignIn(auth: RwSignal<Account>, lang: RwSignal<Lang>) -> impl IntoView {
    let tx = move |k: Key| move || t(lang.get(), k);
    let email = RwSignal::new(String::new());
    let code = RwSignal::new(String::new());
    let sent = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<Key>);
    let failed_oauth = use_query_failed();

    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        let (e, c) = (email.get_untracked(), code.get_untracked());
        spawn_local(async move {
            if sent.get_untracked() {
                match verify_code(e, c).await {
                    Ok(()) => reload(),
                    Err(_) => error.set(Some(Key::CodeWrong)),
                }
            } else {
                match send_code(e).await {
                    Ok(()) => sent.set(true),
                    Err(_) => error.set(Some(Key::EmailFailed)),
                }
            }
            busy.set(false);
        });
    };

    view! {
        <section class="panel join signin">
            <img class="join-face" src="/cast/you.webp" alt=""/>
            <h1>{tx(Key::SignInTitle)}</h1>
            <p>{tx(Key::SignInBody)}</p>
            {move || failed_oauth.then(|| view! { <p class="signin-error">{tx(Key::SignInFailed)}</p> })}
            <div class="signin-providers">
                <a class="provider" href="/auth/google" rel="external">{tx(Key::WithGoogle)}</a>
                <a class="provider" href="/auth/discord" rel="external">{tx(Key::WithDiscord)}</a>
            </div>
            <Show when=move || auth.get().email_codes>
            <p class="signin-or"><span>{tx(Key::OrEmail)}</span></p>
            <form on:submit=submit>
                <label>
                    <span>{tx(Key::EmailLabel)}</span>
                    <input type="email" required maxlength="254" autocomplete="email"
                        prop:value=email prop:readonly=sent
                        on:input=move |ev| email.set(event_target_value(&ev))/>
                </label>
                {move || sent.get().then(|| view! {
                    <p class="hint">{tx(Key::CodeSent)}</p>
                    <label>
                        <span>{tx(Key::CodeLabel)}</span>
                        <input type="text" inputmode="numeric" autocomplete="one-time-code" maxlength="10" required
                            prop:value=code on:input=move |ev| code.set(event_target_value(&ev))/>
                    </label>
                })}
                {move || error.get().map(|k| view! { <p class="signin-error">{move || t(lang.get(), k)}</p> })}
                <button type="submit" class="primary" disabled=busy>
                    {move || t(lang.get(), if sent.get() { Key::VerifyCode } else { Key::SendCode })}
                </button>
            </form>
            </Show>
            <p class="signin-privacy"><a href="/privacy" rel="external">{tx(Key::Privacy)}</a></p>
        </section>
    }
}

fn use_query_failed() -> bool {
    #[cfg(feature = "hydrate")]
    return web_sys::window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|q| q.contains("signin=failed"));
    #[cfg(not(feature = "hydrate"))]
    false
}

#[component]
pub fn SignOut(auth: RwSignal<Account>, lang: RwSignal<Lang>) -> impl IntoView {
    move || {
        auth.get().email.map(|email| {
            view! {
                <p class="account">
                    <span>{email}</span>
                    <button type="button" on:click=move |_| spawn_local(async move {
                        let _ = sign_out().await;
                        reload();
                    })>{move || t(lang.get(), Key::SignOut)}</button>
                </p>
            }
        })
    }
}

#[cfg(feature = "ssr")]
pub mod ssr {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
    use hmac::{Hmac, KeyInit, Mac};
    use leptos::prelude::*;
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};
    use std::{
        sync::Arc,
        time::{Duration, SystemTime, UNIX_EPOCH},
    };

    pub const SESSION: &str = "ctc_session";
    pub const PKCE: &str = "ctc_pkce";
    pub const ACCOUNT_PREFIX: &str = "u-";
    const SESSION_SECS: u64 = 30 * 24 * 3600;
    pub const PROVIDERS: [&str; 2] = ["google", "discord"];

    pub type Auth = Option<Arc<AuthConfig>>;

    pub struct AuthConfig {
        supabase: String,
        key: String,
        site: String,
        secret: Vec<u8>,
        secure: bool,
        email_codes: bool,
        http: reqwest::Client,
    }

    pub struct User {
        pub id: String,
        pub email: String,
    }

    impl User {
        pub fn player_id(&self) -> String {
            format!("{ACCOUNT_PREFIX}{}", self.id)
        }
    }

    fn now() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }

    /// A setting, without the stray spaces a copy and paste can bring.
    fn var(k: &str) -> Option<String> {
        let v = std::env::var(k).ok()?.trim().to_owned();
        (!v.is_empty()).then_some(v)
    }

    impl AuthConfig {
        /// The settings that keep accounts off, by name only: their values are never printed.
        pub fn missing() -> Vec<&'static str> {
            let mut out: Vec<_> = ["SUPABASE_URL", "SUPABASE_PUBLISHABLE_KEY"]
                .into_iter()
                .filter(|k| var(k).is_none())
                .collect();
            match var("SESSION_SECRET") {
                None => out.push("SESSION_SECRET"),
                Some(s) if s.len() < 32 => out.push("SESSION_SECRET (32 characters or more)"),
                Some(_) => {}
            }
            out
        }

        /// Accounts are on only when Supabase and a session secret of 32+ characters are configured.
        pub fn from_env() -> Option<Self> {
            let supabase = var("SUPABASE_URL")?.trim_end_matches('/').to_owned();
            let key = var("SUPABASE_PUBLISHABLE_KEY")?;
            let secret = var("SESSION_SECRET").filter(|s| s.len() >= 32)?;
            let site = var("SITE_URL")
                .or_else(|| var("RENDER_EXTERNAL_URL"))
                .unwrap_or_else(|| "http://127.0.0.1:3000".into())
                .trim_end_matches('/')
                .to_owned();
            Some(Self {
                secure: site.starts_with("https://"),
                email_codes: var("AUTH_EMAIL")
                    .is_some_and(|v| matches!(v.trim(), "1" | "true" | "on")),
                http: reqwest::Client::builder()
                    .timeout(Duration::from_secs(10))
                    .build()
                    .ok()?,
                supabase,
                key,
                site,
                secret: secret.into_bytes(),
            })
        }

        pub fn email_codes(&self) -> bool {
            self.email_codes
        }

        pub fn authorize_url(&self, provider: &str, challenge: &str) -> String {
            let callback = format!("{}/auth/callback", self.site);
            reqwest::Url::parse_with_params(
                &format!("{}/auth/v1/authorize", self.supabase),
                [
                    ("provider", provider),
                    ("redirect_to", &callback),
                    ("code_challenge", challenge),
                    ("code_challenge_method", "s256"),
                ],
            )
            .map(String::from)
            .unwrap_or_default()
        }

        async fn post(&self, path: &str, body: Value) -> Result<Value, String> {
            let res = self
                .http
                .post(format!("{}/auth/v1/{path}", self.supabase))
                .header("apikey", &self.key)
                .json(&body)
                .send()
                .await
                .map_err(|e| e.to_string())?;
            let ok = res.status().is_success();
            let v: Value = res.json().await.unwrap_or_default();
            if ok {
                return Ok(v);
            }
            Err(["msg", "error_description", "message"]
                .iter()
                .find_map(|k| v[k].as_str())
                .unwrap_or("sign-in failed")
                .to_owned())
        }

        pub async fn send_code(&self, email: &str) -> Result<(), String> {
            self.post("otp", json!({ "email": email, "create_user": true }))
                .await
                .map(drop)
        }

        pub async fn verify_code(&self, email: &str, code: &str) -> Result<User, String> {
            user_of(
                self.post(
                    "verify",
                    json!({ "type": "email", "email": email, "token": code }),
                )
                .await?,
            )
        }

        pub async fn exchange(&self, code: &str, verifier: &str) -> Result<User, String> {
            user_of(
                self.post(
                    "token?grant_type=pkce",
                    json!({ "auth_code": code, "code_verifier": verifier }),
                )
                .await?,
            )
        }

        pub fn cookie(&self, name: &str, value: &str, max_age: u64) -> String {
            let secure = if self.secure { "; Secure" } else { "" };
            format!("{name}={value}; Path=/; Max-Age={max_age}; HttpOnly; SameSite=Lax{secure}")
        }

        fn mac(&self) -> Hmac<Sha256> {
            Hmac::<Sha256>::new_from_slice(&self.secret).expect("HMAC takes any key length")
        }

        pub fn session_cookie(&self, user: &User) -> String {
            let body = format!(
                "{}.{}.{}",
                user.id,
                now() + SESSION_SECS,
                B64.encode(&user.email)
            );
            let mut mac = self.mac();
            mac.update(body.as_bytes());
            let sig = B64.encode(mac.finalize().into_bytes());
            self.cookie(SESSION, &format!("{body}.{sig}"), SESSION_SECS)
        }

        pub fn read_session(&self, cookies: &str) -> Option<User> {
            let (body, sig) = cookie_value(cookies, SESSION)?.rsplit_once('.')?;
            let mut mac = self.mac();
            mac.update(body.as_bytes());
            mac.verify_slice(&B64.decode(sig).ok()?).ok()?;
            let mut parts = body.splitn(3, '.');
            let id = parts.next()?.to_owned();
            if parts.next()?.parse::<u64>().ok()? < now() {
                return None;
            }
            let email = String::from_utf8(B64.decode(parts.next()?).ok()?).ok()?;
            Some(User { id, email })
        }
    }

    fn user_of(v: Value) -> Result<User, String> {
        let u = &v["user"];
        let id = u["id"].as_str().ok_or("no user in the answer")?;
        if !engine::valid_id(&format!("{ACCOUNT_PREFIX}{id}")) {
            return Err("unexpected user id".into());
        }
        Ok(User {
            id: id.to_owned(),
            email: u["email"].as_str().unwrap_or_default().to_owned(),
        })
    }

    /// PKCE verifier and its S256 challenge.
    pub fn pkce_pair() -> (String, String) {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).expect("the OS has a random source");
        let verifier = B64.encode(bytes);
        let challenge = B64.encode(Sha256::digest(verifier.as_bytes()));
        (verifier, challenge)
    }

    pub fn cookie_value<'a>(cookies: &'a str, name: &str) -> Option<&'a str> {
        cookies
            .split(';')
            .find_map(|kv| kv.trim().strip_prefix(name)?.strip_prefix('='))
            .filter(|v| !v.is_empty())
    }

    pub fn clean_email(email: &str) -> Option<String> {
        let e = email.trim().to_lowercase();
        let (user, domain) = e.split_once('@')?;
        (e.len() <= 254
            && !user.is_empty()
            && domain.contains('.')
            && !e.contains(char::is_whitespace))
        .then_some(e)
    }

    pub fn config() -> Auth {
        use_context::<Auth>().flatten()
    }

    pub fn email_config() -> Result<Arc<AuthConfig>, ServerFnError> {
        config()
            .filter(|c| c.email_codes)
            .ok_or_else(|| ServerFnError::new("email sign-in is off"))
    }

    pub async fn session(cfg: &AuthConfig) -> Option<User> {
        let headers: http::HeaderMap = leptos_axum::extract().await.ok()?;
        cfg.read_session(headers.get(http::header::COOKIE)?.to_str().ok()?)
    }

    pub fn set_cookie(value: String) {
        if let (Some(res), Ok(v)) = (
            use_context::<leptos_axum::ResponseOptions>(),
            http::HeaderValue::from_str(&value),
        ) {
            res.append_header(http::header::SET_COOKIE, v);
        }
    }

    /// With accounts on, the player is whoever the session cookie says; the id the browser sends is ignored.
    pub async fn player_id(client: String) -> Result<String, ServerFnError> {
        match config() {
            None => Ok(client),
            Some(cfg) => session(&cfg)
                .await
                .map(|u| u.player_id())
                .ok_or_else(|| ServerFnError::new("SignIn")),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn cfg() -> AuthConfig {
            AuthConfig {
                supabase: "https://x.supabase.co".into(),
                key: "k".into(),
                site: "https://game.example".into(),
                secret: b"0123456789abcdef0123456789abcdef".to_vec(),
                secure: true,
                email_codes: false,
                http: reqwest::Client::new(),
            }
        }

        fn value(set_cookie: &str) -> String {
            set_cookie.split(';').next().unwrap().to_owned()
        }

        #[test]
        fn session_round_trips_and_rejects_tampering() {
            let c = cfg();
            let user = User {
                id: "6f1c2a9e-1111-2222-3333-444455556666".into(),
                email: "pops@example.com".into(),
            };
            let cookie = value(&c.session_cookie(&user));
            let back = c.read_session(&format!("other=1; {cookie}")).unwrap();
            assert_eq!(back.id, user.id);
            assert_eq!(back.email, user.email);

            let forged = cookie.replacen("6f1c", "7f1c", 1);
            assert!(c.read_session(&forged).is_none());
            assert!(c.read_session("ctc_session=").is_none());
            assert!(c.session_cookie(&user).contains("HttpOnly"));
            assert!(c.session_cookie(&user).contains("Secure"));
        }

        #[test]
        fn pkce_challenge_matches_verifier() {
            let (v, ch) = pkce_pair();
            assert_eq!(ch, B64.encode(Sha256::digest(v.as_bytes())));
            assert!(
                cfg()
                    .authorize_url("google", &ch)
                    .contains("code_challenge_method=s256")
            );
        }

        #[test]
        fn emails_are_checked() {
            assert_eq!(
                clean_email(" Pops@Example.com ").as_deref(),
                Some("pops@example.com")
            );
            assert!(clean_email("no-at-sign").is_none());
            assert!(clean_email("a b@c.d").is_none());
        }
    }
}
