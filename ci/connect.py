"""App Store Connect, through its API. Safe to run again.

    connect.py register   the two bundle ids, each with HealthKit
    connect.py testers    the internal TestFlight group: every build, for the account's owner
"""
import json, os, re, sys, time, urllib.error, urllib.parse, urllib.request
import jwt

API = "https://api.appstoreconnect.apple.com/v1"
IDS = {"com.pbordjadze.widgetpack": "Widget Pack", "com.pbordjadze.widgetpack.widgets": "Widget Pack Widgets"}

# Rebuilt from its base64 alone: a pasted key can lose its line breaks.
body = re.sub(r"-----[A-Z ]*-----|\s", "", os.environ["ASC_KEY_P8"])
key = "-----BEGIN PRIVATE KEY-----\n" + "\n".join(re.findall(".{1,64}", body)) + "\n-----END PRIVATE KEY-----\n"
now = int(time.time())
token = jwt.encode({"iss": os.environ["ASC_ISSUER_ID"], "iat": now, "exp": now + 600, "aud": "appstoreconnect-v1"},
                   key, algorithm="ES256", headers={"kid": os.environ["ASC_KEY_ID"]})


class Refused(Exception):
    pass


def call(method, path, data=None):
    request = urllib.request.Request(API + path, method=method, data=data and json.dumps({"data": data}).encode(),
                                     headers={"Authorization": f"Bearer {token}", "Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(request, timeout=60) as reply:
            return json.loads(reply.read() or b"{}").get("data")
    except urllib.error.HTTPError as error:
        # Never an address: these logs can be public.
        raise Refused(re.sub(r'[^ "=]+(@|%40)[^ "&]+', "<email>", f"{method} {path}: {error.code} {error.read().decode()}")) from None


def register():
    for identifier, name in IDS.items():
        found = call("GET", "/bundleIds?limit=200&filter[identifier]=" + urllib.parse.quote(identifier))
        bundle = next((b for b in found if b["attributes"]["identifier"] == identifier), None) or call(
            "POST", "/bundleIds", {"type": "bundleIds", "attributes": {"identifier": identifier, "name": name, "platform": "IOS"}})
        have = {c["attributes"]["capabilityType"] for c in call("GET", f"/bundleIds/{bundle['id']}/bundleIdCapabilities")}
        if "HEALTHKIT" not in have:
            call("POST", "/bundleIdCapabilities", {
                "type": "bundleIdCapabilities", "attributes": {"capabilityType": "HEALTHKIT"},
                "relationships": {"bundleId": {"data": {"type": "bundleIds", "id": bundle["id"]}}}})
        print(identifier, "ready, with HealthKit")
    record = any(a["attributes"]["bundleId"] == "com.pbordjadze.widgetpack" for a in call("GET", "/apps?limit=200"))
    print("App Store Connect record:", "yes" if record else "not made yet")
    if "GITHUB_OUTPUT" in os.environ:
        with open(os.environ["GITHUB_OUTPUT"], "a") as output:
            output.write(f"record={'yes' if record else 'no'}\n")


def testers():
    app = next((a for a in call("GET", "/apps?limit=200") if a["attributes"]["bundleId"] == "com.pbordjadze.widgetpack"), None)
    if not app:
        raise SystemExit("App Store Connect has no app for com.pbordjadze.widgetpack yet")
    groups = call("GET", f"/apps/{app['id']}/betaGroups?limit=200")
    group = next((g for g in groups if g["attributes"]["isInternalGroup"]), None) or call("POST", "/betaGroups", {
        "type": "betaGroups", "attributes": {"name": "Team", "isInternalGroup": True, "hasAccessToAllBuilds": True},
        "relationships": {"app": {"data": {"type": "apps", "id": app["id"]}}}})
    print("Builds:", [(b["attributes"]["version"], b["attributes"]["processingState"])
                      for b in call("GET", f"/builds?filter[app]={app['id']}&limit=10")])
    link = f"/betaGroups/{group['id']}/relationships/betaTesters"
    team = call("GET", "/users?limit=200")
    inside = {(t["attributes"].get("email") or "").lower() for t in call("GET", f"/betaGroups/{group['id']}/betaTesters?limit=200")}
    for user in team:
        owner = "ACCOUNT_HOLDER" in user["attributes"]["roles"]
        print("The owner" if owner else "Someone else on the team", "in" if user["attributes"]["username"].lower() in inside else "not in")
    # The app is the owner's own: nobody else on the team is invited.
    for user in [u for u in team if "ACCOUNT_HOLDER" in u["attributes"]["roles"]]:
        person = user["attributes"]
        email = urllib.parse.quote(person["username"])
        known = [{"type": "betaTesters", "id": t["id"]} for t in call("GET", f"/betaTesters?filter[email]={email}")]
        if any(t in call("GET", link + "?limit=200") for t in known):
            continue
        # A tester of another app of the team is added as they are; a new one is made.
        ways = [lambda t=t: call("POST", link, [t]) for t in known] or [lambda: call("POST", "/betaTesters", {
            "type": "betaTesters", "attributes": {"email": person["username"], "firstName": person.get("firstName") or "",
                                                  "lastName": person.get("lastName") or ""},
            "relationships": {"betaGroups": {"data": [{"type": "betaGroups", "id": group["id"]}]}}})]
        for way in ways:
            try:
                way()
                break
            except Refused as error:
                print("::warning::" + " ".join(str(error).split()))
    count = len(call("GET", link + "?limit=200"))
    print("Testers in the internal group:", count)
    if not count:
        raise SystemExit("Nobody can install it yet")


{"register": register, "testers": testers}[sys.argv[1]]()
