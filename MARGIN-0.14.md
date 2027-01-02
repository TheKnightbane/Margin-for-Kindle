# Margin 0.14 · Kindle preview

**Try this first.** Read a few pages, then hold the bottom of the screen. Slide between the tabs to look back. Lift your finger to return to the same line.

## Upgrading from 0.13 or 0.13.1

1. If your Kindle is connected, eject it and unplug. Open Margin. If **Settings → Startup** is on, disable it. Choose **Exit Margin**.
2. Reconnect by USB. Copy the complete **extensions/margin** folder and your books to a private backup on your computer. Keep this copy until you have tested startup and resume.
3. Unzip **Margin-0.14-Kindle.zip** on your computer. Open **extensions/margin** inside it. Copy only **margin**, **start.sh**, **menu.json**, **config.xml**, **LICENSE**, **Guide.md** and **source.zip** into the existing folder of the same name on the Kindle. Replace those files individually. Leave your landscape.png, personal folders and JSON files in place.
4. Copy **documents/Margin.sh** into the Kindle’s **documents** folder. Safely eject and unplug. Tap **Margin** in Library or launch it through KUAL.
5. Verify **Settings → More → About Margin** shows 0.14. Check your last book, a bookmark, sleep and wake. Exit and reopen once. Turn **Startup** back on if you use it. If already configured, use **Refresh** to register the new binary.

To roll back, disable Startup, exit Margin and restore your private copy of the earlier folder. Changes made since that backup will be lost. Keep another copy of the newer folder first.

## First installation

Start with an already jailbroken Kindle. The full reader targets a **Paperwhite 5, 11th generation, firmware 5.17.1.0.3**. The Library shortcut requires a Universal Hotfix that supports Library scripts. KUAL is an alternative.

1. Extract the ZIP on your computer. Connect the Kindle over USB.
2. Copy **documents/Margin.sh** to **documents**. Copy the **margin** folder inside **extensions** into the Kindle’s **extensions** folder. Create that folder if missing. Keep existing folders and their contents. Add a DRM-free text EPUB under **Books** or **documents**.
3. Eject and unplug. Tap **Library → Margin** or **KUAL → Margin**. Follow the touch check and tour. Other models should use **Other or unsure** if offered. Compatible ARMv7 X11 devices can try offline reading. Passing a screen check does not establish support for boot, Wi-Fi or sleep control.

Startup is optional. It launches Margin after the Kindle firmware starts. Updates remain manual.

## Reading

| Try this | What happens |
| --- | --- |
| Hold a name → Story Memory | See earlier mentions, connect a nickname or open your notes. **Seen together** lists words that appear together, so confirm the connections yourself. |
| Hold the footer → slide → release | Peek at earlier text, characters, highlights or the latest available inline illustration in this section. Lift to return. |
| Settings → Profiles | Try Everyday, Bedtime, Comfort, Focus, Paperback or Study. **Save here** replaces that profile with your current style. |
| Settings → More → Tools & backup → Reading options | Change chapter initials and inline pictures. Set optional Bedtime warmth and a reminder on your next interaction after the timer expires. |
| Library → ••• → Discover & organize | Find the next book in a series, pick an unread book, browse history or assign several books to a collection. |
| Tap the upper left | Close your book. **Settings → Exit Margin** returns to the Kindle. |

Story Memory works offline from passages displayed in this version. It cannot reconstruct old reading history. It may miss names, and your own notes or series order can reveal later details. A passage displayed briefly counts as seen. Some EPUB styling, illustrations and footnote links may be omitted.

## Move books without a cable

**Phone.** Use a private Wi-Fi network you trust. Open **Settings → More → Tools & backup → Phone transfer**. Scan the QR code or type the displayed address and code in a browser on the same network. Send an EPUB, choose a cover, edit series or collections, or download a backup. Use USB above 32 MiB. Tap **Stop transfer** when finished. The page stops accepting new connections after ten minutes.

**Calibre.** Start **Connect/share → Start Content server** on your computer. In **Home → Calibre → Server & login**, choose **Find servers** or **Enter address**. Confirm the private IPv4 address and port on your computer before signing in. Digest credentials last for this session. Select a library, then browse by author, series or tag. Tap a book to download it. Open the saved title in Calibre again to refresh its details or compare progress.

**Progress is optional.** Create a decimal column in Calibre with the lookup name **margin_progress**. Choose **Reading progress** on a saved Calibre title. Confirm which percentage to replace. Sending requires a signed-in account with write permission. Using a percentage on the Kindle estimates a location. It cannot reproduce a specific line or sync annotations.

**Privacy.** These two local transfers use unencrypted HTTP. Anyone who can intercept traffic can read it. Keep the pairing code private, use a trusted isolated network and stop both services when finished. Use USB if in doubt.

## Protect your library

Open **Settings → More → Tools & backup**.

- **Back up now** saves reader settings, positions and the journal to **extensions/margin/margin-backup.json**. Copy it somewhere private. Back up EPUBs, artwork, dictionaries and fonts separately.
- **Restore backup** replaces reader and journal data. It first saves **before-restore.json**. Use only your own trusted backups. These files contain plain text.
- **Import from KOReader** looks for a matching **book.sdr/metadata.epub.lua** beside each EPUB. It estimates missing positions and copies uniquely matched literal highlights. It skips uncertain matches and leaves the originals in place.
- **Device check** shows display information and lets you repeat the touch test.

Open and close a book in 0.14 before moving it. Margin can reconnect a saved position when the original path disappears and exactly one unchanged EPUB matches. Keep a backup for edited or duplicate copies.
