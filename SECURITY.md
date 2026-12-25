# Security policy

KeyXtend types and clicks in other programs. On Windows, a copy with full powers runs with **uiAccess**, so it can do that in programs run as administrator too. For this the installer makes a certificate on your PC and adds it to the PC's trusted list. The certificate's key is destroyed right after the signature, and removing KeyXtend takes the certificate away.

We treat security bugs as the highest priority.

## Reporting a vulnerability
- Please **do not open a public issue**. Use GitHub's private vulnerability reporting (Security tab → "Report a vulnerability").
- We aim to reply within 7 days and to fix confirmed issues before disclosing them publicly. We credit reporters who want credit.

## Scope
**In scope:**
- the `keyxtend` app and `keyxtend-worker`;
- the IPC between them;
- the Windows installer with its helper `keyxtend-setup`, the Linux package, and the one command for Linux;
- stored data (clipboard history, Quick-fill, learned words and emails, dictations, the keys of cloud services);
- the release pipeline.

**Out of scope:**
- issues that need an attacker who already runs code as the same user with the same rights (unless our app turns that into more rights);
- third-party cloud speech services that the user chose to enable.

## What we promise
- No telemetry. Nothing leaves your PC without your yes or your click, and the list below is the whole of it.
- The clipboard history, Quick-fill, learned words and emails, dictations and the keys of cloud services are encrypted at rest, with a key protected by your OS account. So the files normally open only in your own account on this PC. This is where it protects less:
  - Whoever uses your signed-in PC can use them too, as Quick-fill and the clipboard history ask for no password. A program that runs in your account can also ask your system for the key.
  - On Windows the key is only as safe as your account. If the account has no password, whoever can read the disk can read the data, unless the disk itself is encrypted.
  - On Linux that key is kept in the system's key store, the login keyring. While the keyring is missing or locked, as it often is on a PC that signs in by itself, a key file that only your account can read stands in, in KeyXtend's data folder. So whoever can read the disk, or a copy of that whole folder, can read the data.
  - Data first sealed with that file's key stays so after the keyring unlocks. Data sealed with the keyring's key waits until it unlocks.
  - Plain files, not encrypted, are the settings, the small log, which never holds what you type, copy or say, and the snips you save. On Linux with Wayland there is one more: the pass by which your desktop lets KeyXtend type without asking again. Only your account can read it, and each works once.
  - A screen recording is a plain file too. One you copied but did not save stays in KeyXtend's Snips folder for the days that Settings' Keep copied videos for says. One you neither copied nor saved is deleted.
- A crash can leave a file on the disk with a program's memory in it. KeyXtend keeps its own memory, and so what you typed, out of such files.
  - On Linux almost nothing of it is in there: only the few bytes that the processor held at that moment.
  - On Windows a few kinds of sudden crash can still leave a small part there. A PC whose administrator switched on full crash dumps may keep all of it.
- Releases come with SHA-256 checksums, an SBOM and GitHub build attestations (`gh attestation verify`).

## What leaves your PC
Only the separate program `keyxtend-worker` reaches the network, always over HTTPS; the keyboard itself has no network code. Each of its requests names the program, "KeyXtend", and as with any website the other side sees your IP address. What goes out another way, by your browser, by Windows or by a cloud's own program, is in the list too.

- **New versions:** one small file is read from KeyXtend's page on GitHub, and nothing about you or your PC is sent.
  - *When:* only after your yes to the first start's question, or with the switch Look for new versions on: at once, then once a week. A look that could not read the file is tried again the next day or later, and at each start of KeyXtend. Look now reads it once at each click, also without that yes.
  - It only tells you that a newer version is out. It downloads and installs nothing.
- **Voice models:** the model file you chose is read from Hugging Face, which sees which file it is.
  - *When:* only after your click on Download, or on Resume after a pause.
- **Cloud voice typing:** the sound of your speech goes to the service you chose or, with Custom, to the address you typed. With it go your key for it, the language, the model's name and, where the service offers it, your wish that nothing is kept. What a service in KeyXtend's list does with it is on its card, which you read before you switch it on.
  - *When:* all of it is off at first. A dictation, Compare and Test each need Use cloud services on, that service's card confirmed and your key given.
  - A dictation is sent only in a language for which you chose one of the service's models. The sound goes when the dictation ends: at your click, after the longest time (10 minutes at first), or after a silence if you chose that. Nothing goes while you speak. A request that fails may be sent again by itself.
  - A dictation you cancel while you speak is not sent, unless you then click Transcribe anyway. Try again sends the same recording again.
  - Speech for a box that KeyXtend knows is a password box is never sent; only a model on your PC may write it. The same holds when the system gives no answer about the box in front.
  - An app has to tell that a box is one. A terminal, a remote desktop, a virtual PC, a game and some other apps do not, and on a Linux without its accessibility service no app can. So do not dictate a password there while a cloud service is chosen for the language.
  - Compare sends its recording to each cloud model you ticked, when the recording ends and after a warning that names the services. No model has to be chosen for a language.
  - Test on the key page sends the key and no sound.
- **Translate:** the text you selected, at most 1,000 characters at first, and the language you want go to the translate site, Google Translate, inside an address that your own browser opens.
  - *When:* at your click on Translate. The first one asks before anything is read or sent; after that yes, each click sends without asking.
- **Web pages:** the website, the download page, the page for problems, the maker's page and a cloud service's own pages open in your browser, only at your click. Their addresses are fixed and hold nothing about you.
- **A snip you copy:** Copy puts the picture on the clipboard, as any app's copy does. If Windows' own clipboard sync is on, Windows sends the picture to your other devices.
  - Every other text or picture that KeyXtend itself puts on the clipboard is marked so that Windows does not sync it. KeyXtend's Copy key asks the app in front to copy, and that copy is the app's own.
  - One exception: text you copy yourself out of the box in KeyXtend's Settings where you type an email ending is not marked.
  - A program that shares the clipboard with another computer or a phone, such as a remote desktop, can get all that is there.
- **Your backup and the snips you save:** both are written only to the places you pick, the backup locked with a password only you know. KeyXtend uploads neither; when a place is a network or cloud folder, your system or that cloud's own program does.
  - *When:* the backup as soon as you pick a place, then by itself after each change in Quick-fill, and once a place that was away is back. A snip only when you save it.
  - A portable copy keeps all its data beside the program. If you put it in a cloud folder, that cloud's own program uploads that data too.

The details are in the security notes of the [worker](docs/security/keyxtend-worker.md), the [new-version look](docs/security/kx-mod-news.md), [voice typing](docs/security/kx-mod-voice.md) and [Translate](docs/security/kx-mod-selection.md).
