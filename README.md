<div align="center">

# Margin for Kindle

[**Check my Kindle →**](https://theknightbane.github.io/Margin-for-Kindle/#compatibility)　 ·　 [Model support table](#will-margin-run-on-my-kindle)　 ·　 [Build for another Kindle](PORTING.md)


**A faster, simpler way back to your book on Kindle Paperwhite 5.**

Tap **Resume** once to continue reading. Connect **your own Z-Library account** to [download EPUBs directly to your Kindle](#download-directly-from-z-library) over Wi-Fi.

[![Preview 0.9](https://img.shields.io/badge/preview-0.9-225544?style=flat-square)](https://theknightbane.github.io/Margin-for-Kindle/) ![Platform](https://img.shields.io/badge/Paperwhite_5-ARMv7-333333?style=flat-square) ![License](https://img.shields.io/badge/license-GPL_3.0_or_later-555555?style=flat-square)

[**Download 0.9 for PW5 ↓**](https://github.com/TheKnightbane/Margin-for-Kindle/releases/download/v0.9.0-preview/Margin-0.9-PW5.zip)　 ·　 [**Explore Margin**](https://theknightbane.github.io/Margin-for-Kindle/)　 ·　 [Installation](#install)　 ·　 [Release notes](CHANGELOG.md)

<img src="Home.png" width="31%" alt="Home with the current book and Resume button">　<img src="Library.png" width="31%" alt="Library grid with reading progress and shelf filters">　<img src="Panel0.png" width="31%" alt="Type controls with a live sample">

*Home, Library and the reading panel rendered with sample books.*

</div>

> [!IMPORTANT]
> Requires an **already jailbroken Paperwhite 5** with KUAL, X11 and a 1236 × 1648 portrait display. Developed on firmware 5.17.1.0.3. Other configurations are unverified. Margin runs on Kindle firmware. KOReader is optional.

## Try one chapter

[**Explore the interactive screens**](https://theknightbane.github.io/Margin-for-Kindle/) or try a familiar book on your [compatible Kindle](#will-margin-run-on-my-kindle). You can read offline without an account and keep your usual Kindle startup.

1. [Install Margin](#install), open **KUAL → Margin** and choose a DRM-free EPUB in **Library → Read now**.
2. Tap the middle of the page. Try **Relaxed** for more space or **Compact** for fewer page turns.
3. Turn a page, tap the upper left to go Home, then tap **Resume**. You’re back where you left off.
4. Exit from **Settings** to return to Kindle Home. Automatic startup is optional.

## Download directly from Z-Library

1. On your Kindle, open **Margin → Home → Z-Library → Sign in** and use your own account. Choose **Stay signed in after restart** before signing in if you want to keep the session.
2. Search by title or author. Tap a title or cover to preview available artwork. Tap **Get** or **Get EPUB** for a book you’re authorized to download. Only approve a file host you recognize and trust.
3. When you see **Saved**, open **Home → Library → Downloads**. Your EPUB is ready to read offline. Direct downloads require no computer, USB cable or companion app.

This unofficial integration depends on service availability. Read [account privacy](#account-privacy) before enabling persistent sign-in. Prefer your own Calibre library? [Connect over Wi-Fi](CALIBRE.md).

## What makes Margin quicker to use?

- **One tap to resume.** Your shelf and EPUB reader share one app. You can also [open Margin automatically](#start-on-boot) after Kindle startup.
- **Less work on Home.** Margin caches cover thumbnails and the background, then redraws changed regions where possible. In a Mac benchmark, the cached background step took **95% less time**. [See what was measured](#performance-and-source).

## Already jailbroken and using a different Kindle?

You can build a **Margin Test** extension for some ARMv7 Kindles with X11. It scales the screen and taps to your resolution and launches manually from KUAL. This is an experimental display test. The regular PW5 installer still supports only the tested configuration.

1. Open **KUAL → KTerm** on the Kindle. Run `uname -m` and `fbset` separately.
2. Look for `armv7l`. Read the first two numbers on the `geometry` line. Confirm the portrait size and X11 requirements in the guide.
3. On your computer, use [the step-by-step build guide](PORTING.md) and [port.py](port.py) to generate your own folder. Copy only `margin-test` to `extensions`, eject and choose **KUAL → Margin Test**.

**[Build and test on my Kindle →](PORTING.md)** · [Request support for another device](https://github.com/TheKnightbane/Margin-for-Kindle/issues/new?title=Device%20support%20request)

## Inside 0.9

| Feature | What you can do |
| --- | --- |
| **Library** | Switch between covers and a list. Search titles or authors within All, Downloads, Reading, Favorites, Up next, Finished or Unread. Sort by newest, title, author, recent reading or progress. |
| **Artwork** | See embedded JPEG and PNG covers from compatible EPUBs. Margin caches thumbnails and supplies a landscape fallback when needed. |
| **Reading** | Resume in one tap. Choose Compact, Default or Relaxed, then adjust type, spacing, margins, alignment and day or night colors. Switch the advance side, hide the footer or try a two-step Sweep. |
| **Navigation** | Use Places to jump between sections and bookmarks, tap the footer to Go to a location, or return after a jump. Try the gestures in Quick tour. |
| **Calibre** | Browse your local Content server, save EPUBs over Wi-Fi and read offline. [Set up Calibre](CALIBRE.md) |
| **Z-Library** | Search by title or author, filter by language, enlarge available covers and browse personal lists. Optional persistent sign-in. [Account and network details](#account-privacy) |
| **Personalization** | Set separate Home and reading colors, adjust supported light and warmth controls, view reading insights and try The Citadel sleep artwork. Kindle may redraw the lock screen. |

## Install

1. Back up the Kindle. **Upgrading?** Disable Start on boot, exit Margin and back up the entire existing `extensions/margin` folder first.
2. [Download the PW5 package](https://github.com/TheKnightbane/Margin-for-Kindle/releases/download/v0.9.0-preview/Margin-0.9-PW5.zip), verify [SHA256SUMS](SHA256SUMS) and extract it on your computer.
3. Copy **margin** into **extensions**. Check for `extensions/margin/start.sh`. Restore your backed-up preferences.json, catalog.json, address.txt and covers if upgrading. The optional [Companion](COMPANION.md) stays on the Mac.
4. Place unencrypted UTF-8 EPUBs in **Books** or **documents**. Eject safely, open **KUAL → Margin** and try Quick tour. Refresh books in Settings if needed.

Text-focused novels work best. PDF, DRM, inline illustrations and complex layouts are unsupported. Progress is estimated by section.

## Start on boot

<img src="Settings.png" width="24%" align="right" alt="Settings and optional startup">

After testing a book, choose **Settings → Start on boot → Enable** and restart normally. Amazon firmware starts first. Margin opens automatically when the framework is ready. Exit to return to Kindle Home.

This experimental option briefly makes the system partition writable and installs `/etc/upstart/margin.conf`. Disable before upgrading and re-enable after testing the new version to register its checksum.

**USB recovery** — Delete only `extensions/margin/start-on-boot`, eject and restart. Disable startup in Margin before removing the app.

<br clear="right">

## Calibre over Wi-Fi

Start **Connect/share → Start Content server** on a trusted private network. In **Home → Calibre → Address**, enter the private IPv4 address and port shown in Calibre. Tap **Connect → Get**. After **Saved**, open **Library → Downloads**. Books stay in `Books/Margin`.

Transfers are one-way, up to 128 MiB per book. Reading progress stays local. Only the default library over unauthenticated private HTTP is supported. Keep protected servers protected and use USB instead. [Full instructions](CALIBRE.md)

## Account privacy

Z-Library is an optional, unofficial integration. Only access books you have permission to download. Internet access may expose a jailbroken Kindle to firmware updates. Preview hosts receive your IP and image request without account cookies. Check unfamiliar download hosts before approving a transfer.

Sign-in lasts while Margin runs. **Stay signed in after restart** is off by default. Enabling it saves an unencrypted session ID and key in root-only storage on the Kindle. Margin does not save the password. Anyone using the unlocked device could use the session. Sign out before lending or uninstalling. Server restrictions and expiry can interrupt access. Live preview availability and persistence across a device reboot remain unverified.

## Performance and source

Margin caches the Home background and thumbnails, delays full scans and updates changed screen regions where possible. An earlier Mac benchmark measured 33.5 µs for copying the cached background versus 702.2 µs for rebuilding and copying it (median of 31 pairs). This measures one operation only. Kindle boot and page-turn speed have not been benchmarked.

The download includes Rust source, locked dependencies and build instructions under `margin/source` and `margin/README.md`. [User guide](GUIDE.md) · [License](LICENSE) · [Report a problem](https://github.com/TheKnightbane/Margin-for-Kindle/issues)

Derived from [purry03’s Lean Launcher](https://github.com/purry03/Kindle-Customization-Toolkit). GPL-3.0-or-later. The Citadel is AI-generated. Independent community software, unaffiliated with Amazon, Calibre or Z-Library.


## Will Margin run on my Kindle?

[**Check your model, setup and firmware**](https://theknightbane.github.io/Margin-for-Kindle/#compatibility) · [All available builds](https://github.com/TheKnightbane/Margin-for-Kindle/releases)

Open **Settings → Device Options → Device Info** and note the model and firmware version. If you only see a nickname, check the device entry under **Devices** in your Amazon account. Match the product line **and** generation. The regular Kindle and Paperwhite can both say “11th generation.”

| Your Kindle | Margin 0.9 status | What to do |
| --- | --- | --- |
| Paperwhite 5 (11th generation), firmware 5.17.1.0.3, jailbroken with KUAL and X11 | Tested configuration | [Back up and install](#install). Launch from KUAL before enabling automatic startup. |
| Paperwhite 5 on another firmware or an unconfirmed edition such as Signature | Unverified | Wait for confirmation of your exact setup. |
| Earlier or later Paperwhite, Basic, Oasis, Scribe, Colorsoft or any other Kindle | No verified 0.9 build | Skip the PW5 ZIP. Look for a release that explicitly names your model. |
| Any model without a jailbreak, KUAL or X11 | Missing prerequisites | The ZIP does not install these components. |

<details>
<summary>Technical checks and how to request another model</summary>

The executable targets ARMv7 Linux. It checks the X11 screen for **1236 × 1648 portrait** and accepts **8 or 32 bits per pixel**. A different size or pixel format stops launch. Matching numbers alone do not establish support.

If you already have a Kindle terminal, these optional read-only commands report the architecture and framebuffer geometry.

```sh
uname -m
fbset
```

The development unit reports `armv7l` and `geometry 1236 1648 1248 3296 8`. The first two numbers are visible pixels. The next two describe the virtual buffer. This does not verify X11 or safe startup.

[Request model support](https://github.com/TheKnightbane/Margin-for-Kindle/issues/new?title=Device%20support%20request). Include the model, generation, firmware and optional architecture and geometry. **Never post your serial number, account details or a full Device Info screenshot.**

</details>
