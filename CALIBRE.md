# From Calibre to Margin

Bring books over your home Wi-Fi and read them offline. Margin fetches individual EPUB files, titles and the first listed author. Reading position, bookmarks, collections and preferences stay on this Kindle.

## Connect once

1. Put the Kindle and computer on the same trusted, private network. Consider an isolated network without internet access to avoid unexpected firmware updates. Only share a library that other people on this network may access.
2. In Calibre choose **Connect/share → Start Content server**. Reopen Connect/share to see the computer’s local IP and port. Leave Calibre running and the computer awake.
3. On Margin Home tap **Calibre → Address**. Enter the private IPv4 address and port, for example `192.168.1.25:8080`. Omit http:// and any path. Tap **Connect**. Margin remembers a successful address.
4. Browse five EPUBs per screen. Tap **Get** or anywhere on the title row. Wait for **Saved**, then choose **Home → Library**. Downloads live in `Books/Margin` under the Calibre book UUID.
5. Choose **Connect/share → Stop Content server** on your computer when done. The downloaded books remain available offline.

Margin 0.9 reads the default library over plain HTTP. It does not send credentials, support HTTPS or connect through a public IP address. Keep authentication enabled on protected libraries and use USB instead. Never forward a port to the internet for Margin.

## USB and covers

Copy trusted, unencrypted EPUBs into Books or documents over USB, eject and choose **Settings → Refresh books**. Margin generates a landscape cover when artwork is missing. Margin extracts supported JPEG and PNG covers on the Kindle. For optional batch indexing of covers and metadata on macOS, close Margin, connect the Kindle and back up the existing catalog and covers. With Python 3 installed, run from the repository folder

```sh
python3 index.py /Volumes/Kindle /Volumes/Kindle/extensions/margin
```

Adjust the volume name if necessary. The tool scans Books and documents, uses macOS sips to make thumbnails, and replaces catalog.json. It does not edit your EPUBs. Eject and reopen Margin.

## Troubleshooting

| Message or symptom | What to check |
| --- | --- |
| Cannot connect | Confirm the displayed IP and port, verify the server is running, and check whether guest Wi-Fi isolates devices. Test the URL in a browser on the same network. |
| Server login required | Use USB. Margin cannot sign in to a protected server. |
| Empty list | Only EPUBs from the default library appear. Check the format and tap Refresh. |
| Already saved | Margin skips existing files. It never replaces a saved copy automatically. |
| Download fails | Check free space, a readable DRM-free text section and the 128 MiB per-book limit. |

The development test ran a local Calibre Content server with two sample books. Margin listed both, downloaded and opened each, and rejected duplicates. This was a loopback test on macOS. Network conditions on a physical Kindle may differ.

[Calibre Content server manual](https://manual.calibre-ebook.com/server.html) · [Back to Margin](README.md)
