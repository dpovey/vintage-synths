"""Signs in to Certum's cloud on GitHub's Windows, so that Windows' signtool can use our certificate.

    certum.py install      fetches Certum's program SimplySign Desktop and installs it
    certum.py login        signs in and prints the thumbprint of the certificate in windows-signer.txt once Windows has it
    certum.py logout       ends the session
    certum.py test         checks the calculation of the code, on any system

login reads CERTUM_EMAIL and CERTUM_OTPAUTH, the otpauth:// text in the QR code from Certum. Whoever has both can sign as us: they are
only in GitHub's environment windows-signing. Certum documents a sign-in by phone only. That its program takes /autologin with a user
and a code is from github.com/Curtion/certsign, which runs on a PC; github.com/maddada/Ghostex signs on GitHub, but types into the window.
"""
import base64, hashlib, hmac, os, pathlib, re, struct, subprocess, sys, time, urllib.parse, urllib.request

VERSION = "9.4.5.95"
SHA256 = "6309e8b46f1f4e786288e777aef515a2c30d885165b71a21191e9941badebd6b"
URL = f"https://files.certum.eu/software/SimplySignDesktop/Windows/{VERSION}/SimplySignDesktop-{VERSION}-64-bit-en.msi"
EXE = r"C:\Program Files\Certum\SimplySign Desktop\SimplySignDesktop.exe"
SIGNER = pathlib.Path(__file__).with_name("windows-signer.txt")


def code(otpauth, now):
    """The code for that second (RFC 6238), and how many seconds it still holds."""
    url = urllib.parse.urlsplit(otpauth.strip())
    q = {k.lower(): v for k, v in urllib.parse.parse_qsl(url.query)}
    if url.scheme != "otpauth" or not q.get("secret"):
        sys.exit("CERTUM_OTPAUTH is not the otpauth:// text of a QR code")
    secret = q["secret"].replace(" ", "").rstrip("=").upper()
    key = base64.b32decode(secret + "=" * (-len(secret) % 8))
    # Certum's codes use SHA-256, unlike most
    algorithm = q.get("algorithm", "SHA256").lower().replace("-", "")
    digits, period = int(q.get("digits", 6)), int(q.get("period", 30))
    h = hmac.new(key, struct.pack(">Q", int(now) // period), algorithm).digest()
    n = struct.unpack_from(">I", h, h[-1] & 15)[0] & 0x7FFFFFFF
    return str(n % 10**digits).zfill(digits), period - int(now) % period


def test():
    """The examples of RFC 6238, appendix B."""
    for algorithm, size, at, want in (("SHA1", 20, 59, "94287082"), ("SHA256", 32, 59, "46119246"), ("SHA256", 32, 1111111109, "68084774"),
                                      ("SHA512", 64, 59, "90693936")):
        secret = base64.b32encode((b"1234567890" * 7)[:size]).decode().rstrip("=")
        got = code(f"otpauth://totp/x?secret={secret}&algorithm={algorithm}&digits=8&period=30", at)
        if got != (want, 30 - at % 30):
            sys.exit(f"FAIL {algorithm} at {at}: {got}")
    print("ok   the code")


def install():
    msi = pathlib.Path(os.environ["RUNNER_TEMP"], "simplysign.msi")
    for attempt in range(3):
        try:
            with urllib.request.urlopen(URL, timeout=60) as r, msi.open("wb") as f:
                while part := r.read(1 << 20):
                    f.write(part)
            break
        except OSError as e:
            print("download:", e)
            time.sleep(10)
    with msi.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != SHA256:
            sys.exit("SimplySign Desktop is not the file expected: look why before changing the checksum")
    done = subprocess.run(["msiexec", "/i", str(msi), "/qn", "/norestart"]).returncode
    if done not in (0, 3010) or not os.path.exists(EXE):   # 3010: Windows would like to restart
        sys.exit(f"SimplySign Desktop did not install: {done}")
    print("ok   SimplySign Desktop", VERSION, "; certificates here before the sign-in:", len(certificates()))


def certificates():
    """Thumbprint and last day of each certificate whose key Windows can use."""
    ask = r"Get-ChildItem Cert:\CurrentUser\My | Where-Object HasPrivateKey | ForEach-Object { $_.Thumbprint + ' ' + $_.NotAfter.ToString('yyyy-MM-dd') }"
    said = subprocess.run(["powershell", "-NoProfile", "-Command", "$ErrorActionPreference = 'Stop'; " + ask], capture_output=True, text=True)
    if said.returncode:
        sys.exit(f"Windows doesn't list its certificates: {said.stderr}")
    return dict(line.split() for line in said.stdout.splitlines() if line.strip())


def windows():
    """The titles of the open windows, without any that could hold an address or a code."""
    ask = "Get-Process | Where-Object MainWindowTitle | ForEach-Object { $_.ProcessName + ': ' + $_.MainWindowTitle }"
    said = subprocess.run(["powershell", "-NoProfile", "-Command", ask], capture_output=True, text=True).stdout
    return [line for line in said.splitlines() if "@" not in line and not re.search(r"\d{4}", line)]


def logout():
    if os.path.exists(EXE):
        try:
            subprocess.run([EXE, "/close"], timeout=20)
        except subprocess.TimeoutExpired:
            pass
    subprocess.run(["taskkill", "/f", "/im", os.path.basename(EXE)], capture_output=True)


def login():
    # taken out, so that no program started from here is handed them
    email, otpauth = os.environ.pop("CERTUM_EMAIL", ""), os.environ.pop("CERTUM_OTPAUTH", "")
    if not email or not otpauth:
        sys.exit("CERTUM_EMAIL and CERTUM_OTPAUTH are missing: they are in the environment windows-signing, which only main can use")
    signer = SIGNER.read_text().strip() if SIGNER.exists() else ""
    before = certificates()
    # each code works once. Twice only, so that a wrong secret doesn't lock the account
    for attempt in (1, 2):
        now, left = code(otpauth, time.time())
        if left < 15 or attempt == 2:
            time.sleep(left + 1)
            now, left = code(otpauth, time.time())
        print(f"::add-mask::{now}", flush=True)
        # free of this step, or GitHub would wait for it to end
        program = subprocess.Popen([EXE, "/autologin", email, now], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                                   stderr=subprocess.DEVNULL, creationflags=subprocess.DETACHED_PROCESS | subprocess.CREATE_NEW_PROCESS_GROUP)
        end = time.time() + 90
        while time.time() < end:
            time.sleep(3)
            new = {k: v for k, v in certificates().items() if k not in before}
            if signer in new:
                print(f"ok   signed in; the certificate is valid until {new[signer]}")
                return
            if new and not signer:
                sys.exit(f"signed in. Put the right thumbprint in {SIGNER.name}, by a reviewed change: " + ", ".join(f"{k} until {v}" for k, v in new.items()))
        ended = program.poll()
        print(f"attempt {attempt}: no certificate after 90 s; SimplySign Desktop", "is still running" if ended is None else f"ended with {ended}",
              "; other certificates:", ", ".join(new) or "none", "; windows:", windows(), flush=True)
        logout()
    sys.exit("could not sign in to Certum")


if __name__ == "__main__":
    {"install": install, "login": login, "logout": logout, "test": test}[sys.argv[1]]()
