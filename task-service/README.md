# Task service

API REST de gestion de tâches, écrite en Rust et MongoDB.

Toutes les routes exigent un **JWT** émis par l'[auth service](../auth-service). Chaque tâche appartient à un utilisateur, identifié par le token, et l'accès est contrôlé par rôle (RBAC).

## Architecture

```
Navigateur ──► auth service (:4000) ──► Google
     │                  │
     │             émet un JWT (RS256)
     │
     └──► task service (:3000)  ──► MongoDB (base `todo`)
              vérifie la signature du JWT
              avec la clé publique
```

Le task service ne contacte jamais l'auth service ni Google : il vérifie seulement la signature du token avec la **clé publique**. Seul l'auth service possède la clé privée.

## Lancement

### Avec Docker (recommandé)

Voir le [README de la racine](../README.md) : un seul `docker compose up --build` lance MongoDB, les clés et les deux services.

### Sans Docker

Prérequis : Rust (édition stable), MongoDB en local, OpenSSL.

1. Générer la paire de clés, **depuis la racine du dépôt** :

   ```bash
   ./gen-keys.sh
   ```

   Les clés sont créées dans `keys/`. Ce service n'a besoin que de la clé **publique** ; la clé privée ne sert qu'à l'auth service.

2. Créer le fichier de configuration :

   ```bash
   cp .env.example .env
   ```

3. Lancer :

   ```bash
   cargo run
   ```

Le service démarre sur `http://localhost:3000`. Au démarrage, il vérifie la connexion à MongoDB et charge la clé publique ; en cas d'échec, il s'arrête avec un message d'erreur.

## Configuration

Fichier `.env` (utilisé uniquement hors Docker ; avec Docker, les valeurs sont fournies par `docker-compose.yml`) :

```
MONGO_URI=mongodb://localhost:27017
JWT_PUBLIC_KEY_PATH=../keys/public.pem
```

| Variable | Rôle | Valeur par défaut |
|---|---|---|
| `MONGO_URI` | URI de connexion MongoDB | `mongodb://localhost:27017` |
| `JWT_PUBLIC_KEY_PATH` | Chemin de la clé publique qui vérifie les JWT (relatif au dossier du service) | `public.pem` |

## API

Chaque requête doit contenir l'en-tête :

```
Authorization: Bearer <JWT>
```

| Méthode | Route | Description | Succès |
|---|---|---|---|
| `GET` | `/tasks` | Liste les tâches accessibles | `200` |
| `POST` | `/tasks` | Crée une tâche | `201` |
| `GET` | `/tasks/{id}` | Lit une tâche | `200` |
| `PATCH` | `/tasks/{id}` | Modifie une tâche (champs facultatifs) | `200` |
| `DELETE` | `/tasks/{id}` | Supprime une tâche | `204` |

### Format d'une tâche

```json
{
  "id": "6741a2f3c8b1e9a4d2f01234",
  "title": "Apprendre Axum",
  "description": "Faire le CRUD complet",
  "done": false,
  "owner_id": "6741a2f3c8b1e9a4d2f09999"
}
```

### Création

```bash
curl -X POST localhost:3000/tasks \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"title":"Apprendre Axum","description":"Faire le CRUD complet"}'
```

Le titre est obligatoire, sans espaces superflus, et fait au plus 200 caractères. Le champ `owner_id` est toujours pris dans le token : s'il est envoyé dans le corps de la requête, il est ignoré.

### Erreurs

Les erreurs sont renvoyées au format `{ "error": "message" }`.

| Code | Cause |
|---|---|
| `400` | Données invalides (titre vide, identifiant mal formé, rien à modifier) |
| `401` | Token absent, invalide, mal signé ou expiré |
| `404` | Tâche introuvable **ou appartenant à un autre utilisateur** |
| `422` | Corps JSON mal formé ou champ obligatoire manquant (réponse d'Axum) |
| `500` | Erreur interne (le détail est affiché dans les logs, pas dans la réponse) |

## Autorisation (RBAC)

Le rôle est lu dans le claim `role` du JWT.

| Rôle | Accès |
|---|---|
| `user` | Uniquement ses propres tâches |
| `admin` | Toutes les tâches |

La tâche d'un autre utilisateur renvoie **404** plutôt que 403, pour ne pas révéler son existence.

### Claims attendus dans le JWT

```json
{ "sub": "<id utilisateur>", "role": "user", "exp": 1893456000 }
```

Algorithme : **RS256**.

## Structure du projet

```
src/
├── main.rs       # démarrage : config, clé publique, connexion MongoDB, routeur
├── auth.rs       # extracteur AuthUser (vérification du JWT)
├── error.rs      # type d'erreur et conversion en réponse HTTP
├── handlers.rs   # handlers des routes et règle d'accès
└── models.rs     # structures de données, claims, validation
```

Quatre structures représentent une tâche selon son usage : `NewTask` (insertion), `TaskDoc` (lecture depuis MongoDB), `Task` (réponse JSON, avec l'identifiant en texte) et `CreateTask` / `UpdateTask` (corps des requêtes).

## Tester

Obtenir un token en se connectant via l'auth service (`http://localhost:4000/login`), ou avec `/dev-login` si `DEV_LOGIN=true`, puis :

```bash
TOKEN="eyJhbGciOi..."

curl -i localhost:3000/tasks                                    # 401 : pas de token
curl -i localhost:3000/tasks -H "Authorization: Bearer $TOKEN"  # 200
```

Pour un scénario complet (plusieurs utilisateurs, rôle admin, isolation des tâches), lancer `bash demo.sh` depuis la racine du dépôt, avec `DEV_LOGIN=true` : voir le [README de la racine](../README.md).
