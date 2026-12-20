#!/bin/sh
# Provision only. No ambient Postgres service, credentials or Neon endpoint.
set -eu
umask 077
cd "$(dirname "$0")/.."
kujo_bin=${KUJO_BIN:-target/release/kujo}
unset PGHOST PGHOSTADDR PGSERVICE PGSERVICEFILE PGPORT PGUSER PGDATABASE PGOPTIONS PGPASSWORD PGSSLMODE
root=$(mktemp -d "/tmp/kujo-local.XXXXXXXX")
cleanup_cluster() {
    if [ -f "$root/data/postmaster.pid" ]; then
        pg_ctl -D "$root/data" -m fast -w stop >/dev/null || return 1
    fi
    rm -rf -- "$root"
}
trap cleanup_cluster EXIT
trap 'exit 1' HUP INT TERM
export LAB_ID=$(openssl rand -hex 16)
export LAB_PASS=$(openssl rand -hex 24)
export LAB_CA="$root/ca.crt"
printf '%s\n' "$LAB_PASS" > "$root/password"
initdb -D "$root/data" -U lab --no-locale -E UTF8 --auth-host=scram-sha-256 --auth-local=trust --pwfile="$root/password" >/dev/null
openssl req -x509 -newkey rsa:2048 -nodes -keyout "$root/ca.key" -out "$LAB_CA" -subj '/CN=LabLocalCA' -days 1 2>/dev/null
openssl req -newkey rsa:2048 -nodes -keyout "$root/server.key" -out "$root/server.csr" -subj '/CN=localhost' 2>/dev/null
printf 'subjectAltName=DNS:localhost,IP:127.0.0.1\nextendedKeyUsage=serverAuth\nbasicConstraints=CA:FALSE\n' > "$root/ext"
openssl x509 -req -in "$root/server.csr" -CA "$LAB_CA" -CAkey "$root/ca.key" -CAcreateserial -out "$root/server.crt" -days 1 -extfile "$root/ext" 2>/dev/null
cat >> "$root/data/postgresql.conf" <<EOF
listen_addresses='127.0.0.1'
port=55483
unix_socket_directories='$root'
ssl=on
ssl_key_file='$root/server.key'
ssl_cert_file='$root/server.crt'
cluster_name='local_$LAB_ID'
EOF
pg_ctl -D "$root/data" -l "$root/pg.log" -w start >/dev/null || { tail "$root/pg.log"; exit 1; }
createdb -h "$root" -p 55483 -U lab "lab_$LAB_ID"
for fixture in postgres_pool_budget postgres_diagnostics postgres_reuse; do
    for mode in vm interpreter; do
        flag=""
        if [ "$mode" = interpreter ]; then flag=--interpreter; fi
        echo "$fixture $mode"
        "$kujo_bin" run $flag --allow-database --allow-env-read --allow-fs-read --allow-clock "tests/fixtures/$fixture.kujo"
    done
done
