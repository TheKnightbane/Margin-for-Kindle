# Margin 0.7 · Mac companion preview

Calibre and Z-Library are independent. Calibre works without this companion. This experimental adapter follows the sign-in and HTML formats of https://github.com/sertraline/zlibrary. The service is unofficial and its live behavior has not been verified. Only use it with books you are authorized to download.

## On your Mac

1. Use Python 3.9 or newer. Keep Start Margin.command and margin_bridge.py together on the Mac. Double-click Start Margin.command or run python3 -I margin_bridge.py in this folder.
2. Use only a trusted private network. The Mac needs internet access. A jailbroken Kindle may receive firmware updates on networks with internet access. If possible, restrict Kindle internet access at your router while allowing local traffic.
3. Enter the exact HTTPS origin of the Z-Library site you already use and trust. Verify it independently. Confirm the hostname, then enter your details in Terminal only. Never paste passwords or pairing codes into chat. If you are unsure, cancel with Control-C. The companion sends credentials to the origin you choose. It does not authenticate the identity of the operator beyond normal HTTPS certificate verification.
4. Confirm the Mac's Wi-Fi IPv4 address. Leave Terminal open. It prints an address with port 8765 and an eight-digit code.

## On your Paperwhite 5

Open KUAL → Margin → Z-Library. Enter the Mac address and port, then Continue. Enter all eight digits, including leading zeroes, and tap Pair. Search by title or author using letters and numbers. Tap Get on a result and wait for Saved. Find the book in Home → Library. The first results page from the service is shown, up to 50 EPUBs. Margin checks for readable text and skips existing copies. Downloads are saved in Books/Margin. Limit 128 MiB each.

Only the companion address and book metadata are saved in Margin preferences. Opening the Z-Library screen again requires the pairing code. Local traffic, including the pairing code, queries and book data, travels over unencrypted HTTP. Use a trusted network only. Do not forward ports. The account session stays on the Mac. Stop it with Control-C. Sharing ends after 30 minutes or eight failed pairing attempts.

## Troubleshooting

- Pairing fails — confirm the same LAN, Mac address and current code. The session accepts a single client IP. Restart the companion if that address changes.
- Sign-in or search fails — this preview only handles the expected login, search and EPUB page formats. Redirects, additional verification, different mirrors and changed markup may prevent access. Do not disable security features or use untrusted mirrors.
- Get fails — check download permissions, account limits and file format. The companion rejects redirects and cross-site links. Use Calibre or USB for files you already have.
- Update — back up extensions/margin and disable Start on boot before updating. Re-enable after testing the new binary. The startup job checks the binary checksum.
