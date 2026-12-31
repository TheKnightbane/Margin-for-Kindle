# Margin · PW5 0.6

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

Open Calibre in Margin, check Address, enter the local IPv4 address and port displayed in Calibre and tap Connect. Tap Get to save a book to Books/Margin. Home → Library opens your downloads offline. This is one-way manual download, with no automatic replacement, deletion, account sync or progress upload. Limit 128 MiB per download. New wireless titles use generated covers. Close the reader before USB transfers. To refresh covers with a Mac and Python 3, run python3 source/index.py /Volumes/Kindle . from a local staging copy, then transfer catalog.json and covers into the reader folder.

To uninstall, disable Start on boot, exit from Settings and remove extensions/margin. Back up preferences.json first if desired. Books remain on the device.

Derived from purry03/Kindle-Customization-Toolkit Lean Launcher at a67212473ddbce52117adeaf16f43a473a803169. Modified December 2026 for X11, PW5, native EPUB rendering and Calibre access. GPL-3.0-or-later, see source/LICENSE. With Rust and armv7-unknown-linux-musleabihf std installed run cargo build --locked --release --target armv7-unknown-linux-musleabihf in source. Copy target/armv7-unknown-linux-musleabihf/release/lean-launcher as margin. Run cargo test --locked -- --test-threads=1 on macOS. Hardware and network tests require the appropriate environment.
