#!/bin/bash
# real.sh OUT PORT: the ad hoc build on a real port. It only listens, except that Apple's AVB framework looks for devices and asks each for its description.
set -u
out=$(cd "$1" && pwd) port=$2 team=$(cat "$1/team")
group=$team.run.scramble.avb-trial service=$group.helper domain=gui/$(id -u)
agent=$out/real.plist log=$out/real.log
limited() { perl -e 'alarm shift; exec @ARGV or die "$!"' "$@"; }
tidy() { sed -E 's/(address of [a-z0-9]+: )([0-9a-f]{1,2}[:-]){5}[0-9a-f]{1,2}/\1given/'; }
stop() { launchctl bootout "$domain/$service" 2>/dev/null; }
trap stop EXIT
sw_vers
printf 'access to /dev/bpf0: '; [ -r /dev/bpf0 ] && [ -w /dev/bpf0 ] && echo yes || echo no
rm -f "$log"
cp "$(dirname "$0")/agent.plist" "$agent"
plutil -replace Label -string "$service" "$agent"
plutil -replace MachServices -json "{\"$service\": true}" "$agent"
plutil -replace ProgramArguments -json "[\"$out/helper\", \"$service\"]" "$agent"
plutil -replace StandardOutPath -string "$log" "$agent"
plutil -replace StandardErrorPath -string "$log" "$agent"
launchctl bootstrap "$domain" "$agent"
for app in Trial Allowed; do
    printf '\n######## %s, %s\n' "$app" "$([ $app = Trial ] && echo "without Apple's AVB permission" || echo 'with it')"
    limited 200 "$out/$app.app/Contents/MacOS/trial" real "$group" "$port" 2>&1 | tidy
done
printf '\n######## The helper, outside the sandbox\n'; tidy <"$log"
printf '\n######## What the sandbox refused\n'
log show --last 5m --style compact --predicate 'eventMessage CONTAINS "Sandbox: trial("' 2>&1 | grep deny | sed -E 's/.*Sandbox: trial\([0-9]+\) //' | sort | uniq -c
