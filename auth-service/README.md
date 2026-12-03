# Auth service

Service d'authentification écrit en Rust et MongoDB.

Les utilisateurs se connectent avec **Google** : ce service est le **client OAuth 2.0**. Il conserve les utilisateurs et leurs rôles, et émet un **JWT signé** que le [task service](../task-service) accepte.

## Architecture

```
Navigateur ──► /login ──► redirection vers Google (avec un "state")
Google ──► /callback?code=...&state=...
auth service ──► Google : échange le code contre un access token
auth service ──► Google : récupère email et nom de l'utilisateur
auth service : crée ou retrouve l'utilisateur (MongoDB), signe le JWT
Navigateur ──► task service avec  Authorization: Bearer <JWT>
```

Le JWT est signé avec une **clé privée** (RS256). Le task service ne possède que la clé publique : il peut vérifier un token sans pouvoir en fabriquer.

## Lancement

### Avec Docker (recommandé)

Voir le [README de la racine](../README.md) : un seul `docker compose up --build` lance MongoDB, les clés et les deux services.

### Sans Docker

Prérequis : Rust (édition stable), MongoDB en local, OpenSSL, un projet Google Cloud avec des identifiants OAuth 2.0 (voir ci-dessous).

1. Générer la paire de clés, **depuis la racine du dépôt** :

   ```bash
   ./gen-keys.sh
   ```

   Les clés sont créées dans `keys/`. La clé privée reste dans ce service (jamais versionnée) ; la clé publique est lue par le task service.

2. Créer le fichier de configuration et le remplir :

   ```bash
   cp .env.example .env
   ```

3. Lancer :

   ```bash
   cargo run
   ```

Le service démarre sur `http://localhost:4000`. Au démarrage, il vérifie la configuration, charge la clé privée et teste la connexion à MongoDB ; en cas d'échec, il s'arrête avec un message d'erreur.

## Configuration

### Identifiants Google

Dans la [console Google Cloud](https://console.cloud.google.com/) :

1. Configurer l'**écran de consentement OAuth** (type « Externe »). Tant que l'application est en mode « test », seuls les comptes ajoutés comme **utilisateurs de test** peuvent se connecter.
2. Créer un **identifiant OAuth 2.0** de type « Application Web ».
3. Ajouter l'URI de redirection autorisée, identique au caractère près à `REDIRECT_URI` :
   `http://localhost:4000/callback`
4. Récupérer le client id et le client secret.

### Variables d'environnement

Fichier `.env` (utilisé uniquement hors Docker ; avec Docker, les valeurs viennent de `docker-compose.yml` et du `.env` de la racine) :

```
GOOGLE_CLIENT_ID=
GOOGLE_CLIENT_SECRET=
REDIRECT_URI=http://localhost:4000/callback
MONGO_URI=mongodb://localhost:27017
JWT_PRIVATE_KEY_PATH=../keys/private.pem
DEV_LOGIN=false
```

| Variable | Rôle | Valeur par défaut |
|---|---|---|
| `GOOGLE_CLIENT_ID` | Identifiant du client OAuth | obligatoire |
| `GOOGLE_CLIENT_SECRET` | Secret du client OAuth | obligatoire |
| `REDIRECT_URI` | URI de redirection après connexion Google | `http://localhost:4000/callback` |
| `MONGO_URI` | URI de connexion MongoDB | `mongodb://localhost:27017` |
| `JWT_PRIVATE_KEY_PATH` | Chemin de la clé privée qui signe les JWT (relatif au dossier du service) | `private.pem` |
| `DEV_LOGIN` | Si `true`, active la route `/dev-login` (démonstration uniquement) | désactivé |

Le fichier `.env` et les fichiers `*.pem` ne doivent **jamais** être versionnés (ils figurent dans `.gitignore`).

## Utilisation

Ouvrir dans le **navigateur** :

```
http://localhost:4000/login
```

Google peut afficher « application non vérifiée » pour une application en mode test : cliquer sur « Paramètres avancés », puis continuer.

Après la connexion, `/callback` renvoie :

```json
{ "token": "eyJhbGciOi..." }
```

Ce token s'utilise ensuite sur le task service :

```bash
curl localhost:3000/tasks -H "Authorization: Bearer <token>"
```

## Routes

| Méthode | Route | Description |
|---|---|---|
| `GET` | `/login` | Redirige vers Google (génère un `state` aléatoire) |
| `GET` | `/callback` | Reçoit le code de Google, crée ou met à jour l'utilisateur, renvoie le JWT |
| `GET` | `/dev-login?as=<nom>&role=<user\|admin>` | Délivre un JWT sans passer par Google. Uniquement si `DEV_LOGIN=true`, sinon `404` |

Les erreurs sont renvoyées au format `{ "error": "message" }` : `400` pour une requête invalide (code ou `state` manquant ou incorrect, connexion refusée, email non vérifié), `500` pour une erreur interne (le détail est affiché dans les logs).

### Mode démonstration

```bash
curl "localhost:4000/dev-login?as=ana"
curl "localhost:4000/dev-login?as=root&role=admin"
```

Cette route permet à n'importe qui de se délivrer un token, avec le rôle de son choix : elle n'est enregistrée que si `DEV_LOGIN` vaut exactement `true`, et ne doit servir qu'aux démonstrations locales. La connexion Google reste le mécanisme d'authentification réel.

## Utilisateurs et rôles

Les utilisateurs sont stockés dans la base `auth`, collection `users` :

| Champ | Contenu |
|---|---|
| `_id` | Identifiant interne, utilisé comme `sub` du JWT |
| `google_sub` | Identifiant de l'utilisateur chez Google |
| `email`, `name` | Mis à jour à chaque connexion |
| `role` | `user` (défaut, fixé à la première connexion) ou `admin` |

Le rôle n'est **pas** écrasé aux connexions suivantes. Pour promouvoir un utilisateur :

```js
// dans mongosh (avec Docker : docker compose exec mongo mongosh)
use auth
db.users.updateOne({ email: "utilisateur@exemple.com" }, { $set: { role: "admin" } })
```

L'utilisateur doit ensuite se reconnecter : le rôle est inscrit dans le token au moment de son émission.

## Contenu du JWT

```json
{ "sub": "<_id de l'utilisateur>", "role": "user", "exp": 1764000000 }
```

- Algorithme : **RS256**
- Durée de validité : **1 heure**

## Sécurité

- **`state` anti-CSRF** : un identifiant aléatoire est envoyé à Google, puis exigé au retour. Il n'est utilisable qu'une fois.
- **Email vérifié** : une connexion est refusée si Google n'a pas vérifié l'adresse.
- **Clé privée** : seul ce service peut signer des tokens.
- **Erreurs** : les détails techniques restent dans les logs et ne sont jamais renvoyés au client.
- **Route de démonstration** : `/dev-login` n'existe que si `DEV_LOGIN=true`. Elle n'est jamais active par défaut.
