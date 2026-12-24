#!/bin/bash
# The tunnel inside BoltTorrent against WireGuard's and AmneziaWG's own code, all in this computer's memory: no adapter, no
# administrator. Needs Go (GO=/path/to/go) and Rust; what it builds stays in ${BT_VPN:-/tmp/bt-vpn-check}.
#
#   tools/vpn/check.sh            # both
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD go=${GO:-go} work=${BT_VPN:-/tmp/bt-vpn-check}
export GOFLAGS=-mod=mod GOPATH=$work/go GOCACHE=$work/cache
mkdir -p "$work"

build() { # name module version
    [ -x "$work/$1" ] && return
    mkdir -p "$work/src-$1"
    sed "s|IMPORT|$2|" tools/vpn/server.go > "$work/src-$1/main.go"
    (cd "$work/src-$1" && rm -f go.mod go.sum && "$go" mod init check > /dev/null 2>&1 && "$go" get "$2@$3" && "$go" mod tidy && "$go" build -o "$work/$1" .)
}
build wireguard golang.zx2c4.com/wireguard latest
build amneziawg github.com/amnezia-vpn/amneziawg-go/v3 latest
cargo build --release -p bolttorrent-vpn --example tunnel
example=${CARGO_TARGET_DIR:-target}/release/examples/tunnel

# Keys made for this and nothing else: the server's private and public, the client's.
sp=003ed5d73b55806c30de3f8a7bdab38af13539220533055e635690b8b87ad641
cp=087ec6e14bbed210e7215cdc73468dfa23f080a1bfb8665b2fd809bd99d28379
b64() { printf %s "$1" | xxd -r -p | base64; }
pub() { python3 - "$1" <<'P'
import sys
p = 2**255 - 19
k = bytearray(bytes.fromhex(sys.argv[1])); k[0] &= 248; k[31] = k[31] & 127 | 64; k = int.from_bytes(k, "little")
x1, x2, z2, x3, z3, s = 9, 1, 0, 9, 1, 0
for t in range(254, -1, -1):
    b = k >> t & 1; s ^= b
    if s: x2, x3, z2, z3 = x3, x2, z3, z2
    s = b
    a, c = x2 + z2, x2 - z2; aa, bb = a * a % p, c * c % p; e = aa - bb; da, cb = (x3 - z3) * a % p, (x3 + z3) * c % p
    x3, z3 = (da + cb) ** 2 % p, x1 * (da - cb) ** 2 % p; x2, z2 = aa * bb % p, e * (aa + 121665 * e) % p
if s: x2, x3, z2, z3 = x3, x2, z3, z2
print((x2 * pow(z2, p - 2, p) % p).to_bytes(32, "little").hex())
P
}

run() { # name port, more for the server, more for the client
    printf 'private_key=%s\nlisten_port=%s\n%bpublic_key=%s\nallowed_ip=10.9.0.2/32\n' "$sp" "$2" "$3" "$(pub $cp)" > "$work/$1.setup"
    "$work/$1" < "$work/$1.setup" & local server=$!
    trap "kill $server 2>/dev/null" RETURN
    sleep 1
    printf '[Interface]\nPrivateKey = %s\nAddress = 10.9.0.2/32\nDNS = 10.9.0.1\n%b[Peer]\nPublicKey = %s\nEndpoint = 127.0.0.1:%s\nAllowedIPs = 0.0.0.0/0\n' \
        "$(b64 $cp)" "$4" "$(b64 "$(pub $sp)")" "$2" > "$work/$1.conf"
    echo "== $1 $5"
    "$example" "$work/$1.conf" 10.9.0.1:7
}
run wireguard 51871 '' '' ''
run amneziawg 51872 '' '' 'without a disguise'
run amneziawg 51873 's1=33\ns2=21\ns3=5\ns4=12\nh1=1000-2000\nh2=3000\nh3=4000-4999\nh4=70000-80000\n' \
    'Jc = 4\nJmin = 20\nJmax = 90\nS1 = 33\nS2 = 21\nS3 = 5\nS4 = 12\nH1 = 1000-2000\nH2 = 3000\nH3 = 4000-4999\nH4 = 70000-80000\nI1 = <b 0xc000><r 16><t>\n' 'in the dress of version 2'
echo "All of them connect."
