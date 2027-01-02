# Margin · 0.14 preview

[Install in three steps](INSTALL.md) · [Other models and the offline test](PORTING.md)

Choose **Kindle Library → Margin** using a compatible Universal Hotfix, or **KUAL → Margin**. Confirm the full reader only on Paperwhite 5 with firmware 5.17.1.0.3. Other supported screens can try offline mode. Practice with the sample pages or skip the tour. Replay from Home or Settings → Quick tour.

## Optional startup on the full PW5 reader

Choose Settings → Startup → Enable. This experimental feature installs /etc/upstart/margin.conf and briefly remounts the system partition writable. Restart normally after success. The Kindle firmware still boots first. Margin launches once after framework_ready. Exit Margin returns to Kindle. If the first screen fails to load, the boot-pending marker blocks another automatic attempt. Open through Library or KUAL and choose Settings → Startup → Refresh to retry. Disable before installing another version because the startup job checks the app checksum.

For USB recovery, delete start-on-boot from extensions/margin in Finder, eject and restart. The startup job will skip Margin. Use Settings → Startup → Disable to remove the job before uninstalling.

## Reading in 0.14

[Start with Story Memory, Peek, phone transfer, backup and migration](MARGIN-0.14.md).

* **Resume** opens the last unfinished EPUB at its saved position, after the first-run tour. If that book is gone or a launch was interrupted, Home remains available. Tap the top left of a page to return. Change **Settings → More → Open last book** to start on Home. Opening a book and starting Margin when Kindle boots are separate choices.
* **Companion → Story Memory** shows repeated names and places. Tap one for its first and recent passages and matching notes, including relationships you entered. You can also hold a word and choose **Recall mentions**. Names are suggestions based on capitalization. Results can include ordinary words and miss aliases. No network service or language model is used.
* **Companion → Catch me up** shows excerpts before the current page and links to earlier notes. It opens automatically when you return after at least 72 hours, starting with visits recorded by 0.13. Disable the automatic view in **Settings → More**. New recaps use displayed passages recorded since 0.14. Notes and briefly displayed pages can reveal details. Earlier volumes depend on your series numbering. Very large or unreadable sections can give partial results. Searching earlier sections happens on demand.
* **Time left** in the footer estimates the current section from its remaining words, then approximates later sections from EPUB file sizes. Pictures, short sections and heavy markup can skew the book estimate. Pace starts at 210 words per minute and adapts to forward turns. Focus mode hides the footer.
* **Settings → More → Touch controls** changes the center zone, swipe direction, advancing side and top-center shortcut. The optional edge slides adjust brightness or warmth when the device supports it. Slide up or down and release. Both start off. The top left still closes the book.
* **Settings → Insights → Activity & goals** opens your calendar, daily goal, streak, yearly reading time and turn count. Tap a date for details, or pace to reset its estimate. Activity counts page intervals between 3 and 180 seconds, so it is approximate. Earlier releases didn't log activity. Data is stored in preferences.json.
* **Settings → Check books** looks for matching titles and authors and gaps in whole-number series positions up to the last known volume. Fractions are allowed. Check the editions and metadata before acting. No books are moved or removed. **Settings → More → Refresh library** reloads the shelf.

## Manual updates

Check the installed version in **Settings → More → About Margin**. When you want a new version, download it from [GitHub](https://github.com/TheKnightbane/Margin-for-Kindle) and [upgrade over USB](INSTALL.md#upgrade). The app does not poll for releases. Adding only the Library shortcut leaves startup unchanged.

## Library and reading tools

### Set up your shelf

Go to **Library → Series**. The first visit inspects your local EPUBs for Calibre series tags and EPUB 3 series collections. Larger libraries can take a while on the first pass. Margin caches the results and checks for changed files. There is no online metadata lookup.

Choose **+ Add**, select a book and enter or select the series. Give it a number such as 1, 1.5 or 2.25. Pick a series and tap **+ Add** there to add another volume. To correct a number, open a title in Library and use **Book tools → Series & reading order**, then select the series and enter the new number. Manual choices take priority over imported tags. Keep series names distinct and assign different numbers for an unambiguous reading order. The EPUB itself is unchanged.

Advance beyond the last readable page to see the next available numbered volume on your device. **Review earlier notes** shows the entries from earlier volumes. You can also reach **Previously read** in Book tools or Companion at any time. Missing volumes are skipped.

### Remember people and places

Tap the center of a page and choose **Companion**. Use **+ New** for a character, place, relationship or note. Open an entry to add a photo or update your notes. A later update creates a new entry at your current place. The journal shows earlier numbered volumes in the series plus entries up to the current page. Changing reading order or font size can affect visibility at a boundary. It cannot detect spoilers you type into an earlier note. Recaps show what you saved. No book text goes to an AI service.

Hold a word for about half a second and release to look it up or see journal entries matching that name. Alternatively choose **Companion → Tap a word**. Hold and drag before releasing to select a passage on one page. Choose **Highlight** to underline it, then find it under **Journal & highlights**. Selection uses the start and release positions, with no live handles.

### Personalize the page

Choose **Settings → Profiles**. Tap Everyday, Bedtime, Comfort, Focus, Paperback or Study to apply a style. Set your own type, size, weight, spacing, margins, paragraph treatment, alignment, day or night color and Focus preferences, then use **Save here** to overwrite a profile. Brightness, warmth and turn direction stay independent. Use **Settings → Light & appearance** for the front light where supported. **Page turns & focus** includes a left-hand option. The same profiles are available through **Aa Type** in the reader.

Use **Companion → Illustrations** to see supported embedded JPEG and PNG images separately. Current section images appear first, followed by other images in file name order. In night mode, Adaptive inverts images where at least 65% of sampled pixels are near white. Original keeps image tones unchanged. Embedded images do not interrupt text pagination.

### Sleep screens and pictures

Copy your JPG or PNG files into **extensions/margin/artwork** over USB. Use **Settings → Sleep & artwork** for landscape, the most recent book’s cover, a custom image or selected quotes. Add several sleep covers to a book through **Library → book → Book tools → Sleep artwork**. Adding a cover switches sleep mode to Covers. Covers rotate on successive sleep events while Margin runs. For a character portrait, choose **Photo** on the journal entry.

Quotes are opt-in. In **Companion → Journal & highlights**, open a highlight and choose **Use on lock screen**. Confirm only if you want the passage visible to anyone who sees your Kindle. Selecting a quote switches to Quotes mode. Choose **Remove from sleep** on that passage to stop showing it. If a selected image is unavailable Margin falls back to landscape. Kindle firmware may draw over the sleep window. Test sleep and wake with a nonprivate sample first.

### Offline dictionaries

Copy files you have rights to use into **extensions/margin/dictionaries** and reopen Margin. Use UTF-8 .tsv files with one word, a tab and its definition per line, or matching uncompressed StarDict .ifo, .idx and .dict files with 32-bit offsets and a single m, t or h type. Compressed .dict.dz, .syn aliases and proprietary Kindle dictionaries are unsupported.

First lookup builds an in-memory index. Up to 12 sources are checked in filename order, up to 120,000 word keys per file and 240,000 total. Larger indexes are truncated. Lookup is by exact word ignoring case and outer punctuation. Use **Next dictionary** to compare matches. No dictionary is bundled.

### Your data

Series assignments, notes, selected quote flags and art choices live in **companion.json**. Reading profiles, bookmarks and progress stay in **preferences.json**. Both files are on USB storage in plain text. Copy both to a private backup. A uniquely matched unchanged EPUB can reconnect after a move once its identity has been saved in 0.14. Do not include these files in shared builds or issue reports.

## Reading

Open a book from your shelf or tap Resume on Home. Tap either side of a page or swipe horizontally to turn. Tap the upper left to close your book. The top right adds or removes a bookmark, up to 500 per book. Tap the title to see Contents and Bookmarks.

Tap the center of a page or the visible footer to open reading controls. Tap or drag the slider and release to preview another page in this section. Use the arrows for single pages. Choose **Go to page** to move, **Cancel** to reset the slider, or tap the open page above the controls to dismiss. After a jump, **Previous place** takes you back during this reading session. **Go to** offers section jumps and the beginning and end of the book.

The numbers at the bottom left count pages within the current EPUB section. Page numbers adjust with type settings. The percentage estimates overall progress from the book’s sections. Chapters come from the EPUB spine, so a chapter can span several sections. Bookmarks, favorites, settings and reading positions stay in preferences.json.

## Personalize Margin

- **Aa Type** previews your text with serif or sans serif, regular or heavier strokes, text size, line spacing and side margins. Choose Compact, Default or Relaxed to change size, spacing and margins together.
- **Page** switches between indented or spaced paragraphs, left alignment or justification, day or night pages, left or right advance, and instant or two-step Sweep turns. The screen may combine the two redraws.
- **Focus mode** hides the header and footer. Tap the center and choose **Show details** to bring them back. The corner shortcuts still work in Focus.
- **Display** opens Light for hardware lighting where supported and separate home and book colors. Choose **Done** to return to the page.

This preview is for text-based, unencrypted UTF-8 EPUBs. It supports selected inline JPEG and PNG images, emphasis and publisher soft hyphens. Complex layouts and some embedded styling are omitted. Some markup, navigation and special characters may display incorrectly. Short opening headings are styled when recognized. Plain section text stays readable without a detected heading.

## The Citadel

landscape.png is an original AI-generated grayscale wallpaper. Home displays a cropped skyline above your current book. While Margin is open an experimental listener draws the full image on sleep using lipc-wait-event and X11. The system may draw its own screen on top. Create an empty no-sleep-art file next to landscape.png and reopen Margin to disable sleep art. Remove landscape.png and reopen for a plain Home.

## Calibre

[Connect, choose a library and transfer books or progress](CALIBRE.md). [Pair a phone or back up over USB](MARGIN-0.14.md).

To uninstall, disable Start on boot, exit from Settings and remove extensions/margin. Back up preferences.json first if desired. Books remain on the device.

Derived from purry03/Kindle-Customization-Toolkit Lean Launcher at a67212473ddbce52117adeaf16f43a473a803169. Modified December 2026 for X11, PW5, native EPUB rendering and Calibre access. GPL-3.0-or-later, see source/LICENSE. With Rust and armv7-unknown-linux-musleabihf std installed run cargo build --locked --release --target armv7-unknown-linux-musleabihf in source. Copy target/armv7-unknown-linux-musleabihf/release/lean-launcher as margin. Run cargo test --locked -- --test-threads=1 on macOS. Hardware and network tests require the appropriate environment.

## Z-Library app API preview

Home → Z-Library → Sign in → enter your email and password on the device. Type a title or author and press Search. Tap Any language to cycle through English, Spanish, French, German, Italian, Portuguese and back to all languages. Search requests EPUBs only. Popular, Recommended, Favorites and Booklists use independent requests. Open a list for its EPUBs. Only the first server page is loaded per request. Use the bottom arrows for more rows on that page. Only search uses the language filter. Tap Get for a permitted download. Look in Home → Library for saved EPUBs. Only download titles you are authorized to access. The optional Use Mac mode is described in Companion/README.md.

Sign in checks access before displaying the email field. This sends an empty HTTPS POST without credentials. If the service redirects (3xx), denies access (403 or 517), rate limits (429), returns a page instead of a structured response, or is unavailable, Margin stays on the search screen. A server can reject an empty request even when browser login works. A successful check does not guarantee login. Browser opens a separate Kindle browser session and cannot sign Margin in.

Guest search may be blocked. Downloads, personal lists and recommendations require an account. Use Sign in → email → Continue → password → Sign in to z-library.sk. Only proceed if you independently trust that site. Direct mode uses system curl and verified HTTPS to send credentials to https://z-library.sk/eapi/user/login. The Rust client was written for Margin using the unofficial protocol described in https://github.com/ZlibraryKO/zlibrary.koplugin. KOReader is not required. No plugin code is bundled. A successful sign-in does not guarantee that other endpoints permit access. Guest search returned 517 in testing. Live account sign-in and downloads are unverified. The password is masked. No account details are saved in preferences. You stay signed in while Margin runs, including while reading. To keep a session across restarts, select Stay signed in after restart before signing in. This is off by default. Only the session ID and key are stored, unencrypted, under /var/local/margin-private with root-only permissions. Anyone using Margin on the device can use that account. If private storage is unavailable, the session lasts until exit. The service may expire it. Use Sign out before uninstalling or lending the device. Signing out locally does not revoke a server session. The keyboard supports printable ASCII.

Internet access can expose a jailbroken Kindle to firmware updates. Site ownership and live account compatibility are unverified. Browser challenges, redirects, verification requirements, missing curl or outdated certificates may prevent sign-in. Sign-in redirects and interactive verification are unsupported. Get follows up to four HTTPS redirects per step for authorized DRM-free EPUBs. Book metadata stays on the original API host. Files can also come from subdomains of z-library.sk, with the account cookie restricted to z-library.sk. For other HTTPS hosts you must approve the full hostname for this download only. Cancel if you do not recognize it. The host receives your IP and file request, including any signed download link. Margin withholds account cookies and restricts external requests to public IPv4 addresses on port 443. External files that require site cookies, a different port, or IPv6 only may fail. Redirect cookies last for one request chain. Errors labeled Book link happen during metadata lookup. EPUB means the transfer or file validation failed. A redirect loop or denied request cannot be resolved by retrying a password. No credentials are sent to third-party download hosts. Browser opens separately and does not share login state.


## Library
Switch between Grid and List. Use Downloads for wireless titles or tap … to see all shelves. Search matches title and author on the selected shelf. Tap the sort control to change the order. Opening a book and returning keeps your place in the library.

Z-Library results load available cover images in the background. Tap a cover or title for a larger preview. Image servers receive your IP address and requested image URL without account cookies. Saved books prefer embedded art. Missing, inaccessible or unsupported images may show a placeholder.

After updating the executable, open Margin from Library or KUAL and choose Settings → Startup → Refresh if startup was already configured. Otherwise choose Enable only if you want this feature.
