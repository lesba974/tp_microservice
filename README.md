# Microservices todo : authentification Google et API protégée

Deux services écrits en Rust (Axum) qui communiquent uniquement par un **JWT** :

| Service | Port | Rôle | Documentation |
|---|---|---|---|
| [`auth-service`](auth-service) | 4000 | Client OAuth 2.0 (Google), gère les utilisateurs et leurs rôles, émet un JWT signé | [README](auth-service/README.md) |
| [`task-service`](task-service) | 3000 | API REST de tâches, vérifie le JWT, tâches rattachées à un utilisateur, autorisation par rôle (RBAC) | [README](task-service/README.md) |

```
Navigateur ──► auth service ──► Google
     │              │
     │         émet un JWT (RS256, clé privée)
     │
     └──► task service ──► vérifie le JWT (clé publique)
                      └──► MongoDB
```

## Démarrage rapide (Docker)

**Prérequis** : Docker avec Docker Compose, les ports **3000** et **4000** libres, et quelques Go d'espace disque pour la compilation. Rien d'autre à installer : MongoDB et la génération des clés RSA sont fournis par le `docker-compose.yml`.

```bash
cp .env.example .env
docker compose up --build
```

La première compilation prend quelques minutes. Les services sont prêts quand les logs affichent :

```
Auth service sur http://localhost:4000
Serveur sur http://localhost:3000
```

### Test automatique

Dans un second terminal, avec `DEV_LOGIN=true` (valeur par défaut de `.env.example`) :

```bash
bash demo.sh
```

Le script crée des tâches pour trois utilisateurs (`ana`, `bob`, `root` en admin) et vérifie : les `401` sans token, l'isolation entre utilisateurs (`404` sur la tâche d'un autre), l'accès complet de l'admin, et la validation des entrées. Il affiche `OK` ou `ECHEC` pour chaque vérification.

### Test manuel avec le mode démonstration

```bash
# Obtenir un token (utilisateur ou admin)
curl "localhost:4000/dev-login?as=ana"
curl "localhost:4000/dev-login?as=root&role=admin"

TOKEN="eyJhbGciOi..."

curl -i localhost:3000/tasks                                    # 401
curl -X POST localhost:3000/tasks \
  -H "Authorization: Bearer $TOKEN" -H "Content-Type: application/json" \
  -d '{"title":"Ma tâche","description":"test"}'                # 201
curl localhost:3000/tasks -H "Authorization: Bearer $TOKEN"     # 200
```

### Test de la vraie connexion Google

Le mode démonstration est un raccourci. Le mécanisme d'authentification réel est la connexion Google.

L'application Google est en mode « test » : seuls les comptes déclarés comme utilisateurs de test peuvent se connecter. Si la connexion est refusée, `DEV_LOGIN=true` permet de tout tester sans Google.

1. Renseigner `GOOGLE_CLIENT_ID` et `GOOGLE_CLIENT_SECRET` dans `.env`, puis lancer `docker compose up --build`.
2. Ouvrir **`http://localhost:4000/login`** dans le navigateur. 
3. Google peut afficher « application non vérifiée » : cliquer sur « Paramètres avancés », puis continuer.
4. Après la connexion, la page affiche `{"token":"..."}`, utilisable comme ci-dessus.

## Commandes utiles

```bash
docker compose up --build -d      # lancer en arrière-plan
docker compose logs -f auth tasks # suivre les logs
docker compose down               # arrêter (les données sont conservées)
docker compose down -v            # tout réinitialiser : base de données ET clés
```

Après `down -v`, de nouvelles clés sont générées : les anciens tokens ne sont plus valides.

## Autorisation (RBAC)

| Rôle | Accès aux tâches |
|---|---|
| `user` | Uniquement les siennes |
| `admin` | Toutes |

La tâche d'un autre utilisateur renvoie `404` et non `403`, pour ne pas révéler son existence.

## Sécurité
- La route `/dev-login` n'est enregistrée que si `DEV_LOGIN` vaut exactement `true` ; sinon elle renvoie `404`. Elle permet à n'importe qui de se délivrer un token admin : elle ne sert qu'à la démonstration locale.
- La clé privée ne quitte pas le volume Docker `keys`. Les fichiers `.env` et `*.pem` ne sont jamais versionnés.
- MongoDB n'est pas exposé sur la machine hôte.

## Lancement sans Docker

Prérequis : Rust, MongoDB en local et OpenSSL.

```bash
./gen-keys.sh                                     # crée keys/private.pem et keys/public.pem
cp auth-service/.env.example auth-service/.env    # puis renseigner les identifiants Google
cp task-service/.env.example task-service/.env
(cd auth-service && cargo run)                    # dans un terminal
(cd task-service && cargo run)                    # dans un autre
```

Les `.env` des sous-dossiers ne servent qu'à ce mode : avec Docker, seul le `.env` de la racine est utilisé.
