AUTH=http://localhost:4000
API=http://localhost:3000
FAIL=0

token() { curl -s "$AUTH/dev-login?as=$1&role=$2" | sed -E 's/.*"token":"([^"]+)".*/\1/'; }
code()  { curl -s -o /dev/null -w "%{http_code}" "$@"; }
create() {
  curl -s -X POST "$API/tasks" \
    -H "Authorization: Bearer $1" -H "Content-Type: application/json" \
    -d "{\"title\":\"$2\",\"description\":\"demo\"}"
}
id_of() { sed -E 's/.*"id":"([^"]+)".*/\1/'; }

check() {
  if [ "$2" = "$3" ]; then echo "OK     $1"; else echo "ECHEC  $1 (attendu $2, obtenu $3)"; FAIL=1; fi
}
contains() { 
  if echo "$2" | grep -q "$3"; then echo "OK     $1"; else echo "ECHEC  $1"; FAIL=1; fi
}
not_contains() {
  if echo "$2" | grep -q "$3"; then echo "ECHEC  $1"; FAIL=1; else echo "OK     $1"; fi
}

ANA=$(token ana user)
BOB=$(token bob user)
ROOT=$(token root admin)

if [ -z "$ANA" ] || [ "${#ANA}" -lt 20 ]; then
  echo "Impossible d'obtenir un token : les services tournent-ils, et DEV_LOGIN=true ?"
  exit 1
fi

echo "== Authentification =="
check "Sans token : 401" 401 "$(code "$API/tasks")"
check "Token invalide : 401" 401 "$(code "$API/tasks" -H "Authorization: Bearer nimporte")"

echo "== Création =="
ANA_TASK=$(create "$ANA" "Tache d'ana" | id_of)
BOB_TASK=$(create "$BOB" "Tache de bob" | id_of)
check "Ana crée une tâche (id reçu)" 24 "${#ANA_TASK}"
check "Bob crée une tâche (id reçu)" 24 "${#BOB_TASK}"

echo "== Isolation entre utilisateurs =="
ANA_LIST=$(curl -s "$API/tasks" -H "Authorization: Bearer $ANA")
contains     "Ana voit sa tâche" "$ANA_LIST" "$ANA_TASK"
not_contains "Ana ne voit pas la tâche de Bob" "$ANA_LIST" "$BOB_TASK"
check "Ana lit la tâche de Bob : 404" 404 "$(code "$API/tasks/$BOB_TASK" -H "Authorization: Bearer $ANA")"
check "Ana modifie la tâche de Bob : 404" 404 "$(code -X PATCH "$API/tasks/$BOB_TASK" \
  -H "Authorization: Bearer $ANA" -H "Content-Type: application/json" -d '{"done":true}')"
check "Ana supprime la tâche de Bob : 404" 404 "$(code -X DELETE "$API/tasks/$BOB_TASK" -H "Authorization: Bearer $ANA")"

echo "== Rôle admin =="
ROOT_LIST=$(curl -s "$API/tasks" -H "Authorization: Bearer $ROOT")
contains "L'admin voit la tâche d'Ana" "$ROOT_LIST" "$ANA_TASK"
contains "L'admin voit la tâche de Bob" "$ROOT_LIST" "$BOB_TASK"
check "L'admin lit la tâche de Bob : 200" 200 "$(code "$API/tasks/$BOB_TASK" -H "Authorization: Bearer $ROOT")"

echo "== Validation =="
check "Titre vide : 400" 400 "$(code -X POST "$API/tasks" \
  -H "Authorization: Bearer $ANA" -H "Content-Type: application/json" -d '{"title":"  ","description":""}')"
check "Identifiant invalide : 400" 400 "$(code "$API/tasks/abc" -H "Authorization: Bearer $ANA")"

echo "== Nettoyage =="
check "Ana supprime sa tâche : 204" 204 "$(code -X DELETE "$API/tasks/$ANA_TASK" -H "Authorization: Bearer $ANA")"
check "Bob supprime sa tâche : 204" 204 "$(code -X DELETE "$API/tasks/$BOB_TASK" -H "Authorization: Bearer $BOB")"

echo
if [ "$FAIL" -eq 0 ]; then echo "Tous les tests passent."; else echo "Des tests ont échoué."; fi
exit "$FAIL"