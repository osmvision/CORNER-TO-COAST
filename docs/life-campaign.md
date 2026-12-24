# The Life Campaign: story layer for Corner to Coast

Status: design proposal, 20 December 2026. Nothing here is built yet, and every number is provisional until the starter neighbourhood can be played. This doc is meant to sit beside `docs/game-design.md` and `CLAUDE.md` and to use the same vocabulary: **Situations** (the data files in `data/situations.ron`) are this doc's *storylets*, the **Ledger** records debts and grudges, **The Daily Ledger** is the weekly paper, and the **Black Book** keeps its four sets (The Bench, The Badges, The Families, The Last Night). The cast reuses the characters already in `crates/app/src/cast.rs` and the starter map in `data/hood.ron` (Laundry Row, The Avenue, The Rail Yards).

**Pitch in one line.** You are 16, it is 1980, and Dutch Mahler's stoop on Laundry Row has been empty since the police took him this morning. Each turn is one week of your life. Fifteen years later, America remembers what you did, or your heir finishes it for you.

---

## 1. Ten design principles from the research

| # | Principle | Where it comes from | How it applies here |
|---|---|---|---|
| 1 | **Build the story from storylets: small, self-contained events with prerequisites and effects.** | Emily Short calls storylets "simple, atomic, robust, and recombinable": a piece of content, prerequisites for when it can play, and effects on world state ([Short 2019](https://emshort.blog/2019/11/29/storylets-you-want-them/), [Short 2016](https://emshort.blog/2016/04/12/beyond-branching-quality-based-and-salience-based-narrative-structures/)). Failbetter describes them as "little bundles of interactive story" whose appearance controls, and is controlled by, changeable *qualities* ([Failbetter, StoryNexus diary](https://www.failbettergames.com/news/storynexus-developer-diary-2-fewer-spreadsheets-less-swearing)). | Each Situation names its triggers (stage, stats, flags, relationship values, era, place) and its effects. Writers can add a new life event without touching code. |
| 2 | **Keep the qualities few.** | Failbetter's "parsimony of qualities": keep the number of qualities in any content to a bare minimum, so authors and players have less to remember ([Failbetter, "Don't Poke That"](https://www.failbettergames.com/news/dont-poke-that-narrative-engineering-principles-part-1)). | Six visible numbers drive everything (§3). Everything else is a hidden flag the player only sees through what happens. |
| 3 | **Give each arc a single progress counter.** | Failbetter warns that quality-based narrative is weak at events that must happen in order unless one quality controls them ([Failbetter via Short's survey](https://emshort.blog/tag/storylets/)). | Every multi-year arc has one counter (`arc_pops = 0..6`). Each beat requires the previous value and sets the next, so an arc can't skip or tangle. |
| 4 | **Draw from a deck that reshuffles to fit the state, and never repeats a card too soon.** | Reigns recompiles its "bag of available cards" against the global game state on every swipe, and removes recently played cards ([Alliot, Reigns deep dive](https://www.gamedeveloper.com/design/game-design-deep-dive-creating-an-adaptive-narrative-in-i-reigns-i-); [GDC 2017 talk](https://gdcvault.com/play/1024278/The-Casual-(but-Regal)-Swipe)). | The weekly draw is a weighted bag of eligible Situations, with a cooldown so the player doesn't see the same card again within a set number of weeks. Arc beats get extra weight when they are due. |
| 5 | **Short cards, two or three choices, one thumb.** | Reigns builds its whole game from binary swipes. BitLife's store page sells its game as choices that change what happens next and stack up year after year ([App Store listing](https://apps.apple.com/US/app/id1374403536)). | A card is one image, at most 60 words of setup, and 2 or 3 big buttons, each with a short outcome hint. It must read fine on a 360 px wide phone. |
| 6 | **Show the old choice when it comes back.** | Stoic admitted after The Banner Saga that "the story consequences aren't noticeable enough, and they're not motivating", then made the caravan matter more in the sequel ([summary of Stoic interviews](https://www.gameinformer.com/games/the_banner_saga/b/pc/archive/2013/12/30/chatting-the-banner-saga-design-with-ex-bioware-developer)). Inkle wanted to show that every one of 80 Days' choices "genuinely matters" ([Pocket Gamer](https://www.pocketgamer.biz/rewriting-the-text-adventure-the-making-of-80-days)). | A callback card begins with a clipped Ledger line, for example *"1981: you sent money to Dutch's mother."* The newspaper repeats it. The player should always be able to see the cause. |
| 7 | **Hook every choice into a system.** | Stoic designed The Banner Saga around choices, giving each system hooks the choices could move so they "have weight" (same source). | Every choice changes something the map or the economy uses: a corner's owner, heat, a relationship, cash, the neighbourhood's condition. Flavour-only choices are allowed but rare. |
| 8 | **Play the person, not the empire. Death passes control to an heir.** | Crusader Kings II has the player control the head of a dynasty rather than a nation, so constraints and goals shift with "deaths, births, and the Opinion system" ([Fåhraeus interview](https://www.gamedeveloper.com/design/the-surprising-design-of-i-crusader-kings-ii-i-)). Reigns carries the run on through successive reigns ([deep dive](https://www.gamedeveloper.com/design/game-design-deep-dive-creating-an-adaptive-narrative-in-i-reigns-i-)). | You are one person with a mother, a sibling and a body that can be hurt. When you die or go to prison for life, play passes to an heir (§5). |
| 9 | **Relationships are one number per person, with the reasons shown.** | CK2's Opinion is "one single value summed up from a number of clear reasons", and it isn't necessarily mutual (Fåhraeus, same source). | Each person has one **Bond** value (−100 to +100). Tapping it shows the reasons ("+20 you paid for his hospital", "−30 you took his stoop"). |
| 10 | **Teach the rules first, then interest the player. Compulsion should be healthy.** | Ingold: players first "try to achieve competence… then they say, 'now, interest me'" ([80 Days design](https://www.gamedeveloper.com/design/threats-luggage-and-mild-peril-designing-i-80-days-i-)). Research on dark patterns frames them as frustrating autonomy, competence and relatedness (Self-Determination Theory), and compares variable-ratio rewards to slot machines ([Game Developer](https://www.gamedeveloper.com/design/exploitative-game-design-beyond-the-f2p-debate); [Bournemouth CHI paper](https://eprints.bournemouth.ac.uk/42451/1/PACMHCIv10i7-4290.pdf)). | The first ten weeks teach one verb a week. After that, "one more week" comes from open story threads and visible goals, never from timers, streaks, loot boxes or energy. The game only moves when the player ends the week. |

**Other lessons, in brief**
- **Show the odds.** Critics of Long Live the Queen describe opaque stat checks that force "two or three" restarts of trial and error ([PC Gamer review](https://www.pcgamer.com/au/long-live-the-queen-review), [Emily Short](https://emshort.blog/2015/07/21/long-live-the-queen-hanako-games/)). Every risky choice here shows its odds in words ("Good chance", "Long shot"), and the exact percentage on tap.
- **Let stats speak.** Disco Elysium presents its skills as inner voices ([PC Gamer](https://www.pcgamer.com/au/your-skills-talk-to-you-in-disco-elysium-an-inventive-rpg-that-keeps-impressing/)). Here, a high or low stat can add one line to a card ("*Nerve: Your hands are shaking. Don't.*"). It adds flavour without adding a system.
- **Crew as advisors.** King of Dragon Pass, and its successor Six Ages, put systemic events in front of the player's clan ([Dunham interview](https://loading.journals.publicknowledgeproject.org/index.php/loading/article/view/166); [Six Ages](https://www.gamedeveloper.com/design/how-i-six-ages-i-builds-a-game-around-the-power-of-myth)). In KoDP, advisors also comment on each decision; this comes from my knowledge of the game and is not confirmed in the sources above. Here, one crew member adds a one-line opinion to each major card, based on their trait.
- **Don't make travel slow.** Commentary on Sunless Sea's postmortem singles out slow ship speed as a choice that put players off ([SiliconANGLE](https://siliconangle.com/2015/03/04/sunless-sea-creator-on-his-biggest-mistake-when-making-the-indie-hit/)). Here, fast-forward (§7) replaces dead weeks.
- **Scenes and structure.** The Wire's season-by-season view of institutions (corner, police, docks, city hall, schools, press) and Goodfellas' rise-and-fall told in hindsight shape how this campaign scales up. The life stages move from the corner to the precinct to city hall to the federal case, and the epilogue looks back. I didn't research these two; this is a general storytelling reference, and nothing is copied from either.
- **About "Don't Sleep With the Fishes".** The brief said no such game could be found. My search did find a Steam listing under that title (app 4834070): "a point-and-click survival horror game focused on rapid salvaging, resource management, and surviving day by day at sea", with "randomized scavenging and events", three shipmates you can talk to, and a day/night cycle ([Steam](https://store.steampowered.com/app/4834070/)). I can't confirm this is the game the owner meant. The only idea borrowed from it is general: survive day by day, with random events and a small group of companions who talk to you.

---

## 2. The core loop

### Each week (what a phone player learns in 10 seconds)

1. **Read the paper.** The Daily Ledger has 1 to 3 headlines about what changed. Tap one to see the place on the map.
2. **Spend 3 actions.** Choose from the map or from people: *work a corner*, *see someone*, *run an operation* on a named place, *lie low*, *family time*, *school or job*. Each shows its cost and risk before you commit.
3. **Answer what happens.** Zero to two story cards appear, triggered by your actions and your life. Each has 2 or 3 choices.
4. **End the week.** The take from your corners comes in, heat cools or rises, rivals make moves you were told about, and the next paper is printed.

The bottom of the screen always shows one line: **This week's goal** (for example *"Hold Dutch's stoop until Friday"*). It's chosen automatically from the most urgent open thread, and the player can pin a different one.

Actions grow with stage: 3 actions as a corner kid, 3 plus one *order* to a crew member at Crew stage, and 3 plus two orders as Boss and Kingpin. Orders are actions that someone else carries out, so they can go wrong in that person's own way.

### Each year

1. **Birthday card**: you age, stats drift a little, and family events check in.
2. **Seasonal beats**: summer block party, Thanksgiving at your mother's, the winter freeze. These are short storylets that also act as calendar landmarks.
3. **Arc beats come due**: each active arc advances about once or twice a year (§7).
4. **The Year in the Ledger** (December): a special edition with your three biggest headlines of the year, how the map changed, who is still with you and who isn't, and **next year's goal**.
5. **Stage check**: if you meet a promotion condition, a promotion card offers the next scale of the map (and you can turn it down).

---

## 3. Character model

### Six visible numbers

| Stat | Range | What raises it | What lowers it | What it unlocks or threatens |
|---|---|---|---|---|
| **Cash** ($) | 0 to unlimited | Weekly take, jobs, operations | Spending choices, seizures, bail | Buys information, bribes, medical help, fronts (see `CLAUDE.md`, money direction) |
| **Respect** | 0–100 | Holding corners, standing up, keeping your word | Backing down, losing turf, getting caught talking | Promotion to the next stage, recruits, rival deals |
| **Heat** | 0–100 | Violence, visible deals, loud spending | Lying low, lawyers, bribes, time | Raids, arrests; the federal case opens at sustained high Heat |
| **Health** | 0–100 | Rest, doctors, family time | Fights, shootings, prison, burnout | At 0 you die. Below 25, actions are limited |
| **Nerve** | 0–100 | Wins, love, sleep, family | Violence you witness, betrayal, prison, loss | Below 20: panic choices are locked and the stat speaks up. At 0, a breakdown storylet |
| **Heart** | 0–100 | Helping the neighbourhood, keeping promises, mercy | Hurting your own block, selling poison at home, cruelty | Decides how residents react, whether they hide you or turn you in, and which endings are open |

Territory isn't a stat: it is shown on the map as real ownership of named corners (see `CLAUDE.md`, map direction).

### Hidden state

- **Flags**: permanent facts set by choices (`claimed_stoop`, `debt_pops`, `snitched`, `covered_tommy`, `spared_junie`, `promise_mom`). They are never shown as a list; they come back as Ledger lines when a callback fires.
- **Arc counters**: one per arc (§4.2).
- **Traits**: two traits from character creation and choices, from a small set: *Hothead, Careful, Charmer, Bookish, Loyal, Greedy, Pious, Cold*. They add or remove choices and shift odds. Gaining a trait is announced ("*People have started calling you Careful.*").
- **Family Name**: a reputation that belongs to the bloodline, not the person (§5).

### Relationships

Each person has one **Bond** (−100 to +100) with visible reasons, and at most one **status** tag: *Family, Lover, Spouse, Crew, Rival, Enemy, Owes you, You owe, Inside man, Witness*. Only five groups matter:

| Group | Who | Role |
|---|---|---|
| Family | Your mother; younger sibling **Robin** (12 in 1980, gender chosen at creation); later a partner and children | Your conscience, your weak point, and your heirs |
| Love | **Grace Kim** (Mr. Kim's daughter, keeps his books) or **Sol Herrera** (a mechanic at the cab stand garage). Both are open to any player gender | Partner, accountant, or the one who leaves |
| Crew | **Deacon** (Smart), **Lulu Reyes** (Driver), **Tommy Vance** (Muscle), later others | Run your orders; each has an arc that can end in loyalty, prison or betrayal |
| Rivals | **Marcus "Rail" Odell** (runs the Rail Yards crew), his child **Junie Odell**, the city's ruling gang (`{power}` in `hood.ron`), **Dutch Mahler** | Threats, deals and wars |
| The Law | **Officer Hal Brody** (beat cop on the take), **Margaret Hale** (Assistant U.S. Attorney), and **Iris Calder** (reporter at The Daily Ledger, not police but a judge of a kind) | Heat made personal |

Mentors: **Pops Ellery** (the street) and **Earl Duncan** (the straight life, "nineteen years on the line"). Later, in county jail, **Leland Shaw**, a former bookkeeper for The Table who knows where the Black Book's pages lead.

### Life stages

| Stage | Typical age and years | Map scale | Unlocks | Promotion condition |
|---|---|---|---|---|
| **Childhood is over** | 16, first 10 weeks of 1980 | One block | One new verb a week (tutorial woven into story) | Automatic after week 10 |
| **Corner kid** | 16–18 (1980–82) | Laundry Row | Corner ownership, first crew member, Brody, Pops' errands | Respect 40, 3 corners held, age 18 |
| **Crew** | 18–23 (1982–86) | The three districts | Crew orders, fronts, love and marriage, rival sit-downs | Hold 2 of 3 districts, Respect 60 |
| **Boss** | 22–28 (1986–92) | The starter city | City war, politics, the federal case, children growing up | Control the city or beat its ruling gang |
| **Kingpin** | 28–41 (1992–2005) | America (other countries fogged, *Coming Soon*) | National councils, Senate hearings, the Black Book endgame | — |
| **Last chapter** | Old age, 41+ (2005 on) | The map you built | Playable old age: **one turn = one year**. Health declines with age; grandchildren, choosing and grooming the heir, cold cases, confessions, the Black Book's last pages, what the block became | Automatic in January 2005; ends at natural death (about 60–90, depending on Health) or retirement |

Promotion is offered on a card, never forced. A player can stay a neighbourhood boss forever and aim for a small, human ending.

---

## 4. Storylet catalogue

### 4.1 Events (70)

Stage codes: **S16** childhood is over, **CK** corner kid, **CR** crew, **BO** boss, **KP** kingpin, **LC** last chapter, **HE** heir, **ANY** any stage. "→" separates a choice from its effects. Callbacks name the later event that remembers the choice.

| ID | Stage | Title (EN / FR) | Trigger | Setup | Choices → consequences | Plants callback |
|---|---|---|---|---|---|---|
| s16_morning | S16 | The Morning Dutch Fell / Le matin où Dutch est tombé | Game start | The police took Dutch at dawn. His stoop is empty. Pops watches you from the store. | Sit on the stoop → +Respect, +Heat, `claimed_stoop` · Ask Pops for work → +Bond Pops, errand job · Walk to school → +Heart, Robin looks up to you | y_dutchhome, lc_stoop |
| s16_rent | S16 | Rent Is Due / Le loyer tombe | Week 2 | Your mother is $40 short. The landlord comes Friday. | Pay from corner money → −Cash, she asks where it came from · Borrow from Pops → `debt_pops` · Let it slide → −Bond mother, eviction threat | arc Pops' Debt |
| s16_sneakers | S16 | Robin's Sneakers / Les baskets de Robin | Week 3 | Kids from the Rail Yards took Robin's new sneakers. | Get them back → +Respect, Odell notices you · Buy new ones → −Cash, +Bond Robin · Teach Robin to walk away → +Heart, Robin gains *Careful* | y_robin, Robin's heir trait |
| s16_hello | S16 | The Beat Cop's Hello / Le bonjour du flic | First week on a corner | Brody, smiling: everybody on this street pays him something. | Pay $10 → −Heat, `brody_envelope` · Refuse politely → +Heat, Brody curious · Mouth off → +Respect, Brody becomes an Enemy | arc Brody |
| s16_window | S16 | Mr. Kim's Window / La vitrine de M. Kim | Week 4 | Someone smashed Kim's window. Grace is sweeping up the glass. | Help and find who did it → +Bond Grace, +Heart · Offer "protection" for a fee → weekly cash, Kim afraid · Walk past | arc Grace |
| s16_bell | S16 | The Last Bell / La dernière sonnerie | Weeks 5–6 | A counsellor offers a summer job at Earl's plant. The corner pays triple. | Take the plant job → +Bond Earl, `legit` · Drop out → +Respect, −Bond mother · Do both → −Health, −Nerve | arc Earl; early ending *Straight Life* |
| s16_dice | S16 | Loaded Dice / Dés pipés | On the stoop, Respect < 15 | An older hustler runs loaded dice on your step. | Call him out → fight, odds shown · Take a cut → +Cash, −Heart · Tell Pops → +Bond Pops | ck_package |
| s16_three | S16 | Three Kids and a Corner / Trois gamins et un coin | Week 8 | Deacon, Lulu and Tommy all want in. You can feed one. | Choose one → they join · The other two join later, or drift to Odell if Respect stays low | y_odell (former friends on the other side) |
| ck_package | CK | The Paper Bag / Le sac en papier | Bond Pops ≥ 20 | Pops: carry this bag to the Rialto. No questions. | Carry it → +Cash, +Bond Pops, small Heat risk · Peek inside → `knows_bank` (Pops runs the numbers bank) · Refuse → −Bond Pops | arc Pops beat 2 |
| ck_jumped | CK | Jumped on Ninth / Tabassé sur la 9e | Rival pressure ≥ 30 | Yards kids jump you. Your take is gone. | Hit back tonight → +Bond Tommy, war meter +1 · Let Deacon plan it → resolves in 2 weeks with better odds · Swallow it → −Respect, −Nerve | arc Odell |
| ck_county | CK | County General / L'hôpital du comté | Health < 30 | You wake up stitched. Your mother is at the bedside. | Promise her you'll quit → `promise_mom`, +Heart · Say nothing · Ask the nurse not to call the police → −Cash | kp_mother |
| ck_letter | CK | A Letter from Upstate / Une lettre de la prison | `claimed_stoop`, 1981 | Dutch writes: keep my stoop warm, I'll want it back. | Write back respectfully → +Bond Dutch · Ignore it · Send money to his mother → −Cash, ++Bond Dutch, +Heart | y_dutchhome |
| ck_tip | CK | Brody's Tip / Le tuyau de Brody | `brody_envelope` | Brody, quietly: raid on Thursday. | Clear the corner → −Heat, you owe Brody · Warn Odell too → Odell owes you · Ignore it → raid | bo_sergeant (favour called in) |
| ck_talked | CK | Who Talked? / Qui a parlé ? | After a raid | Somebody talked. The evidence points at Tommy's cousin. | Confront the cousin → strain with Tommy · Investigate (1 action) → the truth is Brody's informant · Let it go | arc Brody beat 2 |
| ck_party | CK | The Block Party / La fête de quartier | Summer | The block party needs a sound system. You could pay for it. | Pay $200 → +Heart, +Respect, you're in the photos · Run dice at the party → +Cash · Stay away | bo_board (Hale pins up the photo) |
| ck_report | CK | Report Card / Le bulletin | Robin 14 | Robin is top of the class. A school trip costs $150. | Pay → +Bond Robin, Robin leans to *Bookish* · Ask Robin to run errands → Robin leans to the street · Say no | y_robin |
| ck_fee | CK | The Fee / La redevance | You hold Kim's Grocery | Kim stops paying: protection is useless if his window gets broken anyway. | Lower the fee → −Cash · Threaten → −−Bond Grace · Let Grace keep your books instead → `grace_books` | Hale subpoenas Grace (arc The Case) |
| ck_dance | CK | The Rialto Dance / Le bal du Rialto | Age 17, Bond ≥ 20 with a love interest | The school dance is in the Rialto lobby. | Ask Grace → romance · Ask Sol → romance · Work the door → +Cash, love waits a year | arc Love |
| ck_eighteen | CK | Eighteen / Dix-huit ans | 18th birthday | Adult court from now on. Your mother asks what you'll become. | Street / Business / Family → sets the next goal and a trait lean | Promotion card |
| y_dutchhome | CR | Dutch Comes Home / Dutch rentre | 1983, Dutch alive | Dutch is out on parole, standing on his old stoop. | Give it back → Dutch becomes an ally, −1 corner · Offer him a place in the crew → Deacon is wary · Tell him to leave → feud | kp_dutch |
| y_odell | CR | The Yards Sit-Down / La réunion des voies ferrées | You hold 2 districts | Marcus Odell draws a line: Laundry Row yours, the Yards his. | Accept → peace, income capped · Accept, plan betrayal → `odell_betray` · Refuse → war | bo_odellfuneral |
| y_overpass | CR | The Kid on the Overpass / Le gamin sur l'échangeur | War with Odell, or peace | Junie Odell, 15, is caught spying for their father. | Send them home with a message → `spared_junie` · Rough them up → Junie becomes an Enemy · Hire them as a runner, secretly → risky, Bond +30 | bo_junie |
| y_toofar | CR | Tommy Went Too Far / Tommy est allé trop loin | Tommy in crew, a collection | Tommy beat a man badly on a collection. He's in the hospital. | Hide Tommy → `covered_tommy`, ++Heat · Give him up → −Heat, crew trust drops, Tommy an Enemy · Send him out of state → −Cash | kp_trial (Tommy may testify) |
| y_haul | CR | The Long Haul / Le long trajet | Lulu in crew | Lulu offers a Miami run: three weeks, big money. | Send Lulu → +Cash later, risk · Go yourself → three weeks fast-forwarded, crew left alone · Refuse | bo_lulu |
| y_suds | CR | The Laundromat / La laverie | Cash ≥ 2,000 | The Suds-n-Duds is for sale. | Buy it → front, clean money · Buy it in Grace's name → +Bond Grace, she's exposed · Pass | Ending *Clean Money* |
| y_twobooks | CR | Two Sets of Books / Deux comptabilités | Grace is a partner | Grace finds your second set of books. | Tell her the truth → she decides, +Bond if she stays · Lie → hidden −Bond that surfaces later · Propose → wedding | y_wedding |
| y_wedding | CR | A Wedding on Laundry Row / Un mariage rue des Laveries | Engaged | Pops wants to give the toast. Brody turns up uninvited. | Let Brody stay → he's in the photos · Throw him out → Brody insulted · Hold it far from home → −Heart | bo_board, bo_ia |
| y_child | CR | A Child / Un enfant | Partner, yearly chance | A child is born. You name them. | Raise them on Laundry Row → +Heart, risk · Move to the suburbs → safety, −Respect | Heir candidate |
| y_plant | CR | The Plant Closes / L'usine ferme | 1982 | Earl's plant shuts. Three hundred men are asking you for work. | Hire them as lookouts → bigger crew, −Heart · Fund a food pantry through Pops → ++Heart, −Cash · Do nothing | Ending *The Saint of Laundry Row* |
| y_unit | CR | The Gang Unit / La brigade des gangs | Heat ≥ 60 | Downtown detectives are photographing your corners. | Lie low two weeks → −income · Hire a lawyer → −Cash · Move the operation → corners contested | bo_board |
| y_cough | CR | Pops Coughs / Pops tousse | 1984 | Pops is sick. Someone has to keep the numbers book. | Pay the hospital → −−Cash, ++Bond Pops · Take over the book → ++Respect · Ask Robin to mind the store | bo_popslast |
| y_robin | CR | Robin at the Crossroads / Robin à la croisée | Robin 17 | Robin has a college acceptance, and wants in anyway. | Pay for college → Robin goes straight · Bring Robin in → crew member, mother furious · Let Robin choose → decided by trait | Heir type |
| y_notebook | CR | Deacon's Notebook / Le carnet de Deacon | Deacon in crew | Deacon has a plan to take the Avenue, and wants a real cut. | Agree and give 20% → loyal · Agree, pay nothing → hidden resentment · Refuse | bo_chairs |
| y_goldstar | CR | The Old Man Remembers / Le vieux se souvient | Targeting Gold Star Loans | The fence at Gold Star offers what he knows about `{power}` in exchange for staying safe. | Buy his notes → intel, Black Book clue · Threaten → +Heat · Leave him be | kp_lastpage |
| y_booked | CR | Booked / Au poste | Heat high and a failed operation | Arrested. Seventy-two hours. | Call a lawyer → −Cash · Stay silent → +Respect, risk of 90 days · Talk → −Heat, `snitched` (permanent) | kp_trial, bo_chairs |
| y_ninety | CR | Ninety Days / Quatre-vingt-dix jours | Short sentence | Three months inside, fast-forwarded. Leland Shaw, an old bookkeeper, eyes you. | Learn from him → *Bookish*, Black Book lead · Protect him → he owes you · Keep away | kp_lastpage |
| bo_table | BO | The Owner's Invitation / L'invitation | Reach Boss | `{power}` invites you to their table: tribute, or war. | Pay tribute → peace, −Cash weekly · Refuse → city war · Ask for a district → Respect check | kp_commission |
| bo_board | BO | A Name on a Board / Un nom au tableau | Sustained Heat, 1986+ | Iris Calder tells you: Margaret Hale has your photo on her board. | Lawyer up → −Cash · Clean up → fewer operations, launder · Find out who feeds her → 1 action | arc Hale |
| bo_static | BO | Static on the Line / Grésillements | Hale beat 2 | Your phone clicks. | Use pay phones → orders cost more · Feed false information (Deacon) → may burn an ally · Ignore it → Hale +1 | kp_trial |
| bo_sergeant | BO | Sergeant Brody / Le sergent Brody | `brody_envelope` held 5+ years | Brody is in Vice now. Bigger envelopes, or he's done. | Pay more → −Cash, Inside man · Cut him off → he's bitter · Own him fully → `brody_owned` | bo_ia |
| bo_ia | BO | Internal Affairs / Les bœuf-carottes | `brody_owned`, 1988 | IA has Brody. He can save himself by giving them you. | Pay his lawyer → −−Cash · Let him choose → depends on Bond · Make him disappear → −−−Heart, `brody_gone` | Ending *Brody's Badge* |
| bo_odellfuneral | BO | Marcus Odell's Funeral / L'enterrement d'Odell | Odell dies (war or illness) | The whole Yards is at the church. | Attend and pay respects → +Bond Junie · Send flowers · Take his corners that night → +territory, Junie an Enemy | bo_junie |
| bo_junie | BO | Junie Takes the Yards / Junie reprend les voies | 1989 | Junie Odell, now 24, runs the Yards and remembers the overpass. | Outcome follows `spared_junie` / Enemy / runner → alliance, war or romance | Ending *The Long Table* |
| bo_chairs | BO | Empty Chairs / Des chaises vides | Deacon resentment high, or `snitched` found out | Half your lieutenants skip Sunday. Deacon called his own meeting. | Confront him → duel of loyalties · Buy them back → −−Cash · Strike first → −Heart, Deacon gone | Ending *Betrayed at the Top* |
| bo_marsh | BO | The Councilman's Envelope / L'enveloppe du conseiller | Cash ≥ 20,000 and a front | Councilman Edwin Marsh needs money; he controls the zoning on the Rail Yards. | Fund him → politics track · Blackmail him → +Heat · Refuse | Ending *The Man Downtown* |
| bo_wave | BO | The White Wave / La Vague blanche | Era White Wave | A new product floods the city. The money is enormous; so is the damage. | Sell it everywhere → +++Cash, −−−Heart, ruin markers on the map · Ban it on your corners → rivals get richer · Sell only outside the neighbourhood | bo_nephew, *Crown of Ashes* |
| bo_nephew | BO | Kim's Nephew / Le neveu de M. Kim | You sold at home | Mr. Kim's nephew overdoses. | Pay for the funeral and pull out of Kim's block → +Heart · Deny it → −−Bond Grace · Find the dealer and make an example → +Heat | Ending epilogue lines |
| bo_iris | BO | Iris Wants an Interview / Iris veut une interview | Respect ≥ 70 | Iris Calder wants your story. | Talk off the record → Iris becomes an ally, leaks · Threaten → press war, bad headlines · Give a fake story → risky | Ending *The Reporter's Book* |
| bo_teacher | BO | Parent-Teacher Night / La réunion parents-profs | Child 8+ | The teacher asks about the bodyguard in the hallway. | Go alone → +Bond child · Send your partner · Skip it → −Bond child | kp_child |
| bo_popslast | BO | Pops' Last Number / Le dernier numéro de Pops | Pops sick for 2+ years | Pops dies. He leaves you the store, and a sealed envelope. | Open it now → Black Book page (The Bench) · Keep it sealed until the end · Give it to Robin | kp_lastpage, lc_robin |
| bo_lulu | BO | Lulu in Custody / Lulu en garde à vue | Lulu on runs | Lulu is caught with a loaded trunk. She isn't talking, yet. | Pay bail and a lawyer → −−−Cash · Leave her → −−Bond, likely witness · Send a message to keep quiet → +fear, −Heart | kp_trial |
| bo_rain | BO | Car in the Rain / Une voiture sous la pluie | City war high | Someone tries to kill you. Your driver is hit. | Retaliate → war escalates · Hide your family → −income, +safety · Sue for peace → −Respect | May start an heir handover |
| bo_storm | ANY | The Blizzard / Le blizzard | Winter, random | The city is snowed in for a week. Old people are stuck in walk-ups. | Send the crew with groceries → +Heart · Use the cover for an operation → +territory, odds better · Stay in | Resident reactions |
| bo_thanks | ANY | Thanksgiving / Thanksgiving | November | Dinner at your mother's. One empty chair. | Tell the story behind the empty chair · Change the subject · Leave early for business | Family Bond |
| kp_commission | KP | The Long Table / La grande table | You control a city plus a second one | Three bosses propose a council of equals. | Join as an equal → peace path · Demand to lead → Respect check · Refuse and plan to take everything | Endings *The Long Table* / *The Last Kingpin* |
| kp_hearings | KP | Hearings / Les auditions | National Heat or politics track | A Senate committee subpoenas you. | Testify → perjury risk · Plead the Fifth → +Respect, +Heat · Send your lawyer and leak against Hale | Ending *The People v.* |
| kp_hill | KP | The House on the Hill / La maison sur la colline | Cash very high | A mansion outside the city. Your family wants it; the block watches you go. | Buy it → −Heart · Stay on Laundry Row → +Heart · Buy it and fund the block → −Cash | Ending *The Saint of Laundry Row* |
| kp_child | KP | Your Child's Choice / Le choix de ton enfant | Child 16 | Your child wants in, or wants out forever. | Bless it → heir ready · Forbid it → heir may leave · Send them away to school → clean heir | Heir rules |
| kp_lastpage | KP | The Last Page / La dernière page | 9+ Black Book pages | Leland Shaw: the last page names who really runs The Table and the Badges. | Publish through Iris → Black Book ending · Use it as leverage → power path · Burn it → no one ever knows | Ending *The Black Book* |
| kp_offer | KP | Hale's Offer / L'offre de Hale | Hale arc at 5 | Immunity, for every name above and below you. | Flip → *The Witness* · Refuse → trial · Counter with the Black Book → bargain | Endings |
| kp_trial | KP | The People v. You / Le peuple contre toi | Indicted | Trial week. Each witness is someone from your past. | Every old choice decides whether that witness appears (`covered_tommy`, `snitched`, Lulu's Bond, Brody's fate) | Ending *The People v.* or acquittal |
| kp_dutch | KP | Dutch's Last Favour / La dernière faveur de Dutch | Dutch alive and Bond ≥ 0 | Dutch, grey now, warns you about a hit from your own side. | Trust him → coup foiled · Suspect him → lose an ally, or he was the hit | bo_chairs |
| kp_mother | KP | Mother's Funeral / L'enterrement de maman | Mother dies (age or event) | She kept every Ledger clipping about you, in a shoebox. | Speak honestly → +Heart · Tell the family legend · Don't speak | `promise_mom` recalled |
| lc_stoop | LC | Thirty Years Later / Trente ans après | After the finale | A kid on Dutch's old stoop asks who you were. | Tell the truth · Tell the legend · Say nothing → tone of the epilogue | Calls back to s16_morning |
| lc_robin | LC | Robin's Toast / Le toast de Robin | Robin alive | At your sixtieth birthday, Robin raises a glass and says what you were. | (Text depends on Bond and the path Robin took) | Epilogue |
| lc_store | LC | Pops' Store / L'épicerie de Pops | You own the store | The store is still open. Who's behind the counter? | Your child · A neighbour · It's closed | Epilogue line |
| he_name | HE | The Name Carries On / Le nom continue | Heir takes over | The funeral, or the sentencing. A list of who came, and three grudges named aloud. | Take the name → inherit Family Name and grudges · Change your name → −Respect, half the grudges forget · Sell out and leave → early ending *Bus Out of Town* | Heir rules |
| he_visit | HE | Visiting Day / Jour de parloir | Predecessor in prison | Behind the glass, the old boss. | Ask for advice → counsel card each season · Ask where the stash is → +Cash · Say you'll do it your way → +Respect, −Bond | Prison counsel |
| he_debts | HE | The Old Debts / Les vieilles dettes | Inherited debt | A creditor comes for what the old boss owed. | Pay → −Cash · Renegotiate → Respect check · Refuse → the grudge passes to you | Grudge stays alive |
| he_steward | HE | The Steward / L'intendant | Heir was under 16 | A crew member ran things until you came of age (fast-forwarded). The books are short. | Forgive → +Bond · Punish → +Respect, −crew · Keep them as advisor | Regent loyalty |

### 4.2 Multi-year arcs (13)

| Arc | People | Span | Beats (counter steps) | Pays off in |
|---|---|---|---|---|
| **Pops' Debt** / La dette de Pops | Pops Ellery | 1980–1988 | s16_rent → ck_package → (knows the bank) → y_cough → bo_popslast → lc_store | Black Book page; *Saint*, *Clean Money* |
| **Brody's Envelope** / L'enveloppe de Brody | Hal Brody | 1980–1990 | s16_hello → ck_tip → ck_talked → bo_sergeant → bo_ia | *Brody's Badge*; trial witness |
| **Dutch Comes Home** / Le retour de Dutch | Dutch Mahler | 1980–1993 | s16_morning → ck_letter → y_dutchhome → kp_dutch | Coup foiled or betrayal |
| **Two Sets of Books** / Deux comptabilités | Grace Kim (or Sol Herrera) | 1980–1995 | s16_window → ck_fee → ck_dance → y_twobooks → y_wedding → bo_nephew → subpoena | Spouse, heirs, *Clean Money*, or she leaves |
| **Robin** | Your sibling | 1980–1995 | s16_sneakers → ck_report → y_robin → bo_popslast → lc_robin | Heir; the family's straight life |
| **Deacon's Ambition** / L'ambition de Deacon | Deacon | 1980–1992 | s16_three → y_notebook → bo_static → bo_chairs | *Betrayed at the Top*, or consigliere |
| **Lulu's Wheels** / Les roues de Lulu | Lulu Reyes | 1981–1991 | y_haul → routes to Miami → bo_lulu → kp_trial | Witness or lifelong loyalty |
| **Tommy's Fuse** / La mèche de Tommy | Tommy Vance | 1980–1993 | s16_three → y_toofar → (dies for you, or) kp_trial | Trial; heir bodyguard |
| **The Odell Line** / La lignée Odell | Marcus and Junie Odell | 1980–1995 | s16_sneakers → ck_jumped → y_odell → y_overpass → bo_odellfuneral → bo_junie | *The Long Table*, war, or romance |
| **The Case** / Le dossier | Margaret Hale | 1986–1995 | y_unit → bo_board → bo_static → subpoenas → kp_offer → kp_trial | *The People v.*, *The Witness* |
| **The Ledger Reporter** / La journaliste | Iris Calder | 1984–1995 | bo_board (tip-off) → bo_iris → kp_lastpage | *The Reporter's Book*, *The Black Book* |
| **The Plant** / L'usine | Earl Duncan | 1980–1990 | s16_bell → y_plant → union pension fund offer (BO) | *Straight Life*, *Saint* |
| **The Black Book** / Le Livre noir | Leland Shaw, Pops | 1983–1995 | y_ninety → y_goldstar → bo_popslast → kp_lastpage (and pages from `data/book.ron`) | *The Black Book* |

---

## 5. Heirs

**When it happens.** Death, a sentence of 10 years or more, or a voluntary handover (an action from Boss stage onwards: *step back*). Short sentences (under 2 years) are fast-forwarded with a prison storylet and don't change the character.

**Who can inherit**, in this order unless the player has *named an heir* (an action available from age 25):
1. A child aged 14 or over.
2. Robin, if alive, Bond ≥ 0, and not in a straight life locked by `y_robin` (a college Robin can still step in, with *Clean* start bonuses).
3. A protégé: a crew member with Bond ≥ 60 and no betrayal flag.
4. A child under 14: the **Steward** rule applies. A crew member runs things in a fast-forward until the child turns 16 (he_steward), and the regent's loyalty decides how much survives.

No eligible heir means the life ends and the ending is chosen from §6.

**What passes down**

| Thing | Rule |
|---|---|
| Cash | 50% after death (funeral, taxes, people helping themselves). After prison: the hidden stash only (30%), unless he_visit reveals more |
| Corners | Corners guarded by a crew member with Bond ≥ 50 stay yours. The rest become *contested*, shown on the map in the first week |
| Respect | The heir starts at half the predecessor's Respect, plus the **Family Name** bonus |
| Family Name | A bloodline reputation, −3 to +3, built from big public acts (held promises, mercy, famous betrayals). Each step opens or shuts doors: residents, rival respect, Hale's interest |
| Grudges | The three strongest Enemies carry over at half intensity. Their names are read out at he_name |
| Debts and favours | Carry over in full. The Ledger lists them on the heir's first page |
| Ledger | All past entries stay. Callbacks can fire for the heir ("*Your father hid Tommy in '83. Tommy hasn't forgotten.*") |
| Traits | One trait inherited from the predecessor; one from how the heir grew up (decided by earlier family storylets) |
| Relationships | Family keep their Bond. Crew start at half Bond and must be won again |

**The heir's first week.** A black-bordered edition of The Daily Ledger: *THE NAME CARRIES ON*. One card (he_name) with three choices. Then the map focuses on the contested corners and one goal appears: *"Hold what's left for four weeks."* If the predecessor is in prison, they become a **counsel card** each season (he_visit), a living mentor behind glass. A late arc can bring them out early.

The campaign timeline doesn't change when play passes to an heir. The heir finishes the story; it doesn't restart. An heir who takes over in old age plays the Last chapter as their own.

---

## 6. Endings

**Timeline (decided 21 Dec 2026).** Weekly turns run from 1980 to the end of 2004. From January 2005 the Last chapter makes old age playable at one turn per year. The full ending is decided when the old character dies or retires, or earlier on a terminal event (early endings). The game checks endings in priority order; the first whose conditions are met wins. Each ending prints a front page and an epilogue looking back on 1980–2005 and forward to the heir. Conditions below that say "in 1995" now read "at the end of the life".

### Full endings (14)

| Ending (EN / FR) | Conditions | Headline and epilogue |
|---|---|---|
| **The Last Kingpin** / Le dernier parrain | Refused kp_commission; control most of the national map | **ONE NAME FROM COAST TO COAST.** Every corner in America pays the same house. The paper can't find anyone who will say the name out loud. |
| **The Long Table** / La grande table | Joined or led the council; Junie or two other bosses allied | **PEACE AT THE TABLE.** The bosses split the map and the shootings stop. Nobody voted for this peace, but the neighbourhood sleeps through the night. |
| **The Black Book** / Le Livre noir | Published the last page through Iris | **THE BOOK IS OPEN.** Judges, captains and family men named on twelve pages. The empire you built goes down with them, and you go down first, smiling. |
| **Clean Money** / L'argent propre | Fronts produce most of your income; Heat < 30 in 1995 | **LOCAL BUSINESSMAN HONORED.** The laundromat became forty laundromats. Only Grace knows which ledger was the real one. |
| **The Man Downtown** / L'homme de la mairie | Politics track complete (Marsh re-elected, zoning won) | **COUNCILMAN'S FRIEND BUILDS THE NEW YARDS.** Nobody gets elected without your blessing. You never ran for anything. |
| **The Saint of Laundry Row** / Le saint de la rue des Laveries | Heart ≥ 80; banned the White Wave; funded the pantry or the block | **THE STREET THAT TOOK CARE OF ITS OWN.** Crime paid for the clinic and the church roof. The neighbourhood will never testify against you, and never forgets what you were. |
| **The People v.** / Le peuple contre | Convicted at kp_trial | **GUILTY ON ALL COUNTS.** Margaret Hale walks down the courthouse steps into the flashbulbs. You're led out the side door, past the people you made witnesses. |
| **The Witness** / Le témoin | Flipped at kp_offer | **STAR WITNESS VANISHES.** Fourteen convictions, one new name in a town with no corners. You water a lawn now, and check every car that slows down. |
| **Crown of Ashes** / La couronne de cendres | At the top, with Heart < 20 and fewer than 2 people at Bond ≥ 50 | **THE KING OF AN EMPTY BLOCK.** You won. The stoop is boarded up, your mother's chair is empty and nobody calls. |
| **Betrayed at the Top** / Trahi au sommet | bo_chairs lost, or kp_dutch misjudged | **BOSS FOUND IN THE RIVER; LIEUTENANT TAKES OVER.** The crew you built kept the business and changed the name on the door. |
| **The Reporter's Book** / Le livre de la journaliste | Iris an ally; your story told on your terms | **"CORNER TO COAST": THE BOOK EVERYONE'S READING.** Iris's book makes you a legend and a warning. Kids on Laundry Row quote it. |
| **Brody's Badge** / L'insigne de Brody | Brody arc resolved: he arrests you, or retires on your money | **VETERAN COP CLOSES HIS LAST CASE.** Brody kept one promise in thirty years. You were it, one way or the other. |
| **Dynasty** / La dynastie | A third generation is in power in 1995, Family Name ≥ +2 | **THE FAMILY BUSINESS.** Three generations of the same name on Laundry Row. The heir's children are in private school, and nobody asks where the tuition comes from. |
| **Ghost** / Le fantôme | Cash very high, Heat ≥ 80, a planned exit (Lulu's route) | **WANTED MAN LEFT ON A BOAT, POLICE SAY.** Last seen at the docks. The map shows the boat sailing into fog marked *Coming Soon*. |

### Early endings (6, usually reached at 2 to 6 hours)

| Ending | Conditions | Headline |
|---|---|---|
| **Gone Too Young** / Parti trop jeune | Death before age 21 with no heir | **TEEN SHOT ON LAUNDRY ROW.** A candle on Dutch's stoop for a week, then rain. Robin keeps the clipping. |
| **Upstate** / Là-haut | Sentence of 10+ years with no heir | **TWENTY YEARS FOR CORNER BOSS.** Letters come for a while. The corner has a new kid on it by spring. |
| **Straight Life** / La vie rangée | `legit` kept, Respect < 20, chose Earl's path at ck_eighteen | **LOCAL GRAD JOINS THE LINE.** Nineteen years on the line, like Earl. You still walk past the stoop and nod. |
| **Bus Out of Town** / Le bus pour ailleurs | Chose to leave (he_name, or a crisis card) | **NOBODY KNOWS WHERE THEY WENT.** One ticket, one bag. Your mother gets a postcard every Christmas with no return address. |
| **Pops' Store** / L'épicerie de Pops | Inherited the store before 23 and quit the street | **CORNER STORE REOPENS UNDER NEW OWNER.** You sell bread and lottery tickets. The numbers book stays in the drawer, unopened. |
| **The Informer** / L'indic | `snitched` plus a second deal with the police before Boss stage | **SOURCE BURNED; FAMILY RELOCATED.** You never found out who leaked your name. Neither did the people looking for you. |

**Protection in the first year.** Before the end of 1980, lethal outcomes become hospital stays plus losses, and arrests end in release. The earliest possible ending is therefore around two hours in. Every early ending is written as a complete story, not a "game over", and it ends with **Start a new life**. Each ending is recorded in an **Archive of Lives**: a shelf of front pages that motivates a collector without giving any gameplay advantage.

---

## 7. Pacing (target: 10–15 hours)

### Time budget

| Stage | Years | Weeks | Weeks actually played (rest fast-forwarded) | Minutes per played week | Hours |
|---|---|---|---|---|---|
| Childhood is over + Corner kid | 1980–82 | 104 | ~90 | 1.0 | 1.5 |
| Crew | 1982–86 | 208 | ~140 | 1.2 | 2.8 |
| Boss | 1986–92 | 312 | ~150 | 1.5 | 3.8 |
| Kingpin | 1992–2005 | 676 | ~170 | 1.8 | 5.1 |
| Last chapter (old age, one turn per year) | 2005 on | 20–45 turns | ~25 | 2.5 | 1.0 |
| **Total** | | | ~575 | | **≈ 14.2 h** |

An heir handover adds about 10–20 minutes. Early endings fall at 2 to 6 hours because the protection ends after 1980 and the first big risks (y_booked, bo_rain) come in years 3 to 7.

### Story density

- **Played weeks**: about 70% of weeks show at least one story card; a third show two.
- **Per year**: about 35–45 cards early, 25–35 later (bigger decisions, more weight each), 6 to 10 arc beats, 1 birthday, 4 seasonal beats, 1 Year in the Ledger.
- **Content budget**: a full run shows about 600 cards. The 70 above are the backbone. Writing at least 250 Situations (with variables such as `{power}`, names and places) and up to 350 gives enough variety for a second life to feel different.

### The two time buttons

- **End the week** (stay on the block): the full take comes in, and up to 2 unspent energy is carried over the usual maximum (8/6).
- **Leave town**: the player is away until somebody needs them, 8 weeks at most. Each week: Heat −12 on top of the usual cooling, Health +4, the wounded mend twice as fast; in exchange 60% of the take, Respect −1, and no energy carried.
- Leaving town **stops** for: a story card, a card that follows from the player's own moves, a threat, a truck in trouble, a lost corner, news of a city, Heat crossing 80, Health falling below 40, a promotion. Small business and birthdays pass and are written in the Ledger; the small cards come back later.
- The button appears once childhood is over (its ten weeks each bring a card). In prison one button passes the weeks (no deal, no energy kept). In the last chapter one button lives a year.
- Weeks away can't cause a major loss. A threat waits for a deliberate answer, as required by `CLAUDE.md` (no destructive offline timers).
- The calendar's pages fall with the running total, then one line says what the trip brought and cost.

### When the big arcs land

| Year | Landmark |
|---|---|
| 1980 | Dutch's arrest, Pops, Brody, first crew member, the first goal "own the stoop" |
| 1982 | Earl's plant closes; age 18; promotion to Crew |
| 1983 | Dutch comes home |
| 1984 | Pops gets sick; romance and the wedding window |
| 1985–86 | The Odell sit-down, the White Wave arrives, promotion to Boss |
| 1986–88 | Hale opens the case; Brody's Internal Affairs crisis; Pops dies |
| 1989 | Junie Odell takes the Yards; Deacon's empty chairs |
| 1990–92 | The Long Table; promotion to Kingpin |
| 1993–2000 | Hearings, Hale's offer, the trial, the crack era's aftermath, children turn 16 |
| 2001–04 | The world changes; the block gentrifies; the last Black Book page |
| 2005 on | Old age, one year per turn: the heir, cold cases, the last birthday, the ending |

### Always one clear next goal

| Stage | What the player is aiming for |
|---|---|
| Childhood is over | Own Dutch's stoop and get your first crew member |
| Corner kid | Hold three corners of Laundry Row, keep your family afloat, turn 18 free |
| Crew | Win two districts, choose a partner, deal with Dutch and Odell |
| Boss | Take the city from `{power}`, stay ahead of Hale, keep your people loyal |
| Kingpin | Choose what America becomes: rule it, share it, clean it, or expose it |
| Last chapter | Choose who carries the name, settle or face the old debts, and decide how you'll be remembered |

---

## 8. Risks and how to avoid them

| Risk | Why it would hurt | How to avoid it |
|---|---|---|
| **Too many numbers** | The phone screen turns into a spreadsheet and new players quit | Six stats, one Bond per person, traits as words. Flags never appear as a list. Introduce one stat per week of the opening |
| **Repeated cards** | A life sim feels fake the moment the same event comes back | Per-card cooldowns, deck reshuffle against state (Reigns), at least 250 Situations, variables for names and places |
| **Opaque checks** | Trial-and-error deaths, as critics described in Long Live the Queen | Odds in words on every risky choice, exact percent on tap, and a "why" line after each outcome |
| **The grind of 780 weeks** | Weeks feel like chores between stories | Fast-forward with hard stops, more weight per card later on, stage changes every 2 to 4 years |
| **Losing track of a callback** | A consequence feels random | Every callback card quotes the Ledger line that caused it. The Year in the Ledger repeats open threads |
| **Confusing heir handover** | The player doesn't know who they are now | Black-bordered edition, three named grudges, contested corners highlighted, a four-week goal, the old boss as counsel |
| **No rewind feels harsh** | Losing a beloved character causes anger and rage-quits | First-year protection, odds shown in advance, consequences of a bad roll that are interesting rather than fatal, early endings written as real stories, three parallel save slots |
| **Arcs tangling** | Content contradicts itself (a dead man shows up at a wedding) | One counter per arc. "Alive" and "in prison" flags are required on every card that names a person. Automated tests check that every card has a reachable trigger |
| **Glamorising crime** | Clashes with the stated tone and the brand | Costs stay visible: ruin markers on the map, residents' lines, the Crown of Ashes ending, mother and Robin as constant mirrors |
| **Manipulative hooks** | Contradicts the owner's "healthy addictive" goal | No timers, energy, streaks, loot boxes or real-money purchases. The pull comes from open story threads, goals and the Archive of Lives |
| **Text walls on a phone** | Unreadable on small screens | 60-word limit per card, two or three buttons, a large font, everything reachable with one thumb |
| **French translation** | Gendered French breaks with a non-binary player character | Write every card with the existing gender markers resolved by `engine::gendered` from day one. Each event title has an EN/FR pair in this doc |
| **Too short or too long** | Misses the 10–15 hour target | Track minutes per week in playtests and tune by changing card density and fast-forward rules, not by padding |

---

## Sources

- Emily Short, "Storylets: You Want Them" (2019): https://emshort.blog/2019/11/29/storylets-you-want-them/
- Emily Short, "Beyond Branching: Quality-Based, Salience-Based, and Waypoint Narrative Structures" (2016): https://emshort.blog/2016/04/12/beyond-branching-quality-based-and-salience-based-narrative-structures/
- Emily Short, "Pacing Storylet Structures" (2020): https://emshort.blog/2020/01/21/pacing-storylet-structures/
- Emily Short, storylets tag (survey of the design space, terminology notes): https://emshort.blog/tag/storylets/
- Failbetter Games, "Don't Poke That: Narrative Engineering Principles, Part 1" (2011): https://www.failbettergames.com/news/dont-poke-that-narrative-engineering-principles-part-1
- Failbetter Games, StoryNexus developer diary 2: https://www.failbettergames.com/news/storynexus-developer-diary-2-fewer-spreadsheets-less-swearing
- François Alliot, "Game Design Deep Dive: Creating an adaptive narrative in Reigns": https://www.gamedeveloper.com/design/game-design-deep-dive-creating-an-adaptive-narrative-in-i-reigns-i-
- GDC 2017, "The Casual (but Regal) Swipe: Creating Game Mechanics in Reigns": https://gdcvault.com/play/1024278/The-Casual-(but-Regal)-Swipe
- Rowan Kaiser, "The Surprising Design of Crusader Kings II" (interview with Henrik Fåhraeus): https://www.gamedeveloper.com/design/the-surprising-design-of-i-crusader-kings-ii-i-
- GDC Vault, "Emergent Stories in Crusader Kings II": https://gdcvault.com/play/1020175/Emergent-Stories-in-Crusader-Kings
- Leigh Alexander, "Threats, luggage and mild peril: Designing 80 Days": https://www.gamedeveloper.com/design/threats-luggage-and-mild-peril-designing-i-80-days-i-
- Pocket Gamer.biz, "Rewriting the text adventure: the making of 80 Days": https://www.pocketgamer.biz/rewriting-the-text-adventure-the-making-of-80-days
- Game Informer, interview on The Banner Saga's design: https://www.gameinformer.com/games/the_banner_saga/b/pc/archive/2013/12/30/chatting-the-banner-saga-design-with-ex-bioware-developer
- Jeffery Klaehn, interview with David Dunham (Loading journal): https://loading.journals.publicknowledgeproject.org/index.php/loading/article/view/166
- Game Developer, "How Six Ages builds a game around the power of myth": https://www.gamedeveloper.com/design/how-i-six-ages-i-builds-a-game-around-the-power-of-myth
- PC Gamer, "Your skills talk to you in Disco Elysium": https://www.pcgamer.com/au/your-skills-talk-to-you-in-disco-elysium-an-inventive-rpg-that-keeps-impressing/
- PC Gamer, Long Live the Queen review: https://www.pcgamer.com/au/long-live-the-queen-review
- Emily Short, "Long Live the Queen (Hanako Games)": https://emshort.blog/2015/07/21/long-live-the-queen-hanako-games/
- SiliconANGLE, on Sunless Sea's postmortem: https://siliconangle.com/2015/03/04/sunless-sea-creator-on-his-biggest-mistake-when-making-the-indie-hit/
- BitLife App Store listing: https://apps.apple.com/US/app/id1374403536
- Game Developer, "Exploitative game design beyond the F2P debate": https://www.gamedeveloper.com/design/exploitative-game-design-beyond-the-f2p-debate
- Bournemouth University, CHI paper on dark patterns and SDT: https://eprints.bournemouth.ac.uk/42451/1/PACMHCIv10i7-4290.pdf
- Steam listing, "Don't Sleep With The Fishes": https://store.steampowered.com/app/4834070/

**What I couldn't verify.** I found no Candywriter interview explaining BitLife's design, so BitLife is cited only through its store page. Several claims (the Sunless Sea postmortem, the Banner Saga quotes, the Reigns card cooldown) come from secondary write-ups or search snippets, not from the original talks; the GDC videos and transcripts weren't read. The KoDP advisors note and the Wire/Goodfellas references come from general knowledge, not from fetched sources. All time estimates are design targets, not playtest data.
