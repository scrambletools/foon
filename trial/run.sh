#!/bin/bash
# run.sh OUT [signed]: the trial, on a pair of made-up Ethernet ports.
out=$(cd "$1" && pwd) mode=${2:-} team=$(cat "$1/team")
group=$team.run.scramble.avb-trial service=$group.helper domain=gui/$(id -u)
real=$(route -n get default | awk '/interface:/{print $2}')
app=$out/Trial.app/Contents/MacOS/trial agent=$out/agent.plist log=$out/helper.log
limited() { perl -e 'alarm shift; exec @ARGV or die "$!"' "$@"; }
sw_vers
ls -l /dev/bpf0

for port in feth0 feth1; do sudo ifconfig $port create; done
sudo ifconfig feth0 peer feth1
for port in feth0 feth1; do sudo ifconfig $port up; done
for i in $(seq 0 63); do sudo sh -c ": </dev/bpf$i" 2>/dev/null; done
sudo chown "$(id -u)" /dev/bpf*

export TRIAL_HELPER_REQUIREMENT=
wanted=
if [ "$mode" = signed ]; then
    trust="anchor apple generic and certificate leaf[subject.OU] = \"$team\""
    wanted="$trust and identifier \"run.scramble.avb-trial\""
    TRIAL_HELPER_REQUIREMENT="$trust and identifier \"run.scramble.avb-trial.helper\""
fi
cp "$(dirname "$0")/agent.plist" "$agent"
plutil -replace Label -string "$service" "$agent"
plutil -replace MachServices -json "{\"$service\": true}" "$agent"
plutil -replace ProgramArguments -json "[\"$out/helper\", \"$service\"]" "$agent"
plutil -replace EnvironmentVariables -json '{}' "$agent"
plutil -insert EnvironmentVariables.TRIAL_APP_REQUIREMENT -string "$wanted" "$agent"
plutil -replace StandardOutPath -string "$log" "$agent"
plutil -replace StandardErrorPath -string "$log" "$agent"
launchctl bootstrap "$domain" "$agent"
echo "before the app: $(launchctl print "$domain/$service" | grep -m1 'state =')"

limited 90 "$out/helper" socket "$group" feth1 >"$out/socket.log" 2>&1 &
limited 200 "$app" "$group" feth0 feth1 "$real"
echo "the app ended with $?"
echo; echo "# The helper's own output"; cat "$log" "$out/socket.log"

if [ "$mode" = signed ]; then
    echo; echo "# The same app with another signature: the helper must refuse it"
    cp -R "$out/Trial.app" "$out/Other.app"
    codesign -f -s - --entitlements "$out/app.entitlements" "$out/Other.app"
    TRIAL_HELPER_REQUIREMENT='' limited 60 "$out/Other.app/Contents/MacOS/trial" "$group" feth0 feth1 "$real" | sed -n '/helper over XPC/,$p'
fi

echo; echo "# For comparison, the same rates in one program outside the sandbox"
limited 120 "$out/helper" rate feth0 feth1
echo; echo "# What the sandbox refused"
sudo log show --last 6m --style compact --predicate 'eventMessage CONTAINS "deny" AND eventMessage CONTAINS "trial"' | cut -c1-220 | sort -u -k5 | tail -40
launchctl bootout "$domain/$service"
true
