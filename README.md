<div align="center">

# Margin for Kindle

**Come back to a story, even when it’s been a while.**

Hold a name to remember a character. Slide across the footer to look back, then lift to return to your page. Margin 0.14 keeps both features on your Kindle.

[**Install in three steps**](INSTALL.md)　 ·　 [**Check my Kindle**](https://theknightbane.github.io/Margin-for-Kindle/#compatibility)　 ·　 [What’s new](CHANGELOG.md)　 ·　 [Reader guide](GUIDE.md)

<img src="CatchUp.png" width="31%" alt="Catch me up shows three earlier sentences, recurring names and notes">　<img src="Series.png" width="31%" alt="The Island series in volume order 1, 1.5 and 2">　<img src="Activity.png" width="31%" alt="Reading calendar with a daily goal and annual totals">

*Desktop renders with sample books and activity. Fonts and refresh behavior vary on E Ink.*

</div>

## Install

Open Margin from your Kindle Library like a book. Start with a **jailbroken Kindle and Universal Hotfix with Library script support**. KUAL is an optional alternative. Read offline without KOReader or an account.

1. [**Download Margin 0.14 for Kindle**](https://github.com/TheKnightbane/Margin-for-Kindle/raw/refs/heads/main/downloads/Margin-0.14-Kindle.zip). Connect over USB and back up your files.
2. **Unzip at the top of Kindle storage**, where you see **documents**. Merge folders. Never replace documents or extensions. Add a DRM-free EPUB to **Books**.
3. **Eject, unplug and tap Margin** in Library after indexing. If using KUAL, open **KUAL → Margin**.

**Which mode?** Choose the full reader only on Paperwhite 5 (11th generation), firmware 5.17.1.0.3, with 1236 × 1648 portrait X11. Other compatible ARMv7 X11 Kindles can try offline reading and the corner test. Other models are unconfirmed.

**Upgrading?** [Keep your data and refresh startup](MARGIN-0.14.md). If staying on 0.13, [Add just the Library shortcut](https://github.com/TheKnightbane/Margin-for-Kindle/raw/refs/heads/main/downloads/Margin-Library-Shortcut.zip) to keep your current app and boot setup. Copy **Margin.sh** into **documents**. For a full update, [follow the upgrade steps](INSTALL.md#upgrade) to keep your reading data.

[Mac and Windows instructions](INSTALL.md) · [Checksums](SHA256SUMS) · [Troubleshooting](INSTALL.md#if-something-goes-wrong)

## What’s new in 0.14

[Upgrade and first steps](MARGIN-0.14.md) · [Calibre setup](CALIBRE.md)

<img src="StoryMemory.png" width="31%" alt="A character card with a linked name">　<img src="MarginPeek.png" width="31%" alt="Temporary look back at the previous page">　<img src="Panel4.png" width="31%" alt="Six reading profiles and a text preview">

| Try this | Where to find it |
| --- | --- |
| Remember a character | Hold a name → **Story Memory**. Look through recorded passages, link a nickname and review your notes. A mention together is a clue. It does not establish a relationship. |
| Glance back | Hold the footer and slide through **Peek**. Release to return to the page. |
| Find the next book | Open **Library → ••• → Discover & organize** for suggestions, history, collections and bulk changes. |
| Send a book from your phone | Open **Settings → More → Tools & backup → Phone transfer** on trusted private Wi-Fi. Use the same menu to back up or import matching KOReader highlights. |
| Style your page | Choose from six profiles. Try inline artwork, emphasis and decorative initials. |
| Keep novellas in order | **Library → Series** reads supported EPUB metadata. Assign 1, 1.5, 2 or your own sequence. **Settings → Check books** flags possible duplicates and gaps without changing your files. |
| Make reading comfortable | Save a type profile and set tap zones, swipe direction and the title shortcut in **Settings → More → Touch controls**. The full build offers edge slides for light and warmth on supported hardware. |
| See how much time is left | The footer estimates section and book time as it learns your pace. **Settings → More → Activity & goals** shows your calendar, streak and annual totals. |
| Keep notes with the book | Use **Companion** for characters, places, relationships, highlights, illustrations and offline dictionary lookups. Bring your own dictionaries. |

<img src="Page.png" width="31%" alt="A page of text with time remaining">　<img src="Companion.png" width="31%" alt="The reading companion menu">　<img src="Touch.png" width="31%" alt="Custom page-turn shortcuts">

## Start on boot

On the full PW5 build, try a book and exit first. Then use **Settings → Startup → Enable**. Kindle firmware starts first, then Margin opens. **Settings → More → Open last book** controls whether you return to your page or Home. Tap the upper left to close the book.

Startup briefly makes the system partition writable and adds a job at **/etc/upstart/margin.conf**. Disable it before upgrading. Use **Refresh** after an upgrade if you left the marker enabled. For USB recovery, remove **extensions/margin/start-on-boot**, eject and restart. See [recovery and removal](INSTALL.md#if-something-goes-wrong).

The full preview supports rotating selected quotes and custom artwork during sleep. Kindle firmware may draw over them. The offline test leaves startup, sleep, hardware lighting, accounts, updates and wireless features off.

## Calibre over Wi-Fi

Open **Home → Calibre → Server & login**. Find your server or enter its private address, choose a library and get an EPUB or a series. Optional Digest sign-in lasts for the session. Reading percentages can be shared manually with a custom column. Use a trusted private network because transfers use unencrypted HTTP. [Full instructions](CALIBRE.md).

## Download directly from Z-Library

1. On your Kindle, open **Margin → Home → Z-Library → Sign in** and use your own account. Choose **Stay signed in after restart** before signing in if you want to keep the session.
2. Search by title or author. Tap a title or cover to preview available artwork. Tap **Get** or **Get EPUB** for a book you’re authorized to download. Only approve a file host you recognize and trust.
3. When you see **Saved**, open **Home → Library → Downloads**. Your EPUB is ready to read offline. Direct downloads require no computer, USB cable or companion app.

This unofficial integration depends on service availability. Read [account privacy](#account-privacy) before enabling persistent sign-in. Prefer your own Calibre library? [Connect over Wi-Fi](CALIBRE.md).

## Account privacy

Z-Library is an optional, unofficial integration. Only access books you have permission to download. Internet access may expose a jailbroken Kindle to firmware updates. Preview hosts receive your IP and image request without account cookies. Check unfamiliar download hosts before approving a transfer.

Sign-in lasts while Margin runs. **Stay signed in after restart** is off by default. Enabling it saves an unencrypted session ID and key in root-only storage on the Kindle. Margin does not save the password. Anyone using the unlocked device could use the session. Sign out before lending or uninstalling. Server restrictions and expiry can interrupt access. Live preview availability and persistence across a device reboot remain unverified.

## Performance and source

Margin caches nearby pages and artwork, and counts words during layout. A desktop benchmark measured a median of 199 µs to draw a sample reading page in memory. This excludes input, saves, section layout and E Ink refresh. We haven’t measured Kindle page-turn speed against other readers. [Test details](PERFORMANCE.txt)

[Browse the Rust code](source/src) · [Check display support](PORTING.md) · [Report a problem](https://github.com/TheKnightbane/Margin-for-Kindle/issues) · [GPL-3.0-or-later](LICENSE)

The Kindle ZIP includes the reader source in **extensions/margin/source.zip**. Updates are optional and manual. Download the version you want from GitHub and [upgrade over USB](INSTALL.md#upgrade). Margin makes no background update requests.

Margin grew from [purry03’s Lean Launcher](https://github.com/purry03/Kindle-Customization-Toolkit). AI assisted development and the Citadel illustration. This independent community project is unaffiliated with Amazon, Calibre or Z-Library.

## Will Margin run on my Kindle?

The full package targets the Paperwhite 5 configuration above. For a different model, [read how the offline test checks the display](PORTING.md). Matching a screen size alone cannot establish support. Please keep serial numbers and account details out of public reports.
