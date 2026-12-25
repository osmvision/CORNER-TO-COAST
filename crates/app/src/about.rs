use crate::privacy::CONTACT;
use leptos::prelude::*;
use leptos_meta::Title;

/// What the game is and what signing in is for, in English then French, readable without
/// JavaScript. It is the home page given to Google, which wants more than a sign-in panel.
#[component]
pub fn AboutPage() -> impl IntoView {
    let mail = format!("mailto:{CONTACT}");
    view! {
        <Title text="About · Corner to Coast"/>
        <main class="legal">
            <article>
                <p class="legal-back"><a href="/" rel="external">"← Play Corner to Coast"</a>" · "<a href="#fr">"Français"</a></p>

                <img src="/logo.png" alt="Corner to Coast logo" width="96" height="96"/>
                <h1>"Corner to Coast"</h1>
                <p>"Corner to Coast is a free, single-player crime strategy game you play in your browser, on a phone or a computer. You are sixteen in 1980, with one corner and a few friends. Week after week you build a crew, take turf, deal with rivals and the police, and live with what you chose, until your story ends."</p>

                <h2>"Why sign in"</h2>
                <p>"Signing in with Google, Discord or your email saves your game, so you can carry on from any device. We only use your email address and an account id. You can also play as a guest, with no account."</p>

                <h2>"Your data"</h2>
                <p>"No ads, no tracking, nothing sold. Read the "<a href="/privacy" rel="external">"privacy policy"</a>" or write to "<a href=mail.clone()>{CONTACT}</a>"."</p>

                <hr/>

                <section id="fr" lang="fr">
                    <h1>"Corner to Coast"</h1>
                    <p>"Corner to Coast est un jeu de stratégie gratuit sur le crime, pour un seul joueur, dans le navigateur, sur téléphone ou ordinateur. Vous avez seize ans en 1980, un coin de rue et quelques amis. Semaine après semaine, vous montez une équipe, prenez du terrain, affrontez vos rivaux et la police, et vivez avec vos choix, jusqu'à la fin de votre histoire."</p>

                    <h2>"Pourquoi se connecter"</h2>
                    <p>"Se connecter avec Google, Discord ou votre e-mail sauvegarde votre partie, pour la reprendre sur n'importe quel appareil. Nous n'utilisons que votre adresse e-mail et un identifiant de compte. Vous pouvez aussi jouer en invité, sans compte."</p>

                    <h2>"Vos données"</h2>
                    <p>"Pas de publicité, pas de pistage, rien n'est vendu. Lisez la "<a href="/privacy#fr" rel="external">"politique de confidentialité"</a>" ou écrivez à "<a href=mail>{CONTACT}</a>"."</p>
                </section>
            </article>
        </main>
    }
}
