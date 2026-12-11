#!/usr/bin/env bash
# Enregistre de vraies réponses GitHub (données publiques) pour les tests, avec le compte `gh` connecté.
set -euo pipefail
cd "$(dirname "$0")/.."
F=tests/fixtures
q() { gh api graphql -f query="$(cat src/gql/$1.graphql)" "${@:3}" > "$F/$2.json"; }
q user user_arthur -f login=arthur-pbty
q user user_organisation -f login=github || true
q user user_inconnu -f login=zz-personne-ne-sappelle-ainsi-42 || true
q annee annee_arthur_2026 -f login=arthur-pbty -f from=2026-01-01T00:00:00Z -f to=2026-12-31T23:59:59Z
q annee annee_arthur_2025 -f login=arthur-pbty -f from=2025-01-01T00:00:00Z -f to=2025-12-31T23:59:59Z
q depots depots_arthur -f login=arthur-pbty
q totaux totaux_arthur -f login=arthur-pbty
ID=$(jq -r .data.user.id $F/user_arthur.json)
gh api graphql -F id="$ID" -f query='query($id: ID!) {
  d0: repository(owner: "arthur-pbty", name: "regates") { nameWithOwner defaultBranchRef { target { ... on Commit { history(first: 100, author: { id: $id }) { pageInfo { hasNextPage endCursor } nodes { authoredDate } } } } } }
  d1: repository(owner: "arthur-pbty", name: "sailstats") { nameWithOwner defaultBranchRef { target { ... on Commit { history(first: 100, author: { id: $id }) { pageInfo { hasNextPage endCursor } nodes { authoredDate } } } } } }
  rateLimit { limit remaining resetAt }
}' > $F/histoires_arthur.json
gh api "repos/rust-lang/rustlings/contributors?per_page=100" > $F/contributeurs_rustlings.json
gh api "search/issues?q=author:arthur-pbty+type:pr+is:merged+-user:arthur-pbty&per_page=100" > $F/prs_externes_arthur.json
ls -la $F
