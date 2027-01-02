# Making a release

For whoever publishes a version of the synths. What was decided and why is in [packaging](packaging.md). A [plan](one-button-release.md) would leave one button of all this.

## Versions

- One number covers every synth, the effects and the app: `version` in `Cargo.toml`. The git tag is the same with a `v`, as in `v0.2.0`.
- **A release raises the middle number; one that only repairs the last raises the last number,** as 0.2.1 does. A published file is never changed under the same version: MainStage and Logic remember a plug-in by its version.
- **Last numbers from 100 up are local installs.** `scripts/bundle.sh` counts them on each developer's Mac, so the same one can mean different files.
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

## Once a year: the Windows certificate

[Certum's certificate](packaging.md#the-certificate-to-buy) lasts a year. GitHub signs with it, without the phone, once these three things are there.

1. **Save the QR code.** Certum shows it when you activate SimplySign, its phone app. Take a screenshot before you scan it. **Whoever has the code and the account's email can sign as you,** so keep the picture
   off every shared or synchronised folder.
2. **Give both to GitHub.** They go into the environment `windows-signing`, which only `main` can use. In the repository's folder on the Mac, run the two lines below. The first reads the picture and shows nothing; the second asks for the email of
   the SimplySign account. *It worked if* the first says "one sign-in code read" and `gh secret list --env windows-signing` names both.

   ```sh
   code=$(swift scripts/release/qr.swift "PICTURE") && printf %s "$code" | gh secret set CERTUM_OTPAUTH --env windows-signing; unset code
   gh secret set CERTUM_EMAIL --env windows-signing
   ```
3. **Say which certificate is ours.** On GitHub, run Actions > Windows installer with "our certificate". Without `scripts/release/windows-signer.txt` it stops after the sign-in, and says the certificate's thumbprint (40 digits and letters).
   Compare that with the certificate's page at Certum, put it in that file, and run the workflow again. A new certificate needs a new thumbprint. Once a run has signed in, delete the picture.

If the code leaks, get a new one from Certum ("Recovering access"), ask them to confirm that the old one no longer works, and repeat steps 1 and 2. If anything was signed that isn't ours, have the certificate revoked.

## Before each release

Write the release notes ([0.5.0's](release-0.5.0.md) as the pattern).

Everything is built from one commit on `main`, with nothing uncommitted.

As long as nobody has a PC for step 6, it needs only the Mac, and the page says so.

1. Raise the version in `Cargo.toml`, run `cargo check` so that `Cargo.lock` follows, and [merge it as a branch that GitHub has checked](../CONTRIBUTING.md#checked-by-github). Then the run on `main` must be green too.
2. Compare the sound with the last release: `scripts/same_sound.py` ([how](../CONTRIBUTING.md#build-and-check)). Every difference must be one you meant.
3. Get the tools, once: `scripts/release/tools.sh FOLDER`, about 6 GB, then `export SYNTH_TOOLS=FOLDER` in each new Terminal window. `scripts/release/licences.sh` renews `THIRD-PARTY.txt` if a library has changed.
   Commit, push.
4. **Mac:** close Logic and MainStage, then run `SIGN=must scripts/release/mac.sh BUILD`. It makes an installer for Apple silicon in `BUILD/out/arm64` and one for Intel in `BUILD/out/x86_64`. Then run `scripts/release/check-mac.sh` on each of these two folders. `SIGN=must` stops if a certificate is missing. The check needs no installation. At the end it must say
   `all passed`, and Gatekeeper's line must say `accepted`.
   **If the wait for Apple's answer breaks off:** `mac.sh` asks Apple twice, first about all plug-ins and apps in one zip, then about each `.pkg`.
   - There is no `.pkg` in `BUILD/out` yet: run `mac.sh` again. What is compiled is kept.
   - There is a `.pkg`: don't build again. Look with `xcrun notarytool history --keychain-profile vintage-synths` until it says `Accepted`. Then run `xcrun stapler staple` with the `.pkg`, and after that, in its
     folder, `shasum -a 256 NAME.pkg > NAME.pkg.sha256`: stapling changes the file. Do this for both processors.

   **Without the pedalboard:** put `BOARD=no` before `mac.sh` and `check-mac.sh`. Then it has to go from the [README](../README.md#download)'s "It installs", from the release notes (the first paragraph, "New since", its section, "The apps are in"),
   and from "Get it" in [its manual](../pedalboard/README.md), which then only tells how to build it. Choose "no" for it in Actions > Windows installer and Actions > Mac installers too.
5. **Windows:** on GitHub, Actions > Windows installer > Run workflow, and choose what to sign with: "our certificate" once there is [one](#once-a-year-the-windows-certificate), otherwise "nothing". When it is green, download `windows-installer` from the run's page.
6. **By hand,** on a Mac and a PC without the synths: install, open a project saved with the last release, play it, run the uninstaller. Follow the [Mac sheet](mac-test.md) and the [Windows sheet](windows-test.md).
   **Publish the very files you tried:** a second build of the same commit is another file. Compare their SHA-256 with the `.sha256` files.

## Publish

1. Tag the commit that was built, and push the tag: a tag made on GitHub's release form would land on the newest commit instead.
2. Write the release notes, `notes/release-X.Y.Z.md`, with the headings of [the last ones](release-0.5.0.md), which the website looks for. For the page, make each paragraph and list item one line: GitHub shows every line's end.
3. Make a draft of a GitHub release from the tag, with that text, both `.pkg` files and, if its workflow passed on the same commit, the Windows `.exe`. It is a pre-release as long as it is a beta. Say on the page that nobody has
   played the Windows one on a real PC, until somebody has. Publish it when all the files are there.
   Download each from the page without being signed in, and compare its SHA-256. Install the Mac one for your processor once more, and the Windows one if you have a PC: only a downloaded file shows the warnings a visitor sees.
4. Run `scripts/release/ids.py BUILD/out/arm64/ids.txt --keep` and commit `scripts/release/ids.txt`. From then on the Mac check fails if an ID has gone or changed, or if
   a new parameter comes before an old one in the [Audio Unit's list](packaging.md#a-parameters-place-in-the-list).
   Then run `scripts/parameters.sh NEW.txt $(ls plugins)` and `scripts/release/parameters.py NEW.txt`, and commit `scripts/release/parameters.txt` and
   `parameters-changed.txt`. From then on a plug-in's tests fail if one of its parameters has another range, other options or another default.

5. Change the version and what doesn't work in the [README](../README.md#download), and the website by [its steps for a release](website.md#a-new-release). Until then the site doesn't change.

## What the install page says about Windows

The text is in the [release notes](release-0.5.0.md#windows).

Once the files are signed, it changes: Windows then shows "Open Source Developer" and the maintainer's name. It can still warn until enough people have installed
files with that certificate.
