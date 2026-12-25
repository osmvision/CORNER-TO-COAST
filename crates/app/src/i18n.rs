use engine::{Act, Era, GameDate, Rung, Text, Trait};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Fr,
}

impl Lang {
    pub fn pick(self, text: &Text) -> &str {
        match self {
            Lang::En => &text.en,
            Lang::Fr => &text.fr,
        }
    }

    pub fn of(self, en: &'static str, fr: &'static str) -> &'static str {
        match self {
            Lang::En => en,
            Lang::Fr => fr,
        }
    }

    /// French contracts "de" and "à" with a gang name that starts with an article:
    /// "le coin de Le Cartel" reads "le coin du Cartel". English drops the doubled article.
    pub fn contract(self, text: String) -> String {
        if self != Lang::Fr {
            return text.replace("The The ", "The ").replace("the The ", "the ");
        }
        [
            ("de Le ", "du "),
            ("de Les ", "des "),
            ("à Le ", "au "),
            ("à Les ", "aux "),
            ("de La ", "de la "),
            ("à La ", "à la "),
            // French marks keep their word: no guillemet or question mark alone on a line.
            ("« ", "«\u{a0}"),
            (" »", "\u{a0}»"),
            (" ?", "\u{a0}?"),
            (" !", "\u{a0}!"),
            (" :", "\u{a0}:"),
            (" ;", "\u{a0};"),
        ]
        .iter()
        .fold(text, |t, (from, to)| t.replace(from, to))
    }
}

#[derive(Clone, Copy)]
pub enum Key {
    Rep,
    TopTitle,
    Jobs,
    JobsLocked,
    ClockIn,
    ShiftDay,
    ShiftDone,
    Promoted,
    Continue,
    PageOf,
    Done,
    Lucky,
    SetSealed,
    BookDone,
    StreakHeld,
    Streak,
    Away,
    AwayTurns,
    CrewRested,
    Waiting,
    Street,
    Nationwide,
    YourCity,
    Behind,
    NobodyYet,
    ErrClaimed,
    BoardRep,
    BoardCash,
    BoardCorners,
    Extra,
    IntroPops,
    IntroGo,
    Skip,
    Price,
    Headline,
    Deck,
    PowersSection,
    Boss,
    CitiesHeld,
    StorySection,
    TableTitle,
    TableBody,
    BookTitle,
    BookBody,
    HaleTitle,
    HaleBody,
    SwitchLang,
    Paper,
    ClosePaper,
    WholeCountry,
    Loading,
    MapFailed,
    MapAgain,
    JoinTitle,
    JoinBody,
    JoinCity,
    JoinPickOnMap,
    JoinName,
    JoinNickname,
    JoinGo,
    Cash,
    Heat,
    Respect,
    Standing,
    Hustle,
    Corners,
    Crew,
    NoCrew,
    Ledger,
    LedgerEmpty,
    YouAreHere,
    ThreatRaid,
    ThreatRivals,
    MovingIn,
    TurfWire,
    Took,
    Held,
    QuietWire,
    TurfDeck,
    EnterCity,
    BackToMap,
    DiveKicker,
    PlaceStore,
    PlacePrecinct,
    StoreLine,
    PrecinctLine,
    StepOutside,
    SignInTitle,
    SignInBody,
    WithGoogle,
    WithDiscord,
    OrEmail,
    EmailLabel,
    SendCode,
    CodeSent,
    CodeLabel,
    VerifyCode,
    CodeWrong,
    EmailFailed,
    SignInFailed,
    Privacy,
    SignOut,
    Or,
    PlayAsGuest,
    GuestHint,
    GuestFailed,
    GuestNote,
    AccountFull,
    Hint,
    ErrNoHustle,
    ErrFirstNight,
    ErrNoNight,
    ErrName,
    ErrCity,
    ErrCash,
    ErrGeneric,
    WhoTitle,
    WhoBody,
    WhoGender,
    GenderMan,
    GenderWoman,
    GenderNonBinary,
    WhoFace,
    WhoFrom,
    FromBlock,
    FromBlockFx,
    FromJuvie,
    FromJuvieFx,
    FromGreyhound,
    FromGreyhoundFx,
    WhoTemper,
    TemperCool,
    TemperCoolFx,
    TemperHothead,
    TemperHotheadFx,
    TemperSmooth,
    TemperSmoothFx,
    TemperCareful,
    TemperCarefulFx,
    WhoNext,
    WhoBack,
}

pub fn t(lang: Lang, key: Key) -> &'static str {
    use Key::*;
    let l = lang;
    match key {
        Rep => l.of("Rep", "Réputation"),
        TopTitle => l.of("The top of the ladder", "Le sommet de l'échelle"),
        Jobs => l.of("Jobs", "Les jobs"),
        JobsLocked => l.of("Jobs open once the First Night is over.", "Les jobs ouvrent une fois la Première Nuit passée."),
        ClockIn => l.of("Clock in", "Pointer"),
        ShiftDay => l.of("Day {n}", "Jour {n}"),
        ShiftDone => l.of("Shift done. Tomorrow is day {n}.", "Service fait. Demain, c'est le jour {n}."),
        Promoted => l.of("Promoted", "Promu"),
        Continue => l.of("Continue", "Continuer"),
        PageOf => l.of("Page {n} of the Black Book", "Page {n} du Carnet noir"),
        Done => l.of("Done", "Fait"),
        Lucky => l.of("Lucky! Pops doubled it.", "Coup de chance ! Pops a doublé la mise."),
        SetSealed => l.of("Set complete", "Série complète"),
        BookDone => l.of("The whole Black Book", "Le Carnet noir au complet"),
        StreakHeld => l.of("Missed a day. The streak held.", "Un jour manqué. La série tient."),
        Streak => l.of("Shift streak", "Série de services"),
        Away => l.of("While you were away", "Pendant ton absence"),
        AwayTurns => l.of("{n} turns went by.", "{n} tours sont passés."),
        CrewRested => l.of("Your crew is rested.", "Ton équipe est reposée."),
        Waiting => l.of("Someone's waiting to talk to you.", "Quelqu'un attend pour te parler."),
        Street => l.of("The street", "La rue"),
        Nationwide => l.of("Nationwide", "Tout le pays"),
        YourCity => l.of("Your city", "Ta ville"),
        Behind => l.of("{gap} behind #{place}", "{gap} derrière le n°{place}"),
        NobodyYet => l.of("Nobody on the board yet.", "Personne au tableau pour l'instant."),
        ErrClaimed => l.of("Already clocked in today. Come back tomorrow.", "Déjà pointé aujourd'hui. Reviens demain."),
        BoardRep => l.of("Rep", "Réputation"),
        BoardCash => l.of("Cash", "Argent"),
        BoardCorners => l.of("Corners", "Coins"),
        Extra => l.of("Extra! Extra!", "Édition spéciale !"),
        IntroPops => l.of(
            "Kid. Dutch got picked up this morning, and his corner's sitting empty. By midnight somebody takes it. Might as well be you. First: who are you?",
            "Écoute. Dutch s'est fait ramasser ce matin, et son coin est vide. Avant minuit, quelqu'un le prendra. Autant que ce soit toi. Mais d'abord : qui es-tu ?",
        ),
        IntroGo => l.of("Tell Pops who I am", "Dire à Pops qui je suis"),
        Skip => l.of("Click or press Space to skip", "Clique ou appuie sur Espace pour passer"),
        Price => l.of("Twenty-five cents", "Vingt-cinq cents"),
        Headline => l.of("Notary dead at 71. The Table in chaos.", "Le Notaire meurt à 71 ans. La Table dans le chaos."),
        Deck => l.of(
            "The coroner says heart failure. Nobody on the street believes it. Sixteen powers reach for the map.",
            "Le légiste parle d'une crise cardiaque. Personne dans la rue n'y croit. Seize puissances se jettent sur la carte.",
        ),
        PowersSection => l.of("The sixteen powers", "Les seize puissances"),
        Boss => l.of("Boss", "Chef"),
        CitiesHeld => l.of("cities", "villes"),
        StorySection => l.of("The night it ended", "La nuit où tout a fini"),
        TableTitle => l.of("The Table is finished", "La Table, c'est fini"),
        TableBody => l.of(
            "The seats are empty and the old agreements are void. Every regional boss is reaching for more.",
            "Les sièges sont vides, les vieux accords ne valent plus rien. Chaque chef régional en veut davantage.",
        ),
        BookTitle => l.of("The Black Book is missing", "Le Carnet noir a disparu"),
        BookBody => l.of(
            "Fifty years of payoffs, favors and buried bodies. Not in his coat, his safe or his house.",
            "Cinquante ans de pots-de-vin, de faveurs et de corps enterrés. Ni dans son manteau, ni dans son coffre, ni chez lui.",
        ),
        HaleTitle => l.of("Hale: \"We will finish it\"", "Hale : « Nous finirons le travail »"),
        HaleBody => l.of(
            "Assistant U.S. Attorney Margaret Hale promised to finish what the old man started. She did not say how.",
            "La procureure fédérale adjointe Margaret Hale a promis de finir ce que le vieil homme avait commencé. Sans dire comment.",
        ),
        SwitchLang => l.of("Français", "English"),
        Paper => l.of("The paper", "Le journal"),
        ClosePaper => l.of("Back to the street", "Retour à la rue"),
        WholeCountry => l.of("Whole country", "Tout le pays"),
        Loading => l.of("The presses are running…", "Les rotatives tournent…"),
        MapFailed => l.of(
            "This device dropped the map. Your life is safe. If the map stays away, give it a minute.",
            "Cet appareil a lâché la carte. Ta vie est bien gardée. Si la carte ne revient pas, attends une minute.",
        ),
        MapAgain => l.of("Bring the map back", "Remettre la carte"),
        JoinTitle => l.of("January 1980. Pick your corner.", "Janvier 1980. Choisis ton coin."),
        JoinBody => l.of(
            "You're sixteen, with forty dollars and a borrowed jacket. Pick the city where it starts.",
            "Tu as seize ans, quarante dollars et une veste empruntée. Choisis la ville où tout commence.",
        ),
        JoinCity => l.of("City", "Ville"),
        JoinPickOnMap => l.of("Pick on the map, or choose here", "Clique sur la carte, ou choisis ici"),
        JoinName => l.of("Your name", "Ton nom"),
        JoinNickname => l.of("Street name (optional)", "Surnom (facultatif)"),
        JoinGo => l.of("Take the corner", "Prendre le coin"),
        WhoTitle => l.of("Who are you?", "Qui es-tu ?"),
        WhoBody => l.of("The street will remember your face. Choose it well.", "La rue retiendra ton visage. Choisis bien."),
        WhoGender => l.of("You are", "Tu es"),
        GenderMan => l.of("A man", "Un homme"),
        GenderWoman => l.of("A woman", "Une femme"),
        GenderNonBinary => l.of("Non-binary", "Non-binaire"),
        WhoFace => l.of("Your face", "Ton visage"),
        WhoFrom => l.of("Where you come from", "D'où tu viens"),
        FromBlock => l.of("Born on this block", "Né[|e] dans ce quartier"),
        FromBlockFx => l.of("The block knows you: +6 standing.", "Le quartier te connaît : +6 quartier."),
        FromJuvie => l.of("Two years in juvie", "Deux ans en centre fermé"),
        FromJuvieFx => l.of("+6 respect, but the police know your face: +8 heat.", "+6 respect, mais la police connaît ton visage : +8 pression."),
        FromGreyhound => l.of("Off the Greyhound with savings", "Descendu[|e] du car avec des économies"),
        FromGreyhoundFx => l.of("+$60. Nobody here knows you yet.", "+60 $. Ici, personne ne te connaît encore."),
        WhoTemper => l.of("Your temper", "Ton caractère"),
        TemperCool => l.of("Cold blood", "Sang-froid"),
        TemperCoolFx => l.of("Heat rises one point less, every time.", "La pression monte d'un point de moins, à chaque fois."),
        TemperHothead => l.of("Hothead", "Tête brûlée"),
        TemperHotheadFx => l.of("Better odds taking corners, but heat rises one point more.", "Plus de chances de prendre un coin, mais la pression monte d'un point de plus."),
        TemperSmooth => l.of("Smooth talker", "[Beau parleur|Belle parleuse|Beau parleur·euse]"),
        TemperSmoothFx => l.of("Recruiting costs $15 less.", "Recruter coûte 15 $ de moins."),
        TemperCareful => l.of("Careful", "Prudent[|e]"),
        TemperCarefulFx => l.of("Laying low cools the heat much more.", "Se faire oublier fait bien plus baisser la pression."),
        WhoNext => l.of("Next: pick your city", "Ensuite : choisis ta ville"),
        WhoBack => l.of("◂ Who I am", "◂ Qui je suis"),
        Cash => l.of("Cash", "Argent"),
        Heat => l.of("Heat", "Pression"),
        Respect => l.of("Respect", "Respect"),
        Standing => l.of("The block", "Le quartier"),
        Hustle => l.of("Energy", "Énergie"),
        Corners => l.of("Corners", "Coins"),
        Crew => l.of("Crew", "Équipe"),
        NoCrew => l.of("Nobody yet.", "Personne pour l'instant."),
        Ledger => l.of("Your Ledger", "Ton registre"),
        LedgerEmpty => l.of("Nothing written yet.", "Rien d'écrit pour l'instant."),
        YouAreHere => l.of("Your corner is here", "Ton coin est ici"),
        ThreatRaid => l.of(
            "The judge has signed: the raid is days away. Take one card off the wall at the precinct, or pay a lawyer.",
            "Le juge a signé : la descente est pour bientôt. Enlève une carte du mur au commissariat, ou paie un avocat.",
        ),
        ThreatRivals => l.of(
            "{power} soldiers move within a week. Earn respect now.",
            "Les soldats de {power} bougent d'ici une semaine. Gagne du respect maintenant.",
        ),
        MovingIn => l.of("{power} moving on {city} · {n} turns", "{power} marchent sur {city} · {n} tours"),
        TurfDeck => l.of(
            "Three nights of warnings, then new flags on every corner. The map is moving.",
            "Trois nuits d'avertissements, puis de nouveaux drapeaux à chaque coin. La carte bouge.",
        ),
        TurfWire => l.of("Turf war", "Guerre des territoires"),
        Took => l.of("{to} take {city} from {from}", "{city} passe de {from} à {to}"),
        Held => l.of("{city} holds, {attacker} thrown back", "{city} tient bon face à {attacker}"),
        QuietWire => l.of(
            "No city has changed hands. Yet.",
            "Aucune ville n'a changé de mains. Pas encore.",
        ),
        EnterCity => l.of("Enter {city} ▸", "Entrer à {city} ▸"),
        BackToMap => l.of("◂ Map", "◂ Carte"),
        DiveKicker => l.of("{power} territory", "Territoire : {power}"),
        PlaceStore => l.of("Pops' store", "L'épicerie de Pops"),
        PlacePrecinct => l.of("The precinct", "Le commissariat"),
        StoreLine => l.of(
            "Pops behind the counter, the numbers book under the register.",
            "Pops derrière le comptoir, le carnet des paris sous la caisse.",
        ),
        PrecinctLine => l.of(
            "Brody's desk. The coffee is cold and so is he.",
            "Le bureau de Brody. Le café est froid, lui aussi.",
        ),
        StepOutside => l.of("Step outside", "Ressortir"),
        SignInTitle => l.of("Sign the register", "Signe le registre"),
        SignInBody => l.of("Your crew, your cash and every grudge stay with your account, on any phone or computer.", "Ton équipe, ton argent et chaque rancune restent liés à ton compte, sur n'importe quel téléphone ou ordinateur."),
        WithGoogle => l.of("Continue with Google", "Continuer avec Google"),
        WithDiscord => l.of("Continue with Discord", "Continuer avec Discord"),
        OrEmail => l.of("or with your email", "ou avec ton e-mail"),
        EmailLabel => l.of("Email", "E-mail"),
        SendCode => l.of("Send me a code", "Envoie-moi un code"),
        CodeSent => l.of("Check your inbox: we sent you a code.", "Regarde ta boîte mail : on t'a envoyé un code."),
        CodeLabel => l.of("Code from the email", "Code reçu par e-mail"),
        VerifyCode => l.of("Sign in", "Se connecter"),
        CodeWrong => l.of("That code didn't work. Check it, or ask for a new one in a minute.", "Ce code ne marche pas. Vérifie-le, ou redemande-en un dans une minute."),
        EmailFailed => l.of("We couldn't send the email. Check the address and try again in a minute.", "Impossible d'envoyer l'e-mail. Vérifie l'adresse et réessaie dans une minute."),
        Privacy => l.of("How we handle your data", "Ce que nous faisons de vos données"),
        SignInFailed => l.of("Sign-in was cancelled or failed. Try again.", "La connexion a été annulée ou a échoué. Réessaie."),
        SignOut => l.of("Sign out", "Se déconnecter"),
        Or => l.of("or", "ou"),
        PlayAsGuest => l.of("Play as a guest", "Jouer en invité"),
        GuestHint => l.of("Nothing to fill in. Your life stays in this browser, and you can sign in later to keep it everywhere.", "Rien à remplir. Ta vie reste dans ce navigateur, et tu peux te connecter plus tard pour la garder partout."),
        GuestFailed => l.of("That didn't work. Try again in a moment.", "Ça n'a pas marché. Réessaie dans un instant."),
        GuestNote => l.of("You're playing as a guest. Sign in to keep your lives on any phone or computer.", "Tu joues en invité. Connecte-toi pour garder tes vies sur n'importe quel téléphone ou ordinateur."),
        AccountFull => l.of("That account has no room left: it keeps three lives. Erase a guest life, or sign in with another account.", "Ce compte n'a plus de place : il garde trois vies. Efface une vie d'invité, ou connecte-toi avec un autre compte."),
        Hint => l.of(
            "Drag to move the map, right-drag or two fingers to turn it, scroll or pinch to zoom, click a city to fly there.",
            "Glisse pour déplacer la carte, clic droit ou deux doigts pour la tourner, molette ou pincement pour zoomer, clique une ville pour y aller.",
        ),
        ErrNoHustle => l.of(
            "Out of energy for this week. End the week and it all comes back.",
            "Plus d'énergie cette semaine. Finis la semaine et tout revient.",
        ),
        ErrFirstNight => l.of("Finish the First Night first.", "Termine d'abord la première nuit."),
        ErrNoNight => l.of(
            "That life is not saved anywhere yet. Start it from the join screen.",
            "Cette vie n'existe pas encore. Commence-la depuis l'écran de départ.",
        ),
        ErrName => l.of("Pick a name (1 to 24 letters).", "Choisis un nom (1 à 24 lettres)."),
        ErrCity => l.of("Pick a city first.", "Choisis d'abord une ville."),
        ErrCash => l.of("Not enough cash for that.", "Pas assez d'argent pour ça."),
        ErrGeneric => l.of("The line went dead. Try again.", "La ligne a coupé. Réessaie."),
    }
}

pub fn act_name(lang: Lang, act: Act) -> &'static str {
    match act {
        Act::Dice => lang.of("Run a dice game", "Jouer aux dés"),
        Act::Collect => lang.of("Collect", "Encaisser"),
        Act::Recruit => lang.of("Recruit", "Recruter"),
        Act::TakeCorner => lang.of("Take a corner", "Prendre un coin"),
        Act::LayLow => lang.of("Lay low", "Se faire oublier"),
    }
}

pub fn act_hint(lang: Lang, act: Act) -> &'static str {
    match act {
        Act::Dice => lang.of(
            "Quick cash, a little heat",
            "De l'argent vite, un peu de pression",
        ),
        Act::Collect => lang.of("Envelopes from your corners", "Les enveloppes de tes coins"),
        Act::Recruit => lang.of(
            "$60 for another pair of hands",
            "60 $ pour une paire de bras",
        ),
        Act::TakeCorner => lang.of("Grow, if your crew holds", "Grandir, si ton équipe tient"),
        Act::LayLow => lang.of("Cool the heat", "Faire baisser la pression"),
    }
}

pub fn rung(lang: Lang, r: Rung) -> &'static str {
    match r {
        Rung::Corner => lang.of("Corner", "Coin de rue"),
        Rung::Block => lang.of("Block", "Pâté de maisons"),
        Rung::District => lang.of("District", "Quartier"),
        Rung::City => lang.of("City", "Ville"),
    }
}

pub fn trait_name(lang: Lang, t: Trait) -> &'static str {
    match t {
        Trait::Careful => lang.of("careful", "prudent"),
        Trait::Driver => lang.of("driver", "chauffeur"),
        Trait::Muscle => lang.of("muscle", "gros bras"),
        Trait::Hothead => lang.of("hothead", "tête brûlée"),
        Trait::Smart => lang.of("smart", "malin"),
        Trait::Loyal => lang.of("loyal", "fidèle"),
        Trait::Greedy => lang.of("greedy", "cupide"),
    }
}

pub fn error(lang: Lang, message: &str) -> &'static str {
    // The life campaign's refusals.
    for (name, en, fr) in [
        (
            "ChoiceClosed",
            "That door is closed to you.",
            "Cette porte t'est fermée.",
        ),
        (
            "InPrison",
            "Not from inside. Let the weeks pass.",
            "Pas depuis la prison. Laisse passer les semaines.",
        ),
        (
            "TooHurt",
            "You can barely stand. Lie low and heal first.",
            "Tu tiens à peine debout. Fais-toi oublier et soigne-toi d'abord.",
        ),
        (
            "StaleGame",
            "Things moved while you were playing. Your energy is still there: try again.",
            "Les choses ont bougé pendant que tu jouais. Ton énergie est toujours là : recommence.",
        ),
        (
            "AnswerFirst",
            "They're at your door. Answer them first.",
            "Ils sont à ta porte. Réponds-leur d'abord.",
        ),
        (
            "CampaignOver",
            "This life is over. Read its last page, or start another.",
            "Cette vie est terminée. Lis sa dernière page, ou commences-en une autre.",
        ),
    ] {
        if message.contains(name) {
            return lang.of(en, fr);
        }
    }
    let key = if message.contains("NoHustle") {
        Key::ErrNoHustle
    } else if message.contains("FirstNightFirst") {
        Key::ErrFirstNight
    } else if message.contains("BadName") {
        Key::ErrName
    } else if message.contains("UnknownCity") {
        Key::ErrCity
    } else if message.contains("CannotAfford") || message.contains("CannotSpend") {
        Key::ErrCash
    } else if message.contains("NoNight") || message.contains("NoLife") {
        Key::ErrNoNight
    } else if message.contains("AlreadyClaimed") {
        Key::ErrClaimed
    } else {
        Key::ErrGeneric
    };
    t(lang, key)
}

const WEEKDAYS_EN: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const WEEKDAYS_FR: [&str; 7] = [
    "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
];
const MONTHS_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const MONTHS_FR: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// The date alone, for the top of the screen: "February 19, 1980" / "19 février 1980".
pub fn day(lang: Lang, d: &GameDate) -> String {
    let mo = d.month as usize - 1;
    match lang {
        Lang::En => format!("{} {}, {}", MONTHS_EN[mo], d.day, d.year),
        Lang::Fr => format!("{} {} {}", d.day, MONTHS_FR[mo], d.year),
    }
}

pub fn dateline(lang: Lang, d: &GameDate) -> String {
    let (wd, mo) = (d.weekday as usize, d.month as usize - 1);
    match lang {
        Lang::En => format!(
            "Week {} · {}, {} {}, {}",
            d.week, WEEKDAYS_EN[wd], MONTHS_EN[mo], d.day, d.year
        ),
        Lang::Fr => format!(
            "Semaine {} · {} {} {} {}",
            d.week, WEEKDAYS_FR[wd], d.day, MONTHS_FR[mo], d.year
        ),
    }
}

/// "March" / "mars".
pub fn month_name(lang: Lang, month: u32) -> String {
    let mo = (month.clamp(1, 12) - 1) as usize;
    lang.of(MONTHS_EN[mo], MONTHS_FR[mo]).to_string()
}

/// "Feb 1981" / "févr. 1981".
pub fn month_short(lang: Lang, month: u32, year: i32) -> String {
    const EN: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "June", "July", "Aug", "Sept", "Oct", "Nov", "Dec",
    ];
    const FR: [&str; 12] = [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
        "déc.",
    ];
    let mo = (month.clamp(1, 12) - 1) as usize;
    format!("{} {year}", lang.of(EN[mo], FR[mo]))
}

/// "March 1981" / "mars 1981".
pub fn month_year(lang: Lang, month: u32, year: i32) -> String {
    let mo = (month.clamp(1, 12) - 1) as usize;
    match lang {
        Lang::En => format!("{} {year}", MONTHS_EN[mo]),
        Lang::Fr => format!("{} {year}", MONTHS_FR[mo]),
    }
}

/// A change with its sign: "+4", "−12", "0".
pub fn signed(n: i64) -> String {
    match n {
        1.. => format!("+{n}"),
        0 => "0".into(),
        _ => format!("−{}", n.unsigned_abs()),
    }
}

/// The same for cash.
pub fn gain(lang: Lang, cash: i64) -> String {
    let sum = money(lang, cash.abs());
    match cash {
        1.. => format!("+{sum}"),
        0 => sum,
        _ => format!("−{sum}"),
    }
}

/// What a fast-forward passed over, in one line: what it brought, then what it cost.
pub fn skipped(lang: Lang, s: &engine::Skip) -> String {
    let n = s.turns;
    let time = match (s.gone, n) {
        (true, 1) => lang
            .of("1 week out of town: ", "1 semaine au vert\u{a0}: ")
            .to_string(),
        (true, _) => format!(
            "{n} {}",
            lang.of("weeks out of town: ", "semaines au vert\u{a0}: ")
        ),
        (false, 1) => lang
            .of("1 week inside: ", "1 semaine en prison\u{a0}: ")
            .to_string(),
        (false, _) => format!(
            "{n} {}",
            lang.of("weeks inside: ", "semaines en prison\u{a0}: ")
        ),
    };
    let mut line = format!(
        "{time}{}, {} {}, {} {}, {} {}.",
        gain(lang, s.cash),
        lang.of("heat", "pression"),
        signed(s.heat),
        lang.of("health", "santé"),
        signed(s.health),
        lang.of("respect", "respect"),
        signed(s.respect)
    );
    if s.lost > 0 {
        let lost = money(lang, s.lost);
        line.push_str(&match lang {
            Lang::En => format!(" Nobody was there to collect {lost}."),
            Lang::Fr => format!(" Personne n'était là pour encaisser {lost}."),
        });
    }
    line
}

pub fn era(lang: Lang, era: Era) -> &'static str {
    match era {
        Era::Vacuum => lang.of("The Vacuum", "Le Vide"),
        Era::WhiteWave => lang.of("The White Wave", "La Vague blanche"),
        Era::Crackdown => lang.of("The Crackdown", "La Répression"),
        Era::Wars => lang.of("The Wars", "Les Guerres"),
        Era::Reckoning => lang.of("The Reckoning", "Le Jugement"),
        Era::Millennium => lang.of("The Millennium", "Le Millénaire"),
    }
}

pub fn money(lang: Lang, cash: i64) -> String {
    let digits = cash.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(lang.of(",", "\u{202f}"));
        }
        out.push(ch);
    }
    let sign = if cash < 0 { "-" } else { "" };
    match lang {
        Lang::En => format!("{sign}${out}"),
        Lang::Fr => format!("{sign}{out}\u{a0}$"),
    }
}

/// A portrait, for players who cannot see it.
pub fn face(lang: Lang, id: &str) -> &'static str {
    match id {
        "you" => lang.of(
            "Spiky dark hair, black jacket",
            "Cheveux noirs en pointes, veste noire",
        ),
        "p-larin" => lang.of("Dark hair, waistcoat", "Cheveux noirs, gilet"),
        "p-glasses" => lang.of("Dark hair, glasses", "Cheveux noirs, lunettes"),
        "p-daniel" => lang.of("Long brown hair", "Cheveux bruns mi-longs"),
        "p-katrin" => lang.of("Red hair, striped jacket", "Cheveux roux, veste rayée"),
        "p-helen" => lang.of(
            "Short dark hair, dark skin",
            "Cheveux noirs courts, peau foncée",
        ),
        "p-daria" => lang.of("Dark hair, blue coat", "Cheveux noirs, manteau bleu"),
        "p-dana" => lang.of("Blond hair, green jacket", "Cheveux blonds, veste verte"),
        _ => lang.of("Portrait", "Portrait"),
    }
}

/// What a job pays: cash and reputation.
pub fn reward(lang: Lang, cash: i64, rep: impl std::fmt::Display) -> String {
    format!("{} · +{rep} {}", money(lang, cash), lang.of("rep", "rép."))
}

/// Why an action has nothing to give right now.
pub fn act_blocked(lang: Lang, act: Act) -> &'static str {
    match act {
        Act::Recruit => lang.of(
            "Needs more cash, or another corner",
            "Il faut plus d'argent, ou un coin de plus",
        ),
        _ => lang.of("No corner to collect from yet", "Aucun coin où encaisser"),
    }
}

pub fn act_blocked_short(lang: Lang, act: Act) -> &'static str {
    match act {
        Act::Recruit => lang.of("not yet", "pas encore"),
        _ => lang.of("no corner", "aucun coin"),
    }
}

/// An action's effect in a glance, where a phone has no room for the hint.
pub fn act_effect(lang: Lang, act: Act) -> &'static str {
    match act {
        Act::Dice | Act::Collect => "+$",
        Act::Recruit => "−$",
        Act::TakeCorner => lang.of("+1 corner", "+1 coin"),
        Act::LayLow => lang.of("−heat", "−pression"),
    }
}

#[cfg(test)]
mod tests {
    use super::Lang;

    #[test]
    fn a_trip_says_what_it_brought_and_what_it_cost() {
        let s = engine::Skip {
            turns: 3,
            cash: 1_420,
            heat: -34,
            respect: -3,
            health: 12,
            gone: true,
            lost: 280,
            weeks: Vec::new(),
        };
        assert_eq!(
            super::skipped(Lang::En, &s),
            "3 weeks out of town: +$1,420, heat −34, health +12, respect −3. Nobody was there to collect $280."
        );
        let s = engine::Skip {
            turns: 1,
            cash: -20,
            heat: 0,
            ..engine::Skip::default()
        };
        assert_eq!(
            super::skipped(Lang::Fr, &s),
            "1 semaine en prison\u{a0}: −20\u{a0}$, pression 0, santé 0, respect 0."
        );
    }

    #[test]
    fn french_contracts_articles_in_gang_names() {
        let fr = |s: &str| Lang::Fr.contract(s.to_string());
        assert_eq!(fr("Le coin de Le Cartel"), "Le coin du Cartel");
        assert_eq!(fr("Les soldats de Les Rois"), "Les soldats des Rois");
        assert_eq!(fr("Retour à Le Club"), "Retour au Club");
        assert_eq!(fr("« Quoi ? »"), "«\u{a0}Quoi\u{a0}?\u{a0}»");
        assert_eq!(Lang::En.contract("de Le ".into()), "de Le ");
    }
}
