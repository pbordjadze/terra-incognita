#!/usr/bin/env python3
"""Terra Incognita's side of App Store Connect, through its API (painting-company row 312).

    ASC_KEY_ID=… ASC_ISSUER_ID=… ASC_KEY_P8=… python3 tools/toys/testflight.py register
    ASC_KEY_ID=… ASC_ISSUER_ID=… ASC_KEY_P8=… [BUILD=7.1] [WAIT_MINUTES=50] python3 tools/toys/testflight.py testers
    ASC_KEY_ID=… ASC_ISSUER_ID=… ASC_KEY_P8=… [BUILD=7.1] python3 tools/toys/testflight.py friends

`register` makes the App ID com.pbordjadze.terraincognita in the team's identifiers if it isn't there
(so App Store Connect's New App offers it), and says whether the app record exists yet.
`testers` puts a build in front of the internal testers, no Beta App Review: it finds the app by its
bundle id and the build (BUILD, the CFBundleVersion, or the newest processed; with WAIT_MINUTES it waits
that long for App Store Connect to process it, and stops on a build it rejected), makes the internal
group "Team" the first time (every build reaches it by itself), puts every App Store Connect user of the
team in it who isn't (internal testers are the team's own users; their addresses are never printed, as
the repository's logs are public), and sets the build's What to Test.
`friends` is external testing, for people who aren't on the team (family, friends): it makes the external
group "Friends" with a public link (the link and the testers are never printed: the logs are public, and
anyone with the link can join; App Store Connect › TestFlight › Friends shows it), gives the group the
build, writes the beta description if there is none, and sends the build to Beta App Review (the first
build of a version gets a full review, about a day; later ones are often waved through). Apple asks for a
review contact (name, phone, email) and a feedback email first: they are the owner's, so they are never in
this repository; App Store Connect › TestFlight › Test Information holds them, and `friends` says which
are missing and stops before submitting. Every step is idempotent. Run by `.github/workflows/testflight.yml`.

The client (`Client`, `APIError`, `private_key`, `token`, `find_app`, `find_build`, `summarize`) is Paint by
Moonlight's (pbordjadze/paint-by-number, ci/testflight_testers.py), copied: keep the two alike.
Needs `cryptography` (ES256 tokens).
"""

import base64
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.asymmetric.utils import decode_dss_signature

API = "https://api.appstoreconnect.apple.com/v1"
BUNDLE_ID = "com.pbordjadze.terraincognita"
GROUP = "Team"
FRIENDS = "Friends"
# What to Test asks testers for what only a real phone shows: every other check runs on Linux.
WHAT_TO_TEST = (
    "Touch a light on the Earth to open its toy; pinch out to come back. Play a few for a while.\n"
    "Tell us:\n"
    "- Feel: did a touch ever lag, or a toy stutter or freeze?\n"
    "- Sound: too loud, too quiet, crackly, or still playing after you left?\n"
    "- Heat and battery: did the phone get warm, or the battery drop fast? Which toy?\n"
    "- Anything broken, blank or confusing, and which toy you loved.\n"
    "Shake the phone or take a screenshot to send feedback."
)
BETA_DESCRIPTION = (
    "The whole Earth, with a light where something real happens: starlings, sardines, a tidal bore, an "
    "earthquake. Touch one and play with it."
)


class APIError(Exception):
    pass


def private_key():
    """The .p8 key, rebuilt from its base64 alone (a key pasted on a phone loses line breaks)."""
    body = re.sub(r"-----[A-Z ]+-----|\s", "", os.environ["ASC_KEY_P8"])
    pem = "-----BEGIN PRIVATE KEY-----\n" + "\n".join(body[i:i + 64] for i in range(0, len(body), 64))
    return serialization.load_pem_private_key((pem + "\n-----END PRIVATE KEY-----\n").encode(), None)


def b64(data):
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode()


def token(key):
    """An ES256 JWT for the App Store Connect API, good for ten minutes."""
    now = int(time.time())
    header = {"alg": "ES256", "kid": os.environ["ASC_KEY_ID"], "typ": "JWT"}
    payload = {"iss": os.environ["ASC_ISSUER_ID"], "iat": now, "exp": now + 600, "aud": "appstoreconnect-v1"}
    signing = b64(json.dumps(header).encode()) + "." + b64(json.dumps(payload).encode())
    r, s = decode_dss_signature(key.sign(signing.encode(), ec.ECDSA(hashes.SHA256())))
    return signing + "." + b64(r.to_bytes(32, "big") + s.to_bytes(32, "big"))


class Client:
    def __init__(self, key):
        self.key = key

    def call(self, method, path, body=None, query=None):
        # A path naming its version (/v2/…) is used as it is; any other is a /v1 one.
        base = API.removesuffix("/v1") if path.startswith("/v2/") else API
        url = base + path + ("?" + urllib.parse.urlencode(query) if query else "")
        data = json.dumps(body).encode() if body is not None else None
        request = urllib.request.Request(url, data=data, method=method)
        request.add_header("Authorization", "Bearer " + token(self.key))
        if data is not None:
            request.add_header("Content-Type", "application/json")
        try:
            with urllib.request.urlopen(request, timeout=60) as response:
                raw = response.read()
                return json.loads(raw) if raw else {}
        except urllib.error.HTTPError as error:
            # Apple's errors say what is wrong and carry no secrets.
            try:
                errors = json.loads(error.read()).get("errors", [])
                detail = "; ".join(f"{e.get('title')}: {e.get('detail')}" for e in errors)
            except ValueError:
                detail = error.reason
            raise APIError(f"{method} {path}: {error.code} {detail}") from None


def find_app(client):
    """The app whose bundle id is BUNDLE_ID itself: the filter also matches longer ones."""
    for app in client.call("GET", "/apps", query={"filter[bundleId]": BUNDLE_ID})["data"]:
        if app["attributes"].get("bundleId") == BUNDLE_ID:
            return app
    raise APIError(f"no App Store Connect app has the bundle id {BUNDLE_ID}: make it (App Store Connect › Apps › + › New App, that bundle id)")


def find_build(client, app_id, wanted, wait_minutes=0):
    query = {"filter[app]": app_id, "sort": "-uploadedDate", "limit": "20",
             "fields[builds]": "version,processingState,uploadedDate,expired"}
    if wanted:
        query["filter[version]"] = wanted
    deadline = time.time() + wait_minutes * 60
    while True:
        builds = client.call("GET", "/builds", query=query)["data"]
        usable = [b for b in builds if b["attributes"]["processingState"] == "VALID" and not b["attributes"]["expired"]]
        if usable:
            return usable[0]
        states = ", ".join(f"{b['attributes']['version']}: {b['attributes']['processingState']}" for b in builds)
        # A freshly uploaded build shows up after a few minutes, PROCESSING, then VALID or rejected.
        rejected = any(b["attributes"]["processingState"] in ("FAILED", "INVALID") for b in builds)
        if rejected or time.time() >= deadline:
            raise APIError(f"no processed build{' ' + wanted if wanted else ''} ({states or 'none uploaded'})")
        print(f"Waiting for App Store Connect to process build {wanted or '(newest)'} ({states or 'not listed yet'})…", flush=True)
        time.sleep(60)


def summarize(lines):
    """Adds `lines` to the Actions run's summary page, where Paul reads the outcome."""
    path = os.environ.get("GITHUB_STEP_SUMMARY")
    if path:
        with open(path, "a") as file:
            file.write("\n".join(lines) + "\n")



def register(client):
    """The App ID, made if missing (App Store Connect's New App lists only registered ones)."""
    found = client.call("GET", "/bundleIds", query={"filter[identifier]": BUNDLE_ID, "limit": "200"})["data"]
    if any(b["attributes"].get("identifier") == BUNDLE_ID for b in found):
        print(f"The App ID {BUNDLE_ID} is registered.")
    else:
        client.call("POST", "/bundleIds", {"data": {"type": "bundleIds", "attributes": {
            "identifier": BUNDLE_ID, "name": "Terra Forma", "platform": "IOS"}}})
        print(f"Registered the App ID {BUNDLE_ID}.")
    try:
        find_app(client)
        print("Its App Store Connect app record exists.")
        summarize([f"App ID {BUNDLE_ID} registered; the app record exists."])
        return True
    except APIError as error:
        print(f"::warning::{error}")
        summarize([f"App ID {BUNDLE_ID} registered; **no app record yet**: App Store Connect › Apps › + › New App."])
        return False


def ensure_internal_group(client, app_id):
    groups = client.call("GET", f"/apps/{app_id}/betaGroups", query={"limit": "200"})["data"]
    group = next((g for g in groups if g["attributes"].get("isInternalGroup") and g["attributes"]["name"] == GROUP), None)
    if group is None:
        body = {"data": {"type": "betaGroups", "attributes": {
            "name": GROUP, "isInternalGroup": True, "hasAccessToAllBuilds": True, "feedbackEnabled": True},
            "relationships": {"app": {"data": {"type": "apps", "id": app_id}}}}}
        group = client.call("POST", "/betaGroups", body)["data"]
        print(f"Made the internal group {GROUP!r}: every build reaches it once processed.")
    return group


def ensure_team_in_group(client, group):
    """Every App Store Connect user of the team, as a tester in the internal group. Returns how many are in."""
    users = client.call("GET", "/users", query={"limit": "200", "fields[users]": "username,firstName,lastName"})["data"]
    present = client.call("GET", f"/betaGroups/{group['id']}/betaTesters", query={"limit": "200", "fields[betaTesters]": "email"})["data"]
    emails = {(t["attributes"].get("email") or "").lower() for t in present}
    added = failed = 0
    for user in users:
        a = user["attributes"]
        email = (a.get("username") or "").lower()
        if not email or email in emails:
            continue
        try:
            client.call("POST", "/betaTesters", {"data": {"type": "betaTesters", "attributes": {
                "email": a["username"], "firstName": a.get("firstName") or "", "lastName": a.get("lastName") or ""},
                "relationships": {"betaGroups": {"data": [{"type": "betaGroups", "id": group["id"]}]}}}})
            added += 1
        except APIError as error:
            # the address is not printed; Apple's message names no one
            failed += 1
            print(f"::warning::A team member couldn't be added to {GROUP!r}: {re.sub(r'[^ ]+@[^ ]+', '<email>', str(error))}")
    print(f"{GROUP!r}: {len(emails) + added} tester(s), {added} added now" + (f", {failed} not added" if failed else "") + ".")
    return len(emails) + added, failed


def ensure_what_to_test(client, build_id, text):
    existing = client.call("GET", f"/builds/{build_id}/betaBuildLocalizations")["data"]
    english = next((l for l in existing if l["attributes"]["locale"] == "en-US"), None)
    if english is None:
        client.call("POST", "/betaBuildLocalizations", {"data": {
            "type": "betaBuildLocalizations", "attributes": {"locale": "en-US", "whatsNew": text},
            "relationships": {"build": {"data": {"type": "builds", "id": build_id}}}}})
    elif english["attributes"].get("whatsNew") != text:
        client.call("PATCH", f"/betaBuildLocalizations/{english['id']}", {"data": {
            "type": "betaBuildLocalizations", "id": english["id"], "attributes": {"whatsNew": text}}})


def testers(client):
    app_id = find_app(client)["id"]
    wait = int(os.environ.get("WAIT_MINUTES", "0") or 0)
    build = find_build(client, app_id, os.environ.get("BUILD", "").strip(), wait)
    version = build["attributes"]["version"]
    print(f"Build {version} ({build['attributes']['processingState']}).")
    group = ensure_internal_group(client, app_id)
    # an internal group made by hand may not take every build by itself: add this one (a no-op if it has it)
    if not group["attributes"].get("hasAccessToAllBuilds"):
        client.call("POST", f"/betaGroups/{group['id']}/relationships/builds", {"data": [{"type": "builds", "id": build["id"]}]})
    count, failed = ensure_team_in_group(client, group)
    ensure_what_to_test(client, build["id"], os.environ.get("WHAT_TO_TEST", "").strip() or WHAT_TO_TEST)
    print("What to Test is set.")
    summarize([f"### Build {version} is in TestFlight's internal group {GROUP}",
               f"{count} tester(s): open TestFlight on a device signed in with your Apple ID to install it."
               + (f" {failed} team member(s) couldn't be added: App Store Connect › TestFlight › {GROUP} › +." if failed else "")])


def ensure_friends_group(client, app_id):
    """The external group, its public link on (an external group needs an internal one first)."""
    groups = client.call("GET", f"/apps/{app_id}/betaGroups", query={"limit": "200"})["data"]
    group = next((g for g in groups if not g["attributes"].get("isInternalGroup") and g["attributes"]["name"] == FRIENDS), None)
    if group is None:
        body = {"data": {"type": "betaGroups", "attributes": {
            "name": FRIENDS, "feedbackEnabled": True},
            "relationships": {"app": {"data": {"type": "apps", "id": app_id}}}}}
        group = client.call("POST", "/betaGroups", body)["data"]
        print(f"Made the external group {FRIENDS!r}.")
    if not group["attributes"].get("publicLinkEnabled"):
        # Apple may hold the link back until a build has passed Beta App Review: a later run turns it on
        try:
            client.call("PATCH", f"/betaGroups/{group['id']}", {"data": {
                "type": "betaGroups", "id": group["id"], "attributes": {"publicLinkEnabled": True}}})
            print(f"Turned on {FRIENDS!r}'s public link.")
        except APIError as error:
            print(f"::warning::{FRIENDS!r}'s public link isn't on yet ({error}): run this again after the review, or turn it on in App Store Connect")
    return group


def missing_test_information(client, app_id):
    """What Beta App Review needs that isn't filled in. Writes the description (ours); never an address."""
    found = client.call("GET", f"/apps/{app_id}/betaAppLocalizations")["data"]
    english = next((l for l in found if l["attributes"]["locale"] == "en-US"), None)
    if english is None:
        english = client.call("POST", "/betaAppLocalizations", {"data": {
            "type": "betaAppLocalizations", "attributes": {"locale": "en-US", "description": BETA_DESCRIPTION},
            "relationships": {"app": {"data": {"type": "apps", "id": app_id}}}}})["data"]
    elif not english["attributes"].get("description"):
        client.call("PATCH", f"/betaAppLocalizations/{english['id']}", {"data": {
            "type": "betaAppLocalizations", "id": english["id"], "attributes": {"description": BETA_DESCRIPTION}}})
    missing = [] if english["attributes"].get("feedbackEmail") else ["Feedback Email"]
    detail = client.call("GET", f"/apps/{app_id}/betaAppReviewDetail")["data"]["attributes"]
    labels = {"contactFirstName": "First Name", "contactLastName": "Last Name", "contactPhone": "Phone Number",
              "contactEmail": "Email (Beta App Review Information)"}
    return missing + [label for key, label in labels.items() if not detail.get(key)]


def friends(client):
    app_id = find_app(client)["id"]
    build = find_build(client, app_id, os.environ.get("BUILD", "").strip(), int(os.environ.get("WAIT_MINUTES", "0") or 0))
    version = build["attributes"]["version"]
    ensure_internal_group(client, app_id)
    group = ensure_friends_group(client, app_id)
    client.call("POST", f"/betaGroups/{group['id']}/relationships/builds", {"data": [{"type": "builds", "id": build["id"]}]})
    ensure_what_to_test(client, build["id"], os.environ.get("WHAT_TO_TEST", "").strip() or WHAT_TO_TEST)
    missing = missing_test_information(client, app_id)
    if missing:
        summarize([f"### Build {version} is in {FRIENDS}, not yet sent to Beta App Review",
                   "Fill in App Store Connect › TestFlight › Test Information: " + ", ".join(missing) + ", then run this again."])
        sys.exit("Beta App Review needs: " + ", ".join(missing) + " (App Store Connect › TestFlight › Test Information)")
    state = client.call("GET", f"/builds/{build['id']}/betaAppReviewSubmission")
    if state.get("data"):
        print(f"Build {version} was already sent to Beta App Review ({state['data']['attributes'].get('betaReviewState')}).")
    else:
        client.call("POST", "/betaAppReviewSubmissions", {"data": {"type": "betaAppReviewSubmissions",
                    "relationships": {"build": {"data": {"type": "builds", "id": build["id"]}}}}})
        print(f"Sent build {version} to Beta App Review.")
    summarize([f"### Build {version} is in {FRIENDS} and with Beta App Review",
               f"Once Apple approves it, anyone with the public link (App Store Connect › TestFlight › {FRIENDS}) can install it."])


def main():
    for name in ("ASC_KEY_ID", "ASC_ISSUER_ID", "ASC_KEY_P8"):
        if not os.environ.get(name):
            sys.exit(f"{name} is not set")
    command = sys.argv[1] if len(sys.argv) > 1 else ""
    client = Client(private_key())
    if command == "register":
        register(client)
    elif command == "testers":
        testers(client)
    elif command == "friends":
        friends(client)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    try:
        main()
    except APIError as error:
        sys.exit(f"App Store Connect refused: {error}")
