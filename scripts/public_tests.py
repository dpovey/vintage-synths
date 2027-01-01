#!/usr/bin/env python3
"""The tests of scripts/public.py: things that don't belong, put into a repository made for the test, among them one that a later commit takes out again."""
import os, subprocess, sys, tempfile, unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().with_name("public.py")
WORD = "Quellwolf"   # stands for a private word
CLEAN = {k: v for k, v in os.environ.items() if not k.startswith(("GIT_", "SYNTH_"))} | {"GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1"}


class Public(unittest.TestCase):
    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.at, self.words = Path(t.name, "repo"), Path(t.name, "words")
        self.at.mkdir()
        self.words.write_text(f"# a comment\n{WORD}\n")
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Somebody"); self.git("config", "user.email", "somebody@" "public.org")
        self.commit("first", {"notes/a.md": "one\n", "plugins/one/sounds/kick.bin": b"\0\xff" * 500, "demo/one.png": b"\x89PNG\r\n" + b"\0\xff" * 500})
        self.git("switch", "-qc", "work")

    def git(self, *words):
        return subprocess.run(["git", *words], cwd=self.at, env=CLEAN, check=True, capture_output=True, text=True).stdout.strip()

    def commit(self, message, files=(), *more):
        for name, what in dict(files).items():
            f = self.at / name
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_bytes(what if isinstance(what, bytes) else what.encode())
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", message, *more)
        return self.git("rev-parse", "HEAD")[:10]

    def look(self, *words, **env):
        r = subprocess.run([sys.executable, SCRIPT, *(words or ("HEAD", "--since", "main"))], cwd=self.at, env=CLEAN | {"SYNTH_PRIVATE_WORDS": str(self.words)} | env, capture_output=True, text=True)
        self.assertNotIn(WORD.lower(), (r.stdout + r.stderr).lower())
        return r.returncode, r.stdout + r.stderr

    def finds(self, *said):
        code, out = self.look()
        self.assertEqual(code, 1, out)
        for s in said:
            self.assertIn(s, out)

    def test_what_belongs_passes(self):
        self.commit("more\n\nCo-Authored-By: Claude <noreply@anthropic.com>", {"notes/b.md": "see @you, user@example.com, git@github.com:a/b, 1.2.3\n", "plugins/two/sounds/snare.bin": b"\0\xfe" * 600, "demo/two.png": b"\x89PNG\r\n" + b"\0\xfe" * 600})
        self.assertEqual(self.look()[0], 0, self.look()[1])

    def test_a_word_that_a_later_commit_takes_out(self):
        bad = self.commit("a note", {"notes/b.md": f"fine\nthe {WORD.upper()} project\n"})
        self.commit("tidy", {"notes/b.md": "fine\n"})
        self.finds(f"{bad}  notes/b.md:2: a private word (line 2 of the list)")

    def test_a_file_that_a_later_commit_takes_out(self):
        bad = self.commit("a scan", {"notes/scan.jpg": b"\xff\xd8\xff" + b"\0" * 900})
        self.git("rm", "-q", "notes/scan.jpg"); self.commit("tidy")
        self.finds(f"{bad}  notes/scan.jpg: a kind of file")

    def test_names_messages_people_and_paths(self):
        name = self.commit("x", {f"notes/{WORD}.md": "x\n"})
        message = self.commit(f"for {WORD}")
        person = self.commit("y", {}, "--author=Else <else@" "work.org>")
        path = self.commit("z", {"c.py": "open('/Us" + "ers/me/x')\nmail = 'me@" "work.org'\n"})
        self.finds(f"{name}  the name of a file", f"{message}  message", f"{person}  author", f"{path}  c.py:1: a path", f"{path}  c.py:2: an email address")
        self.assertEqual(self.look("HEAD", "--since", "main", "--name", f"{WORD}-1")[1].count("its name"), 1)

    def test_a_websites_page_called_home(self):
        self.commit("a source", {"notes/b.md": "[a page](https://sites.example.com/site/someone/home/trouble/a-pedal), https://example.com/home/x\n"})
        self.assertEqual(self.look()[0], 0, self.look()[1])
        for n, text in enumerate(["see /ho" "me/me/x", "cc -I/ho" "me/me/x", "file:///ho" "me/me/x", "https://example.com/?file=/ho" "me/me/x", "https://example.com/home/x, then /ho" "me/me/x",
                                  *(f"http://{host}/ho" "me/me/x" for host in ("a-mac.local", "a.b.lan", "box.home", "box.internal", "10.0.0.7", "127.0.0.1", "localhost"))]):
            bad = self.commit("a path", {f"notes/c{n}.md": text + "\n"})
            self.finds(f"{bad}  notes/c{n}.md:1: a path")

    def test_a_recording_a_rom_and_what_is_too_large(self):
        self.commit("sounds", {"demo/a.wav": b"RIFF" + b"\0\xff" * 99, "plugins/one/rom.bin": b"\0\xff" * 99, "notes/hidden.txt": b"RIFF" + b"\0\xfe" * 99, "demo/one.png": b"\x89PNG\r\n" + b"\0\xff" * 5000, "notes/table.txt": "1234567\n" * 200_000})
        self.finds("demo/a.wav: a kind", "plugins/one/rom.bin: a kind", "notes/hidden.txt: a kind", "demo/one.png: 10,006 bytes, larger", "notes/table.txt: 1,600,000 bytes of text")

    def test_a_word_inside_a_program(self):
        self.commit("a build", {"plugins/one/sounds/kick.bin": b"\0\xff" + WORD.encode() + b"\0" * 9})
        self.finds("kick.bin")

    def test_what_only_the_merge_adds(self):
        self.commit("ours", {"notes/a.md": "ours\n"})
        self.git("switch", "-q", "main"); self.commit("theirs", {"notes/a.md": "theirs\n"}); self.git("switch", "-q", "work")
        subprocess.run(["git", "merge", "-q", "main"], cwd=self.at, env=CLEAN, capture_output=True)
        bad = self.commit("merge", {"notes/a.md": f"ours\ntheirs\n{WORD}\n"})
        self.finds(f"{bad}  notes/a.md:3: a private word")

    def test_keys_and_passwords(self):
        # put together here, or this file would be stopped itself
        bad = ["gh" "p_" + "a1B2" * 9, "github" "_pat_" + "a1B2" * 9, "-----BEGIN OPENSSH PRIV" "ATE KEY-----", "-----BEGIN PRIV" "ATE KEY-----", "AKI" "A" + "ABCD2345" * 2, "otp" "auth://totp/x?secret=ABC", "CERTUM_OTP" "AUTH=otp" "auth://totp",
               "pass" "word=hunter", "pass" "word: hunter2hunter", 'API_' 'KEY = "abcdefgh"', "SIGN_TO" "KEN='abcdefgh'", '"client_sec' 'ret": "abcdefgh"', "export APP_PASS" "WORD=correcthorse",
               "pass" "word: Tr0ub4dor&3!x", 'pass' 'word = "correct horse battery"', "DB_PA" "SS=s3cr3t-db", "tool --pass" "word hunter22", "tool --tok" "en=ab12cd34ef", "gl" "pat-" + "a1B2" * 5, "h" "f_" + "aBcD" * 9, "np" "m_" + "a1B2" * 9, "sk_" "live_" + "a1B2" * 6]
        commit = self.commit("keys", {"notes/b.md": "".join(f"{b}\n" for b in bad)})
        out = self.look()[1]
        for n in range(1, len(bad) + 1):
            self.assertIn(f"{commit}  notes/b.md:{n}: a key or a password", out, bad[n - 1])
        self.assertNotIn("hunter", out)

    def test_naming_a_secret_is_no_secret(self):
        self.commit("workflow", {"notes/b.md": "password: ${{ secrets.CERTUM_PASSWORD }}\nGH_TOKEN: ${{ github.token }}\ngh secret set CERTUM_EMAIL --env windows-signing\nlet token = tokens.next();\n"
                                 "PASSWORD=$1\nPASSWORD=\"$PASSWORD\"\nthe password: ask for it\ntoken=<yours>\ncode(f\"otpauth://totp/x?secret={secret}\")\npublicKeyToken=\"6595b64144ccf1df\"\npersist-credentials: false\ntool --password \"$PASSWORD\" --token $TOKEN\nlet pass = first_pass(2);\n--password FILE reads it\n"})
        self.assertEqual(self.look()[0], 0, self.look()[1])

    def test_files_that_hold_keys(self):
        names = "app/.env", ".env.local", "notes/a.p12", "notes/a.p8", "notes/a.pem"
        bad = self.commit("files", {n: "x\n" for n in names})
        self.git("rm", "-q", *names); self.commit("tidy")
        self.finds(*(f"{bad}  {n}: a kind of file that holds keys" for n in names))

    def test_a_tags_message(self):
        self.git("tag", "-a", "v1", "-m", f"for {WORD}", "main"); self.git("tag", "-a", "v2", "-m", "fine", "main")
        code, out = self.look("v1", "--since", "main")
        self.assertEqual(code, 1); self.assertIn("tag  message: a private word", out)
        self.assertEqual(self.look("v2", "--since", "main")[0], 0)

    def test_without_the_list_it_fails(self):
        self.assertEqual(self.look(SYNTH_PRIVATE_WORDS="")[0], 1)
        self.assertEqual(self.look(SYNTH_PRIVATE_WORDS=str(self.at / "none"))[0], 1)
        self.words.write_text("# nothing\n")
        self.assertEqual(self.look()[0], 1)

    def test_a_text(self):
        (self.at / "text").write_text(f"good\n{WORD}\n")
        self.assertIn("line 2: a private word", self.look("--text", "text", "--since", "main")[1])


if __name__ == "__main__":
    unittest.main()
