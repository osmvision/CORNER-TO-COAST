use crate::i18n::{Key, Lang, t};
use leptos::{prelude::*, task::spawn_local};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Account {
    pub enabled: bool,
    /// Email codes need custom SMTP in Supabase, so they stay hidden until AUTH_EMAIL is set.
    pub email_codes: bool,
    pub email: Option<String>,
    /// Playing on a pass kept by this browser, without an account.
    pub guest: bool,
}

impl Account {
    pub fn needs_sign_in(&self) -> bool {
        self.enabled && !self.known()
    }

    /// The server knows who plays: a signed-in player or a guest.
    pub fn known(&self) -> bool {
        self.guest || self.email.is_some()
    }
}

/// Who the cookie names, for the page that opens.
#[cfg(feature = "ssr")]
pub async fn status() -> Account {
    let Some(cfg) = ssr::config() else {
        return Account::default();
    };
    let user = ssr::session(&cfg).await;
    let guest = user.as_ref().is_some_and(ssr::User::is_guest);
    Account {
        enabled: true,
        email_codes: cfg.email_codes(),
        email: user.filter(|u| !u.is_guest()).map(|u| u.email),
        guest,
    }
}

/// Hands out a guest pass: a random id signed by the server, with nothing to fill in.
#[server]
pub async fn play_as_guest() -> Result<(), ServerFnError> {
    let cfg = ssr::config().ok_or_else(|| ServerFnError::new("accounts are off"))?;
    if ssr::session(&cfg).await.is_none() {
        ssr::set_cookie(cfg.session_cookie(&ssr::User::guest()));
    }
    Ok(())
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
    if let Some(guest) = ssr::session(&cfg).await {
        ssr::bring_lives(&*crate::saves()?, &guest, &user)
            .await
            .map_err(ServerFnError::new)?;
    }
    ssr::set_cookie(cfg.session_cookie(&user));
    Ok(())
}

#[server]
pub async fn sign_out() -> Result<(), ServerFnError> {
    // A guest's pass is the only way back to their life: a tab left open must not throw it away.
    if let Some(cfg) = ssr::config()
        && !ssr::session(&cfg).await.is_some_and(|u| u.is_guest())
    {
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
    let trouble = sign_in_trouble();
    let guest_failed = RwSignal::new(false);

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
                    Err(e) if e.to_string().contains(FULL) => error.set(Some(Key::AccountFull)),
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

    let as_guest = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(None);
        spawn_local(async move {
            match play_as_guest().await {
                Ok(()) => auth.update(|a| a.guest = true),
                Err(_) => {
                    guest_failed.set(true);
                    busy.set(false);
                }
            }
        });
    };

    view! {
        <section class="panel join signin">
            <img class="join-face" src="/cast/you.webp" alt=""/>
            <h1>{tx(Key::SignInTitle)}</h1>
            <p>{tx(Key::SignInBody)}</p>
            {move || guest_failed.get().then(|| view! { <p class="signin-error" role="alert">{tx(Key::GuestFailed)}</p> })}
            {trouble.map(|k| view! { <p class="signin-error" role="alert">{tx(k)}</p> })}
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
            <p class="signin-or"><span>{tx(Key::Or)}</span></p>
            <button type="button" class="primary guest" disabled=busy on:click=as_guest>{tx(Key::PlayAsGuest)}</button>
            <p class="hint">{tx(Key::GuestHint)}</p>
            <p class="signin-privacy"><a href="/privacy" rel="external">{tx(Key::Privacy)}</a></p>
        </section>
    }
}

/// The error when a guest's lives do not fit in the account they sign in to.
pub const FULL: &str = "AccountFull";

/// What went wrong with the sign-in this page came back from, if anything did.
pub fn sign_in_trouble() -> Option<Key> {
    #[cfg(feature = "hydrate")]
    {
        let q = web_sys::window()?.location().search().ok()?;
        if q.contains("signin=failed") {
            return Some(Key::SignInFailed);
        }
        if q.contains("signin=full") {
            return Some(Key::AccountFull);
        }
    }
    None
}

#[component]
pub fn SignOut(auth: RwSignal<Account>, lang: RwSignal<Lang>) -> impl IntoView {
    move || {
        let a = auth.get();
        if a.guest {
            // No way out here: a guest who drops the pass drops the life with it.
            return Some(
                view! {
                    <div class="account guest">
                        <p>{move || t(lang.get(), Key::GuestNote)}</p>
                        <div class="signin-providers">
                            <a class="provider" href="/auth/google" rel="external">{move || t(lang.get(), Key::WithGoogle)}</a>
                            <a class="provider" href="/auth/discord" rel="external">{move || t(lang.get(), Key::WithDiscord)}</a>
                        </div>
                    </div>
                }
                .into_any(),
            );
        }
        a.email.map(|email| {
            view! {
                <p class="account">
                    <span>{email}</span>
                    <button type="button" on:click=move |_| spawn_local(async move {
                        let _ = sign_out().await;
                        reload();
                    })>{move || t(lang.get(), Key::SignOut)}</button>
                </p>
            }
            .into_any()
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
    /// Browsers keep a cookie 400 days at most; a guest's is renewed at each visit.
    const GUEST_SECS: u64 = 365 * 24 * 3600;
    const GUEST_PREFIX: &str = "guest-";
    pub const PROVIDERS: [&str; 2] = ["google", "discord"];

    pub type Auth = Option<Arc<AuthConfig>>;

    pub struct AuthConfig {
        supabase: String,
        key: String,
        site: String,
        secret: Vec<u8>,
        secure: bool,
        email_codes: bool,
        google: Option<Google>,
        http: reqwest::Client,
    }

    /// Our own Google client. With it Google names this site on its page, not Supabase's address.
    struct Google {
        id: String,
        secret: String,
    }

    pub struct User {
        pub id: String,
        pub email: String,
    }

    impl User {
        /// A new guest: Supabase ids are UUIDs, so no account can ever share this one.
        pub fn guest() -> Self {
            let mut bytes = [0u8; 16];
            getrandom::fill(&mut bytes).expect("the OS has a random source");
            let id: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            User {
                id: format!("{GUEST_PREFIX}{id}"),
                email: String::new(),
            }
        }

        pub fn is_guest(&self) -> bool {
            self.id.starts_with(GUEST_PREFIX)
        }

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

    /// The key that signs sessions. The one in `.env.example` is public, so it signs nothing.
    fn secret() -> Option<String> {
        var("SESSION_SECRET").filter(|s| s.len() >= 32 && !s.starts_with("change-me"))
    }

    /// The site's own address. One written for a computer at home means nothing on Render.
    fn site(own: Option<String>, render: Option<String>) -> String {
        let home = |s: &String| s.contains("127.0.0.1") || s.contains("localhost");
        own.filter(|s| render.is_none() || !home(s))
            .or(render)
            .unwrap_or_else(|| "http://127.0.0.1:3000".into())
            .trim_end_matches('/')
            .to_owned()
    }

    impl AuthConfig {
        /// The settings that keep accounts off, by name only: their values are never printed.
        pub fn missing() -> Vec<&'static str> {
            let mut out: Vec<_> = ["SUPABASE_URL", "SUPABASE_PUBLISHABLE_KEY"]
                .into_iter()
                .filter(|k| var(k).is_none())
                .collect();
            if secret().is_none() {
                out.push("SESSION_SECRET (32 characters or more, not the example's)");
            }
            out
        }

        /// Accounts are on only when Supabase and a session secret of 32+ characters are configured.
        pub fn from_env() -> Option<Self> {
            let supabase = var("SUPABASE_URL")?.trim_end_matches('/').to_owned();
            let key = var("SUPABASE_PUBLISHABLE_KEY")?;
            let secret = secret()?;
            let site = site(var("SITE_URL"), var("RENDER_EXTERNAL_URL"));
            Some(Self {
                secure: site.starts_with("https://"),
                email_codes: var("AUTH_EMAIL")
                    .is_some_and(|v| matches!(v.trim(), "1" | "true" | "on")),
                google: var("GOOGLE_CLIENT_ID")
                    .zip(var("GOOGLE_CLIENT_SECRET"))
                    .map(|(id, secret)| Google { id, secret }),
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

        fn google_callback(&self) -> String {
            format!("{}/auth/google/callback", self.site)
        }

        /// Where the browser goes to sign in. The verifier stays in a cookie: only marks of it leave.
        pub fn start_url(&self, provider: &str, verifier: &str) -> String {
            let challenge = challenge(verifier);
            let Some(google) = self.google.as_ref().filter(|_| provider == "google") else {
                return self.authorize_url(provider, &challenge);
            };
            reqwest::Url::parse_with_params(
                "https://accounts.google.com/o/oauth2/v2/auth",
                [
                    ("client_id", google.id.as_str()),
                    ("redirect_uri", &self.google_callback()),
                    ("response_type", "code"),
                    ("scope", "openid email profile"),
                    ("code_challenge", &challenge),
                    ("code_challenge_method", "S256"),
                    ("nonce", &nonce(verifier)),
                ],
            )
            .map(String::from)
            .unwrap_or_default()
        }

        fn authorize_url(&self, provider: &str, challenge: &str) -> String {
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

        /// Google's own code becomes a signed proof of who this is, and Supabase finds the account.
        pub async fn exchange_google(&self, code: &str, verifier: &str) -> Result<User, String> {
            let google = self.google.as_ref().ok_or("Google sign-in is not set up")?;
            let form = reqwest::Url::parse_with_params(
                "https://form.invalid",
                [
                    ("grant_type", "authorization_code"),
                    ("code", code),
                    ("code_verifier", verifier),
                    ("client_id", &google.id),
                    ("client_secret", &google.secret),
                    ("redirect_uri", &self.google_callback()),
                ],
            )
            .map_err(|e| e.to_string())?;
            let answer: Value = self
                .http
                .post("https://oauth2.googleapis.com/token")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(form.query().unwrap_or_default().to_owned())
                .send()
                .await
                .map_err(|e| e.to_string())?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let Some(id_token) = answer["id_token"].as_str() else {
                return Err(format!("Google refused: {}", answer["error"]));
            };
            user_of(
                self.post(
                    "token?grant_type=id_token",
                    json!({
                        "provider": "google",
                        "id_token": id_token,
                        "access_token": answer["access_token"],
                        "nonce": verifier,
                    }),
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
            let secs = if user.is_guest() {
                GUEST_SECS
            } else {
                SESSION_SECS
            };
            let body = format!("{}.{}.{}", user.id, now() + secs, B64.encode(&user.email));
            let mut mac = self.mac();
            mac.update(body.as_bytes());
            let sig = B64.encode(mac.finalize().into_bytes());
            self.cookie(SESSION, &format!("{body}.{sig}"), secs)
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

    /// A guest who signs in brings their lives along. Fails when the account has no room for them.
    pub async fn bring_lives(
        saves: &crate::saves::Saves,
        from: &User,
        to: &User,
    ) -> Result<(), String> {
        if !from.is_guest() || to.is_guest() {
            return Ok(());
        }
        if saves.adopt(&from.player_id(), &to.player_id()).await? {
            Ok(())
        } else {
            Err(super::FULL.into())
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

    /// A new PKCE verifier: only the browser that starts a sign-in can finish it.
    pub fn new_verifier() -> String {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).expect("the OS has a random source");
        B64.encode(bytes)
    }

    fn challenge(verifier: &str) -> String {
        B64.encode(Sha256::digest(verifier.as_bytes()))
    }

    /// What Google signs into its proof. Supabase hashes the verifier the same way to compare.
    fn nonce(verifier: &str) -> String {
        Sha256::digest(verifier.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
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

    /// Nothing else leads back to a guest's life, so each visit makes the pass last longer.
    pub async fn renew_guest() {
        if let Some(cfg) = config()
            && let Some(u) = session(&cfg).await.filter(User::is_guest)
        {
            set_cookie(cfg.session_cookie(&u));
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
                google: None,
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
        fn a_guest_pass_is_signed_unique_and_long() {
            let c = cfg();
            let (a, b) = (User::guest(), User::guest());
            assert_ne!(a.id, b.id);
            assert!(engine::valid_id(&a.player_id()));
            let set = c.session_cookie(&a);
            assert!(set.contains(&format!("Max-Age={GUEST_SECS}")));
            let back = c.read_session(&value(&set)).unwrap();
            assert!(back.is_guest());
            assert_eq!(back.id, a.id);
            assert!(
                c.read_session(&value(&set).replacen("guest-", "guess-", 1))
                    .is_none()
            );
        }

        #[test]
        fn a_home_address_is_not_used_on_render() {
            let s = |x: &str| Some(x.to_owned());
            let live = "https://game.onrender.com";
            assert_eq!(site(s("http://127.0.0.1:3000"), s(live)), live);
            assert_eq!(site(s("https://my.game/"), s(live)), "https://my.game");
            assert_eq!(
                site(s("http://localhost:3011"), None),
                "http://localhost:3011"
            );
            assert_eq!(site(None, s(live)), live);
        }

        #[test]
        fn pkce_challenge_matches_verifier() {
            // The example in RFC 7636.
            assert_eq!(
                challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
                "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
            );
            let v = new_verifier();
            assert_ne!(v, new_verifier());
            let url = cfg().start_url("google", &v);
            assert!(url.starts_with("https://x.supabase.co/auth/v1/authorize?provider=google"));
            assert!(url.contains(&challenge(&v)) && url.contains("code_challenge_method=s256"));
        }

        #[test]
        fn our_own_google_client_never_shows_supabase() {
            let mut c = cfg();
            c.google = Some(Google {
                id: "me.apps".into(),
                secret: "hush".into(),
            });
            let v = new_verifier();
            let url = c.start_url("google", &v);
            assert!(url.starts_with("https://accounts.google.com/"));
            assert!(url.contains("https%3A%2F%2Fgame.example%2Fauth%2Fgoogle%2Fcallback"));
            assert!(url.contains(&nonce(&v)) && url.contains(&challenge(&v)));
            for hidden in ["supabase", "hush", &v] {
                assert!(!url.contains(hidden));
            }
            assert!(c.start_url("discord", &v).contains("x.supabase.co"));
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
