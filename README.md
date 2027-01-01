# KeyXtend

**KeyXtend is a keyboard and a mouse in one, on your screen, all with one click.**

[![Play the film: KeyXtend, the keyboard, extended with the mouse. The whole keyboard in its brown look, with a play sign on it.](docs/pictures/film.jpg)](https://sami-rajichi.github.io/KeyXtend/film.mp4)

**[Watch the film](https://sami-rajichi.github.io/KeyXtend/film.mp4)** (3 minutes, with sound) · **[Open the guidebook](https://sami-rajichi.github.io/KeyXtend/)** · **[Download](https://github.com/sami-rajichi/KeyXtend/releases)**

Not everyone can use both hands. Or a right button. Or a wheel. So this keyboard was made, out of a need and with love.

It stays on your screen, above the program you write in. You point at a key and click the left button: you need no other one. The letters go into your program, and the keys at the side do what a mouse does with its other button and its wheel.

It is free, for Windows 11 and Linux. And if you can use both hands but like to keep one on the mouse, it is for you too.

## What you can do with it

- **Write** in English, French and Arabic. KeyXtend suggests words while you type, so you need fewer clicks. Its own words follow the language you write in.
- **Right-click, drag and scroll** with the left button alone. Hold the button still for a moment to right-click. To drag, one click picks a thing up and the next one drops it.
- **Copy, paste, undo and more:** click Shortcuts once, then each of them takes one click.
- **Dictate.** Your own computer turns your voice into text, once you have downloaded a voice model. An online service does it only if you choose one and give your own key.
- **Paste again** what you copied days ago: texts, pictures and files.
- **Fill in** logins, addresses and other things you write often.
- **Use small keys beside a text you select** to copy, cut, paste or translate it.
- **Take a picture of your screen** and draw on it. On Windows, record a video too.
- **Make it yours:** three looks, light or dark, in the size you like. When it is in the way, one click shrinks it to a small bubble.

## The guidebook

[The guidebook](https://sami-rajichi.github.io/KeyXtend/) is the official documentation. It is a book that you open in your browser, in English, French and Arabic. It starts at the very beginning and shows every task step by step, with pictures of the real keyboard. Its Search key finds any word in it.

Would you like to know more about each part, the settings file, or where your things are kept? Read [KeyXtend in detail](docs/details.md).

## Get it

Please take KeyXtend only from [its website](https://sami-rajichi.github.io/KeyXtend/) or [its Releases page](https://github.com/sami-rajichi/KeyXtend/releases). A copy from anywhere else is not from us.

- **Windows 11:** `KeyXtend-Setup-….exe` installs it, and Windows asks for an administrator's permission. Where you may not install, unpack `KeyXtend-…-portable.zip` and open the program in it.
- **Ubuntu 22.04, Debian 12, or newer:** the `.deb` file.
- **Most other Linux systems since 2022:** one command, which you copy from the website. On Linux too, KeyXtend needs an Intel or AMD processor. [Which Linux exactly?](docs/systems.md#which-linux-it-runs-on)
- **Coming soon: winget.** Until then, use the installer.

**You may see a warning.** KeyXtend is new and has no paid signature, so your browser and Windows may warn you about the file. If it came from one of the two pages above, tell the browser to keep it. When Windows shows its blue window, click "More info", then "Run anyway". The text on the Releases page shows how to check the file first.

## What it cannot do yet

No program is perfect. Please know this before you install it:

- **Linux:** there is no video recording. On Ubuntu's usual desktop (GNOME with Wayland) there are no pictures of the screen either. Right-clicking and dragging with KeyXtend need a mouse; a touchpad alone is not enough. It was tried by hand on Ubuntu alone, in virtual computers.
- **Mac:** there is no version yet.
- **Windows:** nobody has tried it on Windows 10, and it does not install on computers with an ARM processor. Where Smart App Control is on, Windows may block it, and lets you make no exception.
- **The Start menu and programs run as administrator:** KeyXtend stays above the Start menu, and types into such programs, only with "full powers". The installer asks whether you want them. A yes adds a certificate to your PC's trusted list, and removing KeyXtend takes it away ([SECURITY.md](SECURITY.md)). The portable folder has no full powers.
- **The sign-in screen,** and the dark screen where Windows asks for your permission: you cannot use it there. Windows has a keyboard of its own for signing in.
- **Other languages:** the keyboard languages of your system show up too, but only English, French and Arabic were tried by hand. Chinese, Japanese and Korean cannot be written with it.

[What is different on each system](docs/systems.md) tells the rest.

## What leaves your PC

Nothing, until you say yes or click. There is no account, and nobody counts what you do.

If you want it to, KeyXtend looks for new versions, downloads a voice model, or opens Google's site with a text you translate. It sends your voice only if you switch an online service on. [SECURITY.md](SECURITY.md#what-leaves-your-pc) has the whole list, and the [privacy policy](PRIVACY.md) says on one page what is kept, for how long, and how to delete it.

What you copy and what you save to fill in is stored encrypted, and opens with your own account. Whoever uses your computer while you are signed in can use it too. [This part](SECURITY.md#what-we-promise) says when that protects less.

## Take part

- **Do you like it? Give it a star,** at the top of this page. It helps other people find it.
- **Does something not work, or sound wrong in your language?** [Tell us](https://github.com/sami-rajichi/KeyXtend/issues/new/choose). A short form asks what happened; you need a free GitHub account.
- **Do you miss something?** [Tell us](https://github.com/sami-rajichi/KeyXtend/issues) that too.
- **Did you try it on a system that is not named here?** Say how it went, good or bad.
- **Do you write code?** We cannot take code from others yet, and [this page](CONTRIBUTING.md) says why. Your tests and ideas are just as welcome.
- **Did you find a security problem?** Please tell us [privately](SECURITY.md#reporting-a-vulnerability).

## The licence in plain words

- **The program is free.** Use it at home, at school or at work, on as many computers as you like, and give others the file just as you got it. Nobody may sell it or charge for it. [The user agreement](packaging/agreement/en.md) says it in full.
- **Everyone may read the code** and see what it does. It is not open source: to build, use, change or share the code, you need permission ([LICENSE](LICENSE)).

## For the curious

[How it is built](ARCHITECTURE.md) · [why it is built so](docs/adr/README.md) · [what changed](CHANGELOG.md) · [what may come later](docs/FEATURES.md) · [how we treat each other](CODE_OF_CONDUCT.md)

---

Made by [Sami Rajichi](https://github.com/sami-rajichi) with love, some fun and a lot of ambition, on top of [the work of many others](THIRD_PARTY.md). Thank you to all of them.
