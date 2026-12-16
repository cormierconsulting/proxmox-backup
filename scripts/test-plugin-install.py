#!/usr/bin/env python3
"""Exercise the installed PBS package in a disposable, isolated Debian lab only."""
import grp
import hashlib
import json
import os
from pathlib import Path
import pwd
import secrets
import ssl
import subprocess
import time
import urllib.error
import urllib.parse
import urllib.request

release = Path(os.environ.get("PBS_RELEASE_DIR", "/release"))
if os.environ.get("PBS_PLUGIN_LAB") != "1" or not Path("/etc/pbs-plugin-lab").is_file():
    raise SystemExit("This test requires PBS_PLUGIN_LAB=1 and an /etc/pbs-plugin-lab marker in a disposable root")
datastores = Path("/etc/proxmox-backup/datastore.cfg")
if datastores.exists() and any(line.strip() and not line.lstrip().startswith("#") for line in datastores.read_text().splitlines()):
    raise SystemExit("Refusing qualification on a root with configured backup datastores")
report = {"checks": [], "status": "running"}
processes = []
logs = []
host = os.environ.get("PBS_LAB_HOST", "pbs-plugin-lab")
base = f"https://{host}:8007"
endpoint = "/api2/json/config/plugin-packages"
plugin_id = "com.cormierconsulting.hello-pbs"

def check(name, condition):
    if not condition:
        raise AssertionError(name)
    report["checks"].append({"name": name, "status": "passed"})

def stop():
    for process in reversed(processes):
        process.terminate()
    for process in reversed(processes):
        try:
            process.wait(timeout=15)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
    processes.clear()
    for log in logs:
        log.close()
    logs.clear()

def start():
    directory = Path("/var/log/pbs-plugin-lab")
    directory.mkdir(exist_ok=True)
    account = pwd.getpwnam("backup")
    group = grp.getgrnam("backup").gr_gid
    for name in ["proxmox-backup-api", "proxmox-backup-proxy"]:
        log = (directory / f"{name}.log").open("ab")
        logs.append(log)
        options = {"stdout": log, "stderr": subprocess.STDOUT}
        if name.endswith("proxy"):
            options.update(user=account.pw_uid, group=group, extra_groups=[group])
        processes.append(subprocess.Popen([f"/usr/lib/x86_64-linux-gnu/proxmox-backup/{name}"], **options))
        if name.endswith("api"):
            for _ in range(60):
                if Path("/etc/proxmox-backup/proxy.pem").exists() and Path("/run/proxmox-backup/api.pid").exists():
                    break
                if processes[-1].poll() is not None:
                    raise RuntimeError("PBS API exited during startup; see isolated lab logs")
                time.sleep(1)

def request(method, path, values=None, auth=None):
    headers = {}
    if auth:
        headers["Cookie"] = "PBSAuthCookie=" + urllib.parse.quote(auth["ticket"], safe="")
        if method != "GET":
            headers["CSRFPreventionToken"] = auth["CSRFPreventionToken"]
    data = None
    if values is not None:
        headers["Content-Type"] = "application/x-www-form-urlencoded"
        data = urllib.parse.urlencode(values).encode()
    req = urllib.request.Request(base + path, data=data, headers=headers, method=method)
    context = ssl.create_default_context(cafile="/etc/proxmox-backup/proxy.pem")
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), urllib.request.HTTPSHandler(context=context))
    try:
        with opener.open(req, timeout=15) as response:
            body = response.read()
            return response.status, json.loads(body) if body and "application/json" in response.headers.get("Content-Type", "") else body.decode()
    except urllib.error.HTTPError as error:
        error.read()
        return error.code, None

def listing(auth):
    status, result = request("GET", endpoint, auth=auth)
    check("authenticated plugin inventory", status == 200 and "digest" in result)
    return result

def mutation(method, values, auth, expected=True, suffix=""):
    values = dict(values)
    values.setdefault("digest", listing(auth)["digest"])
    status, result = request(method, endpoint + suffix, values, auth)
    if expected and status != 200:
        raise AssertionError(f"{method} {suffix or 'lifecycle'} returned HTTP {status}")
    if not expected and status == 200:
        raise AssertionError("invalid operation was accepted")
    return result

try:
    verified = subprocess.run(["dpkg", "--verify", "proxmox-backup-server"], capture_output=True, text=True)
    check("installed package file checksums", verified.returncode == 0 and not verified.stdout and not verified.stderr)
    password = secrets.token_hex(24)
    subprocess.run(["chpasswd"], input=f"root:{password}\n", text=True, check=True)
    start()
    status, version = 0, {}
    for _ in range(60):
        try:
            status, version = request("GET", "/api2/json/version")
            if status in [200, 401, 403]:
                break
        except (OSError, urllib.error.URLError):
            pass
        if any(process.poll() is not None for process in processes):
            raise RuntimeError("PBS daemon exited during startup; see isolated lab logs")
        time.sleep(1)
    status, login = request("POST", "/api2/json/access/ticket", {"username": "root@pam", "password": password})
    check("native PBS authentication", status == 200)
    auth = login["data"]
    status, version = request("GET", "/api2/json/version", auth=auth)
    check("installed native PBS version endpoint", status == 200 and version["data"]["version"] == "4.2" and version["data"]["release"] == "15")
    expected_revision = json.loads((release / "build-provenance.json").read_text())["source_commit"]
    check("installed binaries match the release source commit", version["data"]["repoid"].strip() == expected_revision)
    packaging_revision = json.loads((release / "build-provenance.json").read_text())["packaging_commit"]
    check("installed package matches the packaging recipe commit", Path("/usr/share/doc/proxmox-backup/plugin-protocol/PACKAGING-COMMIT").read_text().strip() == packaging_revision)
    status, index = request("GET", "/", auth=auth)
    check("installed GUI cache key matches the build", status == 200 and "plugin-build=" + expected_revision in index)
    status, gui = request("GET", "/js/proxmox-backup-gui.js", auth=auth)
    check("installed GUI contains plugin manager", status == 200 and "PBS.config.PluginManager" in gui and "pbsInstalledPluginView" in gui)
    check("anonymous inventory rejected", request("GET", endpoint)[0] in [401, 403])
    package = (release / "hello-pbs-1.0.0.pbsplugin.json").read_text()
    envelope = json.loads(package)
    publisher = hashlib.sha256(bytes.fromhex(envelope["public_key"])).hexdigest()
    check("release publisher fingerprint matches", publisher == (release / "PUBLISHER-SHA256.txt").read_text().strip())
    install = {"package": package, "publisher": publisher, "grants": '["ui.message"]'}
    tampered = dict(envelope)
    tampered["payload"] = tampered["payload"].replace("World", "Mallory")
    mutation("POST", dict(install, package=json.dumps(tampered)), auth, expected=False)
    mutation("POST", dict(install, publisher="0" * 64), auth, expected=False)
    mutation("POST", dict(install, grants="[]"), auth, expected=False)
    check("tamper, wrong publisher and missing grants rejected", not listing(auth)["data"])
    mutation("POST", install, auth)
    check("package installs disabled", listing(auth)["data"][0]["state"] == "disabled")
    status, _ = request("PUT", endpoint, {"id": plugin_id, "operation": "enable", "digest": listing(auth)["digest"]},
                        {"ticket": auth["ticket"], "CSRFPreventionToken": ""})
    check("missing CSRF token rejected", status in [401, 403] and listing(auth)["data"][0]["state"] == "disabled")
    run = {"id": plugin_id, "action": "hello", "operation_id": secrets.token_hex(16)}
    mutation("POST", run, auth, expected=False, suffix="/run")
    check("disabled action rejected", True)
    configuration = {"name": "PBS Demo", "greeting": "Bonjour", "number": 7, "enthusiastic": False}
    mutation("PUT", {"id": plugin_id, "operation": "configure", "configuration": json.dumps(configuration)}, auth)
    mutation("PUT", {"id": plugin_id, "operation": "enable"}, auth)
    old_digest = listing(auth)["digest"]
    receipt = mutation("POST", dict(run, digest=old_digest), auth, suffix="/run")["data"]
    check("configured action result", "Bonjour, PBS Demo!" in receipt["message"] and "7" in receipt["message"])
    replay = mutation("POST", dict(run, digest=old_digest), auth, suffix="/run")["data"]
    check("retry returns the original durable receipt", replay == receipt and len(listing(auth)["data"][0]["receipts"]) == 1)
    mutation("PUT", {"id": plugin_id, "operation": "disable", "digest": old_digest}, auth, expected=False)
    check("stale digest rejected", listing(auth)["data"][0]["state"] == "enabled")
    # Stop both installed daemons and start them again, retaining the on-disk registry.
    stop()
    start()
    for _ in range(60):
        try:
            if request("GET", "/api2/json/version", auth=auth)[0] == 200:
                break
        except (OSError, urllib.error.URLError):
            pass
        time.sleep(1)
    after = listing(auth)["data"][0]
    check("restart preserves installation, configuration and receipts", after["state"] == "enabled" and after["configuration"] == configuration and after["receipts"][0] == receipt)
    viewer_password = secrets.token_hex(24)
    status, _ = request("POST", "/api2/json/access/users", {"userid": "plugin-audit@pbs", "password": viewer_password}, auth)
    check("create isolated audit test user", status == 200)
    status, _ = request("PUT", "/api2/json/access/acl", {"path": "/", "role": "Audit", "auth-id": "plugin-audit@pbs"}, auth)
    check("grant audit-only privileges", status == 200)
    status, viewer = request("POST", "/api2/json/access/ticket", {"username": "plugin-audit@pbs", "password": viewer_password})
    check("audit user authentication", status == 200)
    viewer = viewer["data"]
    check("audit user can list plugins", request("GET", endpoint, auth=viewer)[0] == 200)
    status, _ = request("PUT", endpoint, {"id": plugin_id, "operation": "disable", "digest": listing(auth)["digest"]}, viewer)
    check("audit user cannot mutate plugins", status in [401, 403])
    mutation("PUT", {"id": plugin_id, "operation": "disable"}, auth)
    mutation("POST", dict(install, package=(release / "hello-pbs-1.1.0.pbsplugin.json").read_text()), auth)
    check("compatible signed update", listing(auth)["data"][0]["version"] == "1.1.0")
    mutation("PUT", {"id": plugin_id, "operation": "rollback"}, auth)
    check("rollback restores prior package", listing(auth)["data"][0]["version"] == "1.0.0")
    mutation("DELETE", {"id": plugin_id}, auth)
    check("uninstall removes plugin", not listing(auth)["data"])
    mutation("POST", install, auth)
    check("reinstall retains settings and starts disabled", listing(auth)["data"][0]["configuration"] == configuration and listing(auth)["data"][0]["state"] == "disabled")
    mutation("POST", dict(install, reset_configuration=True), auth, expected=False)
    check("install reset cannot replace an installed plugin's settings", listing(auth)["data"][0]["configuration"] == configuration)
    mutation("DELETE", {"id": plugin_id}, auth)
    mutation("POST", dict(install, reset_configuration=True), auth)
    defaults = {field["id"]: field["default"] for field in json.loads(envelope["payload"])["configuration"]}
    fresh = listing(auth)["data"][0]
    check("explicit reinstall reset discards retained settings and stays disabled", fresh["configuration"] == defaults and fresh["state"] == "disabled")
    report["status"] = "passed"
except Exception as error:
    report["status"] = "failed"
    report["error"] = str(error)
    raise
finally:
    stop()
    report["source_commit"] = json.loads((release / "build-provenance.json").read_text())["source_commit"]
    report["packaging_commit"] = json.loads((release / "build-provenance.json").read_text())["packaging_commit"]
    (release / "installation-test-report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Installed PBS lifecycle validation: {report['status']} ({len(report['checks'])} checks)")
