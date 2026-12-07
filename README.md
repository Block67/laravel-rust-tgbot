# Vigie

**Vérifiez avant de payer.** Vigie vérifie une adresse crypto, un site web, un numéro de téléphone, un e-mail ou un compte Telegram. Il croise les signalements de la communauté avec les données publiques : blockchains, registres de domaines, listes de phishing.

Le projet contient aussi un **bot Telegram d'alertes « baleines » Bitcoin**, qui annonce les gros transferts de BTC à chaque nouveau bloc.

Construit avec [Laravel for Rust](https://laravel.com/rust/docs) 0.2, Inertia v3, Vue 3, TypeScript et Tailwind CSS v4, sur PostgreSQL.

---

## Sommaire

- [Fonctionnalités](#fonctionnalités)
- [Prérequis](#prérequis)
- [Installation](#installation)
- [Configuration](#configuration)
- [Lancer en développement](#lancer-en-développement)
- [Brancher le bot Telegram](#brancher-le-bot-telegram)
- [Architecture](#architecture)
- [Commandes](#commandes)
- [Tests et qualité](#tests-et-qualité)
- [Sources de données](#sources-de-données)
- [Modération et données personnelles](#modération-et-données-personnelles)
- [Limites connues](#limites-connues)
- [Pistes](#pistes)

---

## Fonctionnalités

### Vérification

On colle une valeur dans la recherche (page d'accueil ou `/check?q=…`). Vigie **reconnaît tout seul son type**, la vérifie et donne un niveau de risque : *aucun signal*, *prudence*, *risque élevé* ou *fraude signalée*.

| Type | Reconnu | Ce que Vigie vérifie |
| --- | --- | --- |
| Adresse Bitcoin | `bc1…`, `1…`, `3…` (somme de contrôle validée) | Solde, total reçu, nombre de transactions |
| Adresse Ethereum / EVM | `0x` + 40 caractères hexa | Solde ETH, solde USDT, portefeuille ou contrat |
| Adresse Tron | `T…` (somme de contrôle validée) | Solde TRX, solde USDT, ancienneté du compte |
| Site web | URL ou nom de domaine | Date de création du domaine, imitation d'une marque connue, punycode, Google Safe Browsing (si une clé est fournie) |
| Téléphone | Format international, ou national avec le pays par défaut | Pays, type de ligne, numéros virtuels (VoIP) et surtaxés |
| E-mail | `nom@domaine` | Imitation de marque dans le domaine, ou dans le nom quand l'adresse est gratuite (Gmail…) |
| Compte Telegram | `@nom` ou `t.me/nom` | Imitation de marque (`@metamask_support`…) |

Les signalements **publiés** pour la valeur s'affichent sous le résultat. Si au moins un existe, le risque passe à « élevé », et à « fraude signalée » à partir de trois.

### Signalements et modération

- N'importe qui peut signaler une arnaque sur `/reports/create`. Le formulaire demande le type d'arnaque, un récit d'au moins 30 caractères, des preuves facultatives, un contact privé facultatif et une case à cocher pour certifier que le signalement est sincère.
- Chaque signalement reste **en attente** jusqu'à ce qu'un modérateur le publie ou le rejette sur `/admin/reports`.
- Limites anti-abus : 10 signalements par heure et 20 vérifications par minute par client.

### Bot Telegram

| Commande | Effet |
| --- | --- |
| `/verifier <valeur>` | Vérifie une valeur et renvoie un lien vers le rapport complet |
| *une valeur envoyée seule* | Même chose que `/verifier` |
| `/signaler [valeur]` | Lien vers le formulaire de signalement, déjà rempli |
| `/start` | S'abonner aux alertes baleines |
| `/seuil 500` | Choisir le montant minimum des alertes (en BTC) |
| `/dernieres` | Les 5 dernières baleines |
| `/stop` | Arrêter les alertes |

Le bot répond directement dans la réponse au webhook, sans appel sortant pour les commandes.

### Alertes baleines

Chaque minute, le planificateur regarde s'il y a de nouveaux blocs Bitcoin. Il rattrape au plus 3 blocs après une coupure. Chaque bloc est analysé dans un job :

- un transfert d'au moins `WHALE_MIN_BTC` est enregistré, sans compter la monnaie rendue à l'expéditeur ;
- il est envoyé au canal à partir de `WHALE_CHANNEL_MIN_BTC`, et à chaque abonné dont il dépasse le seuil ;
- un abonné qui bloque le bot est désabonné automatiquement ;
- si Telegram renvoie un code 429 (trop de requêtes), l'envoi est réessayé plus tard.

La **Mini App** (`/app`) affiche les baleines des dernières 24 h et permet de régler ses alertes. L'utilisateur y est identifié par la signature `initData` de Telegram, vérifiée côté serveur.

---

## Prérequis

- **Rust** 1.99 ou plus récent (édition 2024)
- **Node.js** 22 ou plus récent, avec npm
- **PostgreSQL**. L'utilisateur de la base doit pouvoir créer des bases : les tests en créent une copie par test.
- Facultatif : le CLI `laravel`. Sinon, remplace `laravel <commande>` par `cargo run -- <commande>`.
- Pour le bot Telegram en local : un tunnel HTTPS comme [ngrok](https://ngrok.com).

## Installation

```bash
git clone <url-du-depot> vigie && cd vigie

cp .env.example .env        # puis remplis DATABASE_URL, voir plus bas
npm install

laravel migrate             # crée les tables
laravel admin:create        # crée ton compte modérateur (mot de passe saisi en masqué)
```

`DATABASE_URL` a la forme `postgres://utilisateur:motdepasse@127.0.0.1:5432/vigie`. Si le mot de passe contient `@`, `:` ou `/`, encode-le (`@` s'écrit `%40`).

## Configuration

Les réglages propres à Vigie, dans `.env` :

| Variable | Défaut | Rôle |
| --- | --- | --- |
| `APP_URL` | `http://localhost:8000` | URL publique, utilisée dans les liens du bot et la Mini App |
| `PHONE_DEFAULT_REGION` | `CI` | Pays supposé pour un numéro tapé sans `+` (code ISO : `FR`, `SN`, `CM`…) |
| `GOOGLE_SAFE_BROWSING_KEY` | *(vide)* | Clé gratuite [Google Safe Browsing](https://developers.google.com/safe-browsing/v4/get-started). Sans elle, ce contrôle est sauté |
| `TELEGRAM_BOT_TOKEN` | *(vide)* | Token donné par [@BotFather](https://t.me/BotFather) |
| `TELEGRAM_WEBHOOK_SECRET` | *(vide)* | Texte aléatoire qui protège le webhook (`openssl rand -hex 32`) |
| `TELEGRAM_CHANNEL_ID` | *(vide)* | Canal des alertes, par exemple `@mon_canal`. Le bot doit en être administrateur |
| `WHALE_MIN_BTC` | `50` | Plus petit transfert enregistré, et seuil minimum des abonnés |
| `WHALE_CHANNEL_MIN_BTC` | `100` | Plus petit transfert publié sur le canal |

Les autres variables (session, cache, file d'attente, e-mail…) sont celles du framework.

> Ne commite jamais `.env` : il contient le token du bot et le mot de passe de la base.

## Lancer en développement

```bash
npm run dev
```

Cette commande lance quatre processus, qui redémarrent quand le code change :

| Processus | Commande | Rôle |
| --- | --- | --- |
| `server` | `cargo run` | Le serveur web, sur le port 8000 |
| `queue` | `queue:work` | Les jobs : analyse des blocs, envoi des alertes |
| `schedule` | `schedule:work` | La recherche de nouveaux blocs, chaque minute |
| `vite` | `vp dev` | Le frontend, avec rechargement à chaud |

Ensuite, ouvre `http://localhost:8000`. L'espace modérateur est sur `/login`.

## Brancher le bot Telegram

1. Crée le bot avec [@BotFather](https://t.me/BotFather), puis remplis `TELEGRAM_BOT_TOKEN` et `TELEGRAM_WEBHOOK_SECRET` dans `.env`.
2. Telegram exige une URL HTTPS publique. En local :
   ```bash
   ngrok http 8000
   ```
   puis mets l'URL `https://…` obtenue dans `APP_URL`.
3. Enregistre le webhook, le menu de commandes et le bouton de la Mini App :
   ```bash
   laravel telegram:setup
   ```
   Relance cette commande à chaque fois que `APP_URL` change.
4. Facultatif : analyse tout de suite le dernier bloc, sans attendre le planificateur :
   ```bash
   laravel whales:scan
   ```

---

## Architecture

Le code est découpé en **modules métier** dans `src/modules/`. Chaque module contient ses modèles (avec factories et policies), sa configuration, ses handlers, ses jobs, ses commandes et ses routes.

```
src/
├── app.rs                  configuration de l'application (auth, routes, middleware)
├── routes/                 web.rs, api.rs : branchent les routes de chaque module
├── http/middleware/        middleware partagés (props Inertia communes)
├── config/                 configuration du framework
└── modules/
    ├── accounts/           User, connexion / déconnexion, admin:create
    ├── fraud/              vérifications et signalements
    │   ├── checks/         bitcoin, ethereum, tron, websites, phones + calcul du risque
    │   ├── handlers/       accueil, résultat, signalement, modération
    │   ├── report.rs       modèle Report, catégories, policy de modération
    │   └── bot.rs          commandes /verifier et /signaler
    ├── whales/             alertes baleines Bitcoin
    │   ├── jobs/           ScanBlock, NotifyWhale, SendAlert
    │   ├── handlers/       Mini App et API d'abonnement
    │   ├── mod.rs          routes + planificateur (check_new_blocks)
    │   └── bot.rs          commandes /start, /seuil, /stop, /dernieres
    └── telegram/           client Bot API, vérification initData, Reply,
                            telegram:setup, webhook qui renvoie chaque commande à son module

database/migrations/        toutes les migrations, nommées par module (le framework ne lit pas les sous-dossiers)
resources/js/
├── pages/Fraud/            Home, Checks/Show, Reports/Create, Moderation
├── pages/Whales/           MiniApp
├── pages/Accounts/         Login
└── components/             AppLayout (partagé), fraud/SearchBox
tests/
├── fraud/  whales/  telegram/  accounts/   un binaire de test par module
└── support/                aides partagées (signature initData…)
```

Quelques règles :

- **Une fonctionnalité va dans le module qui possède son domaine.** Un nouveau domaine a droit à son propre dossier `src/modules/<nom>/`, qui expose `web_routes` et/ou `api_routes`.
- **Les handlers restent fins** et suivent les actions CRUD (`index`, `show`, `create`, `store`, `update`…).
- **Le webhook Telegram ne contient pas de logique métier** : il lit la commande et appelle le `bot.rs` du module concerné.

Les conventions détaillées, pour les humains comme pour les agents IA, sont dans [AGENTS.md](AGENTS.md).

### Routes

| Méthode | Chemin | Module | Rôle |
| --- | --- | --- | --- |
| GET | `/` | fraud | Accueil et recherche |
| GET | `/check?q=` | fraud | Résultat d'une vérification |
| GET / POST | `/reports/create`, `/reports` | fraud | Formulaire et envoi d'un signalement |
| GET / PUT | `/admin/reports`, `/admin/reports/{id}` | fraud | Modération (modérateurs connectés) |
| GET | `/app` | whales | Mini App Telegram |
| GET / PUT | `/api/mini-app/subscription` | whales | Réglage des alertes depuis la Mini App |
| POST | `/api/telegram/webhook` | telegram | Webhook du bot |
| GET / POST | `/login`, `/logout` | accounts | Connexion des modérateurs |

## Commandes

| Commande | Rôle |
| --- | --- |
| `laravel admin:create` | Crée un compte modérateur, ou donne ce droit à un compte existant |
| `laravel telegram:setup` | Configure le webhook, les commandes et le bouton Mini App du bot |
| `laravel whales:scan [hauteur]` | Lance l'analyse d'un bloc (le dernier par défaut) |
| `laravel migrate` | Lance les migrations en attente |
| `laravel route:list` | Liste les routes |
| `laravel list` | Liste toutes les commandes |

## Tests et qualité

```bash
cargo test                    # tous les tests
cargo test --test fraud       # les tests d'un seul module
cargo test reports            # les tests dont le nom contient « reports »
cargo clippy --all-targets    # lint Rust
cargo fmt                     # formatage Rust
npm run types:check           # vérification des types Vue / TypeScript
npm run check                 # lint et formatage du frontend (check:fix pour corriger)
npm run build                 # build du frontend
```

- **Tests HTTP** : chaque test tourne sur une copie isolée de la base, créée à partir des migrations.
- **Pas de réseau** : les appels à Telegram, mempool.space, au nœud Ethereum, à TronGrid ou à RDAP sont simulés (`client::fake().prevent_stray_requests()`), donc les tests ne touchent jamais Internet.
- **Jobs** : ils sont testés directement, avec une file d'attente simulée (`queue::fake()`).

## Sources de données

Toutes gratuites. Seule Safe Browsing demande une clé.

| Source | Utilisée pour |
| --- | --- |
| [mempool.space](https://mempool.space/docs/api) | Adresses Bitcoin, hauteur des blocs, prix du BTC |
| [blockchain.info](https://www.blockchain.com/explorer/api) | Contenu complet des blocs, pour les baleines |
| Nœud public `ethereum-rpc.publicnode.com` | Soldes ETH et USDT, type d'adresse |
| [TronGrid](https://developers.tron.network/reference) | Soldes TRX et USDT, création du compte |
| [RDAP](https://about.rdap.org) via rdap.org | Date d'enregistrement des domaines |
| [Google Safe Browsing](https://developers.google.com/safe-browsing) | Sites de phishing et logiciels malveillants connus (facultatif) |
| [libphonenumber](https://github.com/google/libphonenumber) (crate `phonenumber`) | Validation et type des numéros |

Si une source ne répond pas, la vérification continue. Le résultat indique simplement « indisponible pour le moment » pour cette donnée.

## Modération et données personnelles

Publier qu'un numéro ou un site est frauduleux engage la responsabilité de l'éditeur du site (diffamation, protection des données). Vigie applique donc ces règles par défaut :

- **Rien n'est publié sans validation** par un modérateur.
- **Les numéros et les e-mails sont masqués** dans les listes publiques (`+2250•••••07`). La valeur complète n'apparaît que pour la personne qui la recherche elle-même.
- **Le contact du signaleur n'est jamais publié**. Seuls les modérateurs le voient.
- L'interface dit « signalé par N personnes » plutôt que d'accuser.
- **Un résultat sans signal n'est pas une garantie**, et l'interface le dit.

Avant une mise en ligne publique, prévois des mentions légales, une procédure de contestation et de retrait, et vérifie les règles de protection des données du pays visé.

## Limites connues

- **Imitation de marques** : la détection se limite à une liste de marques fixée dans `src/modules/fraud/checks/websites.rs`. Ajoute celles qui comptent pour ton public, par exemple les services de mobile money locaux.
- **Sites hébergés sur un service partagé** : seul le domaine est vérifié, pas le chemin. Une page de phishing sur `sites.google.com/…` hérite donc de la réputation de Google.
- **Baleines** : la séparation entre montant envoyé et monnaie rendue est une estimation, et les alertes n'arrivent qu'une fois la transaction incluse dans un bloc (environ 10 min).
- **Limites de débit** : les vérifications du bot ne sont pas encore limitées, et les API gratuites ont leurs propres plafonds.
- **Preuves** : le formulaire de signalement n'accepte pas encore de captures d'écran.

## Pistes

- Remonter le parcours des fonds jusqu'aux adresses déjà signalées.
- Listes de surveillance : prévenir sur Telegram quand une adresse surveillée bouge.
- Rapports PDF partageables.
- API publique de vérification.
- Envoi de captures d'écran dans les signalements.

---

## Licence

Voir [LICENSE.md](LICENSE.md).
