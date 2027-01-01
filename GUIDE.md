# Margin · PW5 0.9

Copy margin into extensions on a jailbroken Paperwhite 5 with KUAL and X11 in portrait orientation. Move earlier Margin extensions outside extensions first. This build uses Kindle fonts or Fast_Sans.ttf and Fast_Serif.ttf in fonts. No KOReader installation or boot changes are required.

Choose KUAL → Margin. Practice with the sample pages or skip the tour. Replay from Home or Settings → Quick tour.

## Optional startup

Choose Settings → Start on boot → Enable. This experimental feature installs /etc/upstart/margin.conf and briefly remounts the system partition writable. Restart normally after success. The Kindle firmware still boots first. Margin launches once after framework_ready. Exit Margin returns to Kindle. If the first screen fails to load, the boot-pending marker blocks another automatic attempt. Use KUAL and disable then enable to retry. Disable before installing another version because the startup job checks the app checksum.

For USB recovery, delete start-on-boot from extensions/margin in Finder, eject and restart. The startup job will skip Margin. Use Settings → Start on boot → Disable to remove the job before uninstalling.

## Reading

Swipe horizontally to turn pages. Tap the upper left to return Home. Tap a cover or Library → a title → Read now. Tap the outer thirds for previous and next, the center for controls, then Home to leave a book. Tap the top right corner to add or remove a bookmark. Up to 500 per book. Tap the title to open Places, which lists the contents and saved passages. The list uses one entry per EPUB spine section. An entry with no title uses its section number. Tap the footer for Go to, including a return shortcut after a jump in this session. Your place, favorites and settings stay in preferences.json. Progress is an estimate based on the book's sections. Settings offers optional two-step redraws. The display may combine them. This is a text-first implementation for unencrypted UTF-8 EPUB novels. It omits illustrations, embedded styling and complex layouts. Some markup, navigation and special characters may display incorrectly.

## Personalize Margin

Open Settings → Text & layout or tap the center of a book. Choose Type to adjust font, line spacing and margins while looking at a sample. Tap a bar for a quick change or use the plus and minus keys. Compact, Default and Relaxed change size, spacing and margins together. Your typeface, bookmarks and progress stay intact. Page also offers justified or left-aligned text. Page switches between day and night, instant and two-step turns, shown and hidden progress, and right or left advance. Light changes the device lighting where supported and lets you set Home and book colors separately. Go to is available inside a book for section jumps and a bookmark. Done saves your choices.

## The Citadel

landscape.png is an original AI-generated grayscale wallpaper. Home softens it behind the shelf. While Margin is open an experimental listener draws the full image on sleep using lipc-wait-event and eips. The system may draw its own screen on top. Create an empty no-sleep-art file next to landscape.png and reopen Margin to disable sleep art. Remove landscape.png and reopen for a plain Home.

## Calibre

Use a trusted, isolated Wi-Fi network without internet access to avoid Kindle updates. On your Mac use Calibre → Connect/share → Start Content server, only if sharing the library with other devices on that network is appropriate. The first release supports the default library over plain HTTP without a login. Leave authentication enabled on any protected server. No credentials are requested. Stop sharing after use.

Open Calibre in Margin, check Address, enter the local IPv4 address and port displayed in Calibre and tap Connect. Tap Get to save a book to Books/Margin. Home → Library opens your downloads offline. This is one-way manual download, with no automatic replacement, deletion, account sync or progress upload. Limit 128 MiB per download. Margin uses embedded JPEG or PNG artwork where available. Close the reader before USB transfers. To refresh covers with a Mac and Python 3, run python3 source/index.py /Volumes/Kindle . from a local staging copy, then transfer catalog.json and covers into the reader folder.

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

After updating the executable, launch Margin via KUAL and disable then enable Start on boot again to refresh the startup checksum.
