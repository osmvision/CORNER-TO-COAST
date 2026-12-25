use leptos::prelude::*;
use leptos_meta::Title;

/// Where players write to see, fix or delete their data.
pub const CONTACT: &str = "cornertocoast.game@gmail.com";
const UPDATED_EN: &str = "25 December 2026";
const UPDATED_FR: &str = "25 décembre 2026";

/// The privacy policy, in English then French, readable without JavaScript.
#[component]
pub fn PrivacyPage() -> impl IntoView {
    let mail = format!("mailto:{CONTACT}");
    view! {
        <Title text="Privacy · Corner to Coast"/>
        <main class="legal">
            <article>
                <p class="legal-back"><a href="/" rel="external">"← Corner to Coast"</a>" · "<a href="#fr">"Français"</a></p>

                <h1>"Privacy policy"</h1>
                <p class="legal-date">"Last updated: "{UPDATED_EN}</p>
                <p>"Corner to Coast is a free, open-source browser game run by one independent developer. This page says what the game keeps about you, why, and how to have it removed."</p>

                <h2>"What we keep"</h2>
                <ul>
                    <li><strong>"Your account."</strong>" Your email address and an account id. If you sign in with Google or Discord, they also share your public name and profile picture with our sign-in service. We do not use those for anything."</li>
                    <li><strong>"Or a guest pass."</strong>" If you play as a guest we keep no email and no name but your character's: only a random id, stored in your browser."</li>
                    <li><strong>"Your game."</strong>" Your character's name, nickname, city and progress (cash, crew, turf, history)."</li>
                    <li><strong>"Technical data."</strong>" Your IP address appears briefly in server logs and is held in memory to slow down abuse."</li>
                </ul>

                <h2>"Why"</h2>
                <p>"To sign you in, run the game and keep it safe. That is the service you asked for, and keeping it secure is our legitimate interest. We have no ads, no analytics, no tracking, and we never sell or share your data."</p>

                <h2>"Who handles it"</h2>
                <ul>
                    <li><strong>"Supabase"</strong>" stores accounts and the game (servers in Ireland, EU)."</li>
                    <li><strong>"Render"</strong>" runs the game server (Frankfurt, EU)."</li>
                    <li><strong>"Google"</strong>" or "<strong>"Discord"</strong>", only if you choose to sign in with them. Sign-in codes by email are sent through Gmail."</li>
                </ul>

                <h2>"Cookies and browser storage"</h2>
                <ul>
                    <li><code>"ctc_session"</code>": keeps you signed in for 30 days, or keeps your guest life for a year after your last visit."</li>
                    <li><code>"ctc_pkce"</code>": protects a Google or Discord sign-in, deleted after 10 minutes at most."</li>
                    <li>"Your browser also remembers your language, the last news you read and, before you sign in, which character is yours."</li>
                </ul>
                <p>"All of these are needed for the game to work, so no consent banner is needed."</p>

                <h2>"How long"</h2>
                <p>"As long as your account exists. Ask us to delete it and we remove your account and character within 30 days."</p>

                <h2>"Your rights"</h2>
                <p>"You can ask to see, correct, export or delete your data, or object to how we use it. Write to "<a href=mail.clone()>{CONTACT}</a>". If you are not satisfied, you can complain to your data protection authority (in France, the CNIL: cnil.fr)."</p>

                <hr/>

                <section id="fr" lang="fr">
                    <h1>"Politique de confidentialité"</h1>
                    <p class="legal-date">"Dernière mise à jour : "{UPDATED_FR}</p>
                    <p>"Corner to Coast est un jeu gratuit et open source, développé par un développeur indépendant. Cette page explique ce que le jeu garde sur vous, pourquoi, et comment le faire supprimer."</p>

                    <h2>"Ce que nous gardons"</h2>
                    <ul>
                        <li><strong>"Votre compte."</strong>" Votre adresse e-mail et un identifiant de compte. Si vous vous connectez avec Google ou Discord, ils transmettent aussi votre nom public et votre photo de profil à notre service de connexion. Nous ne les utilisons pas."</li>
                        <li><strong>"Ou un accès invité."</strong>" Si vous jouez en invité, nous ne gardons ni e-mail ni nom, à part celui de votre personnage : seulement un identifiant au hasard, rangé dans votre navigateur."</li>
                        <li><strong>"Votre partie."</strong>" Le nom, le surnom, la ville et la progression de votre personnage (argent, équipe, territoire, historique)."</li>
                        <li><strong>"Données techniques."</strong>" Votre adresse IP apparaît brièvement dans les journaux du serveur et reste en mémoire pour freiner les abus."</li>
                    </ul>

                    <h2>"Pourquoi"</h2>
                    <p>"Pour vous connecter, faire tourner le jeu et le protéger. C'est le service que vous demandez, et sa sécurité est notre intérêt légitime. Pas de publicité, pas de statistiques, pas de pistage, et nous ne vendons ni ne partageons jamais vos données."</p>

                    <h2>"Qui les traite"</h2>
                    <ul>
                        <li><strong>"Supabase"</strong>" stocke les comptes et la partie (serveurs en Irlande, UE)."</li>
                        <li><strong>"Render"</strong>" fait tourner le serveur du jeu (Francfort, UE)."</li>
                        <li><strong>"Google"</strong>" ou "<strong>"Discord"</strong>", seulement si vous choisissez de vous connecter avec eux. Les codes de connexion par e-mail sont envoyés via Gmail."</li>
                    </ul>

                    <h2>"Cookies et stockage du navigateur"</h2>
                    <ul>
                        <li><code>"ctc_session"</code>" : vous garde connecté pendant 30 jours, ou garde votre vie d'invité un an après votre dernière visite."</li>
                        <li><code>"ctc_pkce"</code>" : protège une connexion Google ou Discord, supprimé au bout de 10 minutes au plus."</li>
                        <li>"Votre navigateur retient aussi votre langue, la dernière nouvelle lue et, avant connexion, quel personnage est le vôtre."</li>
                    </ul>
                    <p>"Tout cela est nécessaire au fonctionnement du jeu, donc aucun bandeau de consentement n'est requis."</p>

                    <h2>"Combien de temps"</h2>
                    <p>"Tant que votre compte existe. Demandez sa suppression et nous effaçons votre compte et votre personnage sous 30 jours."</p>

                    <h2>"Vos droits"</h2>
                    <p>"Vous pouvez demander à voir, corriger, exporter ou supprimer vos données, ou vous opposer à leur utilisation. Écrivez à "<a href=mail>{CONTACT}</a>". Si la réponse ne vous satisfait pas, vous pouvez saisir la CNIL (cnil.fr)."</p>
                </section>
            </article>
        </main>
    }
}
