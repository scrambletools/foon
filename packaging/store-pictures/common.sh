# shellcheck shell=bash disable=SC2154
# What ios.sh and macos.sh share.
camera() { echo "movie=$here/$1,loop=-1:1,fps=10,scale=out_range=tv,format=yuv420p,realtime"; }

# foon's own code for one of Apple's languages.
own() {
    case $1 in
        en-GB | pt-BR | pt-PT) echo "$1" ;;
        zh-Hans) echo zh-CN ;;
        zh-Hant) echo zh-TW ;;
        no) echo nb ;;
        *) echo "${1%%-*}" ;;
    esac
}

settings() {
    cat <<END
from-plaa = true
call-name = "$1"
internet-service = "http://127.0.0.1:8787"
stun = []
appearance = "$2"
system-accent = false
accent-color = "#757575"
animations = false
overlay = true
overlay-delay = 10.0
END
}

hears() {
    local end=$((SECONDS + $3))
    until grep -Eq "$2" "${logs:-$work}/$1.log" 2>/dev/null; do
        [ "$SECONDS" -lt "$end" ] || { echo "$1 did not say $2" >&2; return 1; }
        sleep 0.5
    done
}

# The App Store takes no picture with transparency.
flat() { python3 -c 'import sys; from PIL import Image; Image.open(sys.argv[1]).convert("RGB").save(sys.argv[2], optimize=True)' "$1" "$2"; }
