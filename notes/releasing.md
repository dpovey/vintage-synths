# Making a release

For whoever publishes a version of the synths. What was decided and why is in [packaging](packaging.md).

## Versions

- One number covers every synth, the effects and the app: `version` in `Cargo.toml`. The git tag is the same with a `v`, as in `v0.2.0`.
- **Each release raises the middle number** and has 0 at the end. The first is 0.2.0; a repair of 0.2.0 is 0.3.0. The last number belongs to
  `scripts/bundle.sh`, which raises it on each developer's Mac, so the same one can mean different files.
- Beta or not is said on the release page, not in the number: Audio Units have room for three plain numbers only.
- After the first release, never change a plug-in's IDs or a parameter's ID. Saved projects find their synth and its settings by them.

## Once: the Mac certificates

Only the Apple account's holder can do this, on the Mac that builds the releases. Nothing here belongs in the repository, a chat or an email.

First open [your account](https://developer.apple.com/account) and [App Store Connect](https://appstoreconnect.apple.com), and accept any agreement they show. Until then Apple can refuse steps 2 to 6.

1. **Make two request files,** one for each certificate: Apple refuses a file that it has seen before ("CSR has been used"). In Terminal run `open "/System/Library/CoreServices/Certificate Assistant.app"`. If only its menu
   appears, look in the menu bar; Keychain Access has the same under Keychain Access > Certificate Assistant. Choose Request a Certificate From a Certificate Authority. Enter your email and name, choose "Saved to disk", leave
   the CA's email empty, and save as `application`. Do it again and save as `installer`. *It worked if* there are two `.certSigningRequest` files, and the login keychain has two new private keys under your name.
2. **Make the first certificate.** On [Certificates](https://developer.apple.com/account/resources/certificates/list) press +, choose **Developer ID Application**, and continue.
   If it asks for a certification authority, choose **G2 Sub-CA**: [the older one ends on 1 February 2027](https://www.apple.com/certificateauthority/). Upload the `application` file, download the certificate, and double-click it. If a keychain is asked for, choose login.
3. **Make the second:** the same with **Developer ID Installer** and the `installer` file.
4. **Add Apple's own certificate and check.** Download the [Developer ID G2 certificate](https://www.apple.com/certificateauthority/DeveloperIDG2CA.cer) and double-click it, for the login keychain too: without it a new Mac
   counts yours as not valid. Then run `security find-identity -v`. *It worked if* two lines say `Developer ID Application: YOUR NAME (TEAM)` and `Developer ID Installer: YOUR NAME (TEAM)`, and the last line says
   `2 valid identities found` or more.
5. **Make the notary key.** In [App Store Connect](https://appstoreconnect.apple.com/access/integrations/api) under Users and Access > Integrations > App Store Connect API > Team Keys, press +
   (the first time, press Request Access before that). Name it `notary`, give it the role **Developer**, and generate it. Download the `.p8` file: **Apple lets you do that once.** Leave the page open for the Issuer ID and Key ID.
6. **Put the key in the keychain.** Run `xcrun notarytool store-credentials vintage-synths` and answer what it asks: the path of the `.p8` file (drag the file into the window), the Key ID and the Issuer ID.
   *It worked if* it says that the credentials were validated and saved, and `xcrun notarytool history --keychain-profile vintage-synths` gives no error.
   If it says that agreements are missing or expired, accept them as above and run it again.
7. **Keep copies.** In Keychain Access under My Certificates, select both certificates, choose File > Export Items, and save them as a `.p12` with a password. Put that and the
   `.p8` file in a password manager, then delete the files from the disk. Without them a new Mac needs new certificates.

**Stay at the Mac for the first signed build.** It may stop and ask for the Mac's password to use a private key: for `codesign`, which signs the synths, and near the end for `productbuild`, which signs the
installer. Choose **Always Allow**, or it asks again for every file.

**Ours end on 28 January 2028.** Make new ones before then, by the same steps. [Released installers go on working](https://developer.apple.com/support/certificates/), because `mac.sh` puts a trusted timestamp in them. Never revoke
a certificate only because it is old: nobody could install what it has signed any more.

**From now on `mac.sh` sends each installer to Apple's notary** unless it is run with `SIGN=no`.

## Before each release

Write the release notes ([0.2.0's](release-0.2.0.md) as the pattern).

Everything is built from one commit on `main`, with nothing uncommitted.

**For 0.2.0** there is no earlier release: leave out step 2 and the old project in step 6.
Step 6 needs only the Mac: nobody has a PC for it, and the page says so.

1. Raise the version in `Cargo.toml`, run `cargo check` so that `Cargo.lock` follows, and run `scripts/check.sh`.
2. Compare the sound with the last release: `scripts/same_sound.py` ([how](../CONTRIBUTING.md#build-and-check)). Every difference must be one you meant.
3. Get the tools, once: `scripts/release/tools.sh FOLDER`, about 6 GB, then `export SYNTH_TOOLS=FOLDER` in each new Terminal window. `scripts/release/licences.sh` renews `THIRD-PARTY.txt` if a library has changed.
   Commit, push.
4. **Mac:** close Logic and MainStage, then run `SIGN=must scripts/release/mac.sh BUILD` and `scripts/release/check-mac.sh BUILD/out`. `SIGN=must` stops if a certificate is missing. The check needs no installation. At the end it must say
   `all passed`, and Gatekeeper's line must say `accepted`.
   If the wait for Apple's answer breaks off, don't build again. Look with `xcrun notarytool history --keychain-profile vintage-synths` until it says `Accepted`. Then run `xcrun stapler staple` with the `.pkg`, and after that, in its
   folder, `shasum -a 256 NAME.pkg > NAME.pkg.sha256`: stapling changes the file.
5. **Windows:** on GitHub, Actions > Windows installer > Run workflow. When it is green, download `windows-installer` from the run's page.
6. **By hand,** on a Mac and a PC without the synths: install, open a project saved with the last release, play it, run the uninstaller. Follow the [Mac sheet](mac-test.md) and the [Windows sheet](windows-test.md).
   **Publish the very files you tried:** a second build of the same commit is another file. Compare their SHA-256 with the `.sha256` files.

## Publish

1. Tag the commit that was built, and push the tag. If Windows goes out too, put `vX.Y.0-windows-beta` on the same commit and push that: a tag made on GitHub's release form would land on the newest commit instead.
2. Make a GitHub release from the tag with the `.pkg`, its `.sha256` file and the release notes.
   - **The unsigned Windows `.exe`** gets a pre-release of its own with its `.sha256` file and [its own text](release-0.2.0-windows.md), if its workflow passed on the same commit. So the Mac one
     stays GitHub's "latest". Say on the page that nobody has played it on a real PC, until somebody has.
3. Download each from its release page. Install the Mac one once more, and the Windows one if you have a PC; otherwise compare its SHA-256. Only a downloaded file shows the warnings a visitor sees.
4. Run `scripts/release/ids.py BUILD/out/ids.txt --keep` and commit `scripts/release/ids.txt`. From then on the Mac check fails if an ID has gone or changed, or if
   a new parameter comes before an old one in the [Audio Unit's list](packaging.md#a-parameters-place-in-the-list).

**The first time only,** also correct what says that nothing is published:

- the README: the first paragraph of [Download](../README.md#download), what it says there about Logic, the first line of [Play without a DAW](../README.md#play-without-a-daw), and the roadmap's last line
- [using the synths](../docs/using.md#the-app): how to get the app
- the draft lines in the release notes for [Mac](release-0.2.0.md) and [Windows](release-0.2.0-windows.md)
- the website: [its steps for a release](website.md#a-new-release)
- [packaging](packaging.md): what is left, the signature, the installation; and the same steps of its [flow diagram](packaging-flow.html)
- the repository's description on GitHub, which still speaks of Audio Units for Logic and MainStage alone

## What the install page says about Windows

The text is in the [Windows release notes](release-0.2.0-windows.md#windows-will-warn-you).

Once SignPath has accepted the project and the files are signed, it changes: Windows then names SignPath Foundation as the publisher, and can still warn until enough people have
installed that version.
