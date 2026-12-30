#!/usr/bin/env python3
import base64
import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

USAGE = """usage:
  app-store-connect.py listed BUNDLE_ID
  app-store-connect.py prepare BUNDLE_ID VERSION BUILD NOTES_FILE
  app-store-connect.py submit BUNDLE_ID VERSION BUILD"""

API = "https://api.appstoreconnect.apple.com"
PLATFORM = "MAC_OS"
EDITABLE = {"PREPARE_FOR_SUBMISSION", "DEVELOPER_REJECTED", "REJECTED", "METADATA_REJECTED", "INVALID_BINARY"}
RELEASED = {"READY_FOR_DISTRIBUTION", "READY_FOR_SALE", "REPLACED_WITH_NEW_VERSION"}
BUILD_WAIT = 90 * 60


def base64url(data):
    return base64.urlsafe_b64encode(data).rstrip(b"=")


def raw_signature(der):
    numbers, at = b"", 2
    for _ in range(2):
        length = der[at + 1]
        number = der[at + 2 : at + 2 + length]
        numbers += number.lstrip(b"\0").rjust(32, b"\0")
        at += 2 + length
    return numbers


def token():
    now = int(time.time())
    header = {"alg": "ES256", "kid": os.environ["APP_STORE_API_KEY_ID"], "typ": "JWT"}
    claims = {
        "iss": os.environ["APP_STORE_API_ISSUER"],
        "iat": now,
        "exp": now + 600,
        "aud": "appstoreconnect-v1",
    }
    text = b".".join(base64url(json.dumps(part).encode()) for part in (header, claims))
    der = subprocess.run(
        ["openssl", "dgst", "-sha256", "-sign", os.environ["APP_STORE_API_KEY_FILE"]],
        input=text,
        stdout=subprocess.PIPE,
        check=True,
    ).stdout
    return (text + b"." + base64url(raw_signature(der))).decode()


def call(method, path, body=None, **query):
    url = API + path + ("?" + urllib.parse.urlencode(query) if query else "")
    request = urllib.request.Request(
        url,
        method=method,
        data=json.dumps(body).encode() if body else None,
        headers={"Authorization": "Bearer " + token(), "Content-Type": "application/json"},
    )
    try:
        with urllib.request.urlopen(request, timeout=60) as response:
            data = response.read()
    except urllib.error.HTTPError as error:
        sys.exit(f"App Store Connect refused {method} {path}: {error.code}\n{error.read().decode()}")
    return json.loads(data) if data else {}


def one(kind, identifier):
    return {"data": {"type": kind, "id": identifier}}


def app_id(bundle):
    # The filter also matches longer identifiers.
    for app in call("GET", "/v1/apps", **{"filter[bundleId]": bundle})["data"]:
        if app["attributes"]["bundleId"] == bundle:
            return app["id"]
    return None


def versions(app):
    return call(
        "GET", f"/v1/apps/{app}/appStoreVersions", **{"filter[platform]": PLATFORM, "limit": 200}
    )["data"]


def state(version):
    attributes = version["attributes"]
    return attributes.get("appVersionState") or attributes.get("appStoreState")


def listed(bundle):
    app = app_id(bundle)
    return bool(app) and any(state(version) in RELEASED for version in versions(app))


def find_build(app, version, build):
    found = call(
        "GET",
        "/v1/builds",
        **{
            "filter[app]": app,
            "filter[version]": build,
            "filter[preReleaseVersion.version]": version,
            "filter[preReleaseVersion.platform]": PLATFORM,
        },
    )["data"]
    return found[0] if found else None


def prepare(bundle, version, build, notes_file):
    app = app_id(bundle) or sys.exit(f"App Store Connect has no app {bundle}")
    deadline = time.time() + BUILD_WAIT
    while True:
        uploaded = find_build(app, version, build)
        processing = uploaded["attributes"]["processingState"] if uploaded else "not there yet"
        print(f"Build {build} of {version}: {processing}", flush=True)
        if processing == "VALID":
            break
        if processing in ("FAILED", "INVALID"):
            sys.exit("Apple did not take the build; its mail to the team says why")
        if time.time() > deadline:
            sys.exit("Apple is still processing the build; run this again later")
        time.sleep(60)
    draft = next((each for each in versions(app) if state(each) in EDITABLE), None)
    attributes = {"versionString": version, "releaseType": "MANUAL", "earliestReleaseDate": None}
    if draft:
        call(
            "PATCH",
            f"/v1/appStoreVersions/{draft['id']}",
            {"data": {"type": "appStoreVersions", "id": draft["id"], "attributes": attributes}},
        )
    else:
        draft = call(
            "POST",
            "/v1/appStoreVersions",
            {
                "data": {
                    "type": "appStoreVersions",
                    "attributes": attributes | {"platform": PLATFORM},
                    "relationships": {"app": one("apps", app)},
                }
            },
        )["data"]
    call(
        "PATCH",
        f"/v1/appStoreVersions/{draft['id']}/relationships/build",
        one("builds", uploaded["id"]),
    )
    with open(notes_file, encoding="utf-8") as file:
        notes = file.read().strip()
    for text in call("GET", f"/v1/appStoreVersions/{draft['id']}/appStoreVersionLocalizations")["data"]:
        call(
            "PATCH",
            f"/v1/appStoreVersionLocalizations/{text['id']}",
            {
                "data": {
                    "type": "appStoreVersionLocalizations",
                    "id": text["id"],
                    "attributes": {"whatsNew": notes},
                }
            },
        )
    print(f"Drafted {bundle} {version} with build {build}. Nothing is submitted.")


def submit(bundle, version, build):
    app = app_id(bundle) or sys.exit(f"App Store Connect has no app {bundle}")
    draft = next(
        (
            each
            for each in versions(app)
            if each["attributes"]["versionString"] == version and state(each) in EDITABLE
        ),
        None,
    ) or sys.exit(f"App Store Connect has no draft of {version}")
    if draft["attributes"]["releaseType"] != "MANUAL":
        sys.exit(f"The draft of {version} would go on sale by itself after review, so it is not submitted")
    attached = call("GET", f"/v1/appStoreVersions/{draft['id']}/build").get("data")
    if not attached or attached["attributes"]["version"] != build:
        sys.exit(f"The draft of {version} does not hold build {build}, so it is not submitted")
    submission = call(
        "POST",
        "/v1/reviewSubmissions",
        {
            "data": {
                "type": "reviewSubmissions",
                "attributes": {"platform": PLATFORM},
                "relationships": {"app": one("apps", app)},
            }
        },
    )["data"]["id"]
    call(
        "POST",
        "/v1/reviewSubmissionItems",
        {
            "data": {
                "type": "reviewSubmissionItems",
                "relationships": {
                    "reviewSubmission": one("reviewSubmissions", submission),
                    "appStoreVersion": one("appStoreVersions", draft["id"]),
                },
            }
        },
    )
    call(
        "PATCH",
        f"/v1/reviewSubmissions/{submission}",
        {"data": {"type": "reviewSubmissions", "id": submission, "attributes": {"submitted": True}}},
    )
    print(f"Submitted {bundle} {version}, build {build}, to App Review. Once approved, it waits to be released by hand.")


def main():
    match sys.argv[1:]:
        case ["listed", bundle]:
            print("true" if listed(bundle) else "false")
        case ["prepare", bundle, version, build, notes]:
            prepare(bundle, version, build, notes)
        case ["submit", bundle, version, build]:
            submit(bundle, version, build)
        case _:
            sys.exit(USAGE)


if __name__ == "__main__":
    main()
