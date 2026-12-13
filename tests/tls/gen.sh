#!/usr/bin/env bash
# Makes the certificates and keys in this directory, for the HTTPS client's
# tests (spec docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md
# section 5, ADR 0068). Run by hand, from anywhere, with OpenSSL; CI never
# runs it, and the files it made are committed beside it.
#
# THE KEYS HERE ARE PUBLIC BY DESIGN. They serve these tests alone, against
# servers the tests start on 127.0.0.1, and protect nothing. Never use them,
# or any certificate here, for anything else.
#
# What it makes, each key ECDSA P-256 in PKCS#8, each certificate valid for
# 36,500 days from the day it is made unless said otherwise:
# - ca.pem: the test CA (CA:TRUE, keyCertSign, cRLSign), which the tests
#   trust through NOVA_TEST_TLS_ROOTS, for loopback peers alone;
# - server.pem, server-key.pem: its leaf for localhost, 127.0.0.1 and ::1;
# - wrong-name.pem, wrong-name-key.pem: its leaf for example.test alone;
# - other-ca.pem: a second CA, which nothing trusts;
# - untrusted.pem, untrusted-key.pem: the second CA's leaf for localhost,
#   127.0.0.1 and ::1;
# - expired.pem, expired-key.pem: the test CA's leaf for localhost,
#   127.0.0.1 and ::1, valid from 2020-01-01 to 2021-01-01 alone.
# The CAs' own keys are made in a temporary directory and thrown away, so
# making new leaves means running the whole script again.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
days=36500

key() {
    openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out "$1" 2> /dev/null
}

# A self-signed CA: its key in $work, its certificate as $2.
ca() {
    key "$work/$1-key.pem"
    cat > "$work/$1.ext" <<EXT
[ca]
basicConstraints = critical, CA:TRUE
keyUsage = critical, keyCertSign, cRLSign
subjectKeyIdentifier = hash
EXT
    openssl req -x509 -new -key "$work/$1-key.pem" -sha256 -days "$days" \
        -subj "/CN=$3" -config "$work/$1.ext" -extensions ca -out "$2"
}

# The extensions of a server's leaf for the names $1.
leaf_ext() {
    cat <<EXT
[leaf]
basicConstraints = critical, CA:FALSE
keyUsage = critical, digitalSignature
extendedKeyUsage = serverAuth
subjectAltName = $1
subjectKeyIdentifier = hash
authorityKeyIdentifier = keyid
EXT
}

# A leaf $1.pem and its key $1-key.pem, signed by the CA $2 (its certificate
# in this directory, its key in $work), for the names $3, serial $4.
leaf() {
    key "$here/$1-key.pem"
    openssl req -new -key "$here/$1-key.pem" -subj "/CN=$1" -out "$work/$1.csr"
    leaf_ext "$3" > "$work/$1.ext"
    openssl x509 -req -in "$work/$1.csr" -CA "$here/$2.pem" -CAkey "$work/$2-key.pem" \
        -set_serial "$4" -sha256 -days "$days" -extfile "$work/$1.ext" -extensions leaf \
        -out "$here/$1.pem" 2> /dev/null
}

local_names="DNS:localhost, IP:127.0.0.1, IP:::1"

ca ca "$here/ca.pem" "Nova test CA (public key, tests only)"
ca other-ca "$here/other-ca.pem" "Nova second test CA (public key, tests only)"
leaf server ca "$local_names" 1
leaf wrong-name ca "DNS:example.test" 2
leaf untrusted other-ca "$local_names" 1

# The expired leaf: `openssl ca` is the one OpenSSL 3.0 command that takes a
# start and an end date, and it wants a database of its own.
key "$here/expired-key.pem"
openssl req -new -key "$here/expired-key.pem" -subj "/CN=expired" -out "$work/expired.csr"
mkdir "$work/db"
: > "$work/db/index.txt"
echo 03 > "$work/db/serial"
{
    cat <<EXT
[ca]
default_ca = test
[test]
database = $work/db/index.txt
new_certs_dir = $work/db
serial = $work/db/serial
default_md = sha256
policy = any
unique_subject = no
[any]
commonName = supplied
EXT
    leaf_ext "$local_names"
} > "$work/expired.cnf"
openssl ca -batch -config "$work/expired.cnf" -cert "$here/ca.pem" -keyfile "$work/ca-key.pem" \
    -startdate 20200101000000Z -enddate 20210101000000Z -extensions leaf -notext \
    -in "$work/expired.csr" -out "$here/expired.pem" 2> /dev/null
