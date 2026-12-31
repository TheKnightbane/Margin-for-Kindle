<div align="center">

# Margin for Kindle

**A quiet shelf. A page that fits. Your books over Wi-Fi.**

Paperwhite 5 · Native EPUB reader · Rust · Preview 0.6

[First steps](#first-steps) · [Calibre](#calibre-over-wi-fi) · [Start on boot](#start-on-boot) · [Performance](#performance)

</div>

## Your library, one tap away

Resume your last book from Home, keep a list of favorites, and line up your next read. A first-launch tour lets you practice gestures without moving your bookmark. Replay it anytime from **Quick tour**.

| Tap or swipe | In a book |
| --- | --- |
| Swipe horizontally or tap either edge | Turn the page. Choose Instant or a two-step Sweep and switch sides for left-handed reading. |
| Middle | Preview text size, serif or sans serif, spacing, alignment and margins. |
| Upper left | Return Home. |
| Top center | Browse chapters and saved passages. |
| Upper right | Add or remove a bookmark. |
| Progress footer | Jump through the book or return after a jump. |

Set separate colors for Home and reading, adjust brightness and warmth where supported, or hide progress. The Citadel artwork softens behind your shelf and can appear at full size during sleep while Margin is open. Sleep art is experimental and Kindle firmware may override it.

## First steps

**Preview for an already jailbroken Kindle Paperwhite 5 with KUAL and X11.** Developed for 1236 × 1648 portrait on firmware 5.17.1.0.3. Margin runs on Amazon firmware and opens unencrypted, text-focused EPUBs directly, without KOReader. PDF, DRM and illustrated layouts are unsupported.

1. Back up your Kindle. Before upgrading, disable automatic startup and save the existing extensions/margin folder.
2. Extract the PW5 build and copy the margin folder into extensions. Check for `extensions/margin/start.sh`. Restore your preferences, catalog and covers when upgrading.
3. Add EPUBs to Books or documents. Eject, open **KUAL → Margin**, and take the tour. Use Settings → Refresh books if needed.

## Calibre over Wi-Fi

1. Connect both devices to a trusted private network. On the computer, choose **Connect/share → Start Content server** in Calibre. Reopen the menu to find the local IPv4 address and port.
2. Tap **Home → Calibre → Address** in Margin. Enter the IP and port, for example 192.168.1.25:8080, without http:// or a path. Tap **Connect**.
3. Browse five EPUBs at a time. Tap **Get**, wait for **Saved**, then open **Home → Library** to read offline. Stop sharing when finished.

Downloads include titles and the first author. Existing copies are skipped. Progress and bookmarks stay on the Kindle. The 128 MiB limit applies per book. Only the default library over private HTTP is supported. Keep authentication on protected servers and use USB instead. Never expose the server to the internet. [Calibre server manual](https://manual.calibre-ebook.com/server.html)

## Start on boot

**Settings → Start on boot → Enable** adds an experimental startup job at /etc/upstart/margin.conf and briefly makes the system partition writable. Restart after success. Amazon starts first, then Margin opens automatically. Exit Margin to return to Kindle Home.

**USB recovery** — delete only extensions/margin/start-on-boot, eject and restart. Disable startup from Margin before uninstalling or updating. Enable again after an update to register the new checksum.

## Performance

Home caches the wallpaper and up to 16 cover thumbnails. The full library scan waits until needed. Margin sends changed screen regions where possible.

In a Mac release-build test, copying the cached background took **33.5 µs** versus **702.2 µs** to rebuild and copy it. That is about **95% less time for this operation** across 31 paired samples using the median. The test excluded image decoding, Kindle boot, page turns and E Ink refresh. No device-wide speedup has been measured.

---

Derived from [purry03’s Lean Launcher](https://github.com/purry03/Kindle-Customization-Toolkit). GPL-3.0-or-later. Independent community software. The Citadel is AI-generated artwork.
