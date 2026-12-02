#!/bin/sh
set -eu

: "${MUHASIP_APP_PASSWORD:?MUHASIP_APP_PASSWORD must be set}"
: "${QUEUE_DISPATCHER_PASSWORD:?QUEUE_DISPATCHER_PASSWORD must be set}"

psql -v ON_ERROR_STOP=1 \
  --username "$POSTGRES_USER" \
  --dbname "$POSTGRES_DB" \
  -v app_password="$MUHASIP_APP_PASSWORD" \
  -v dispatcher_password="$QUEUE_DISPATCHER_PASSWORD" <<'EOSQL'
ALTER ROLE muhasip_app WITH PASSWORD :'app_password';
ALTER ROLE queue_dispatcher WITH PASSWORD :'dispatcher_password';
EOSQL
