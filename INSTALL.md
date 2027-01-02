# Open Margin like a book

You need an already jailbroken Kindle, a USB data cable and a **Universal Hotfix with Library script support**. If KUAL already works, you can launch from there instead. You can stay offline. No terminal, KOReader or account is needed.

**Already on 0.13 and just want a Library icon?** [Get the shortcut only](https://github.com/TheKnightbane/Margin-for-Kindle/raw/refs/heads/main/downloads/Margin-Library-Shortcut.zip). Check that **extensions/margin/start.sh** exists. Copy just **Margin.sh** into **documents**, eject, unplug and open **Margin** in Library. This leaves your installed version, reading data and startup configuration alone. Delete only **documents/Margin.sh** to undo it.

## First installation

### 1. Download

[**Margin-0.14-Kindle.zip**](https://github.com/TheKnightbane/Margin-for-Kindle/raw/refs/heads/main/downloads/Margin-0.14-Kindle.zip) · [Checksums](SHA256SUMS)

Open **Settings → Device Options → Device Info** and check the model and firmware. The full reader targets **Paperwhite 5, 11th generation, firmware 5.17.1.0.3** with a 1236 × 1648 portrait X11 display. Other models remain experimental. The same ZIP offers an offline test on compatible ARMv7 X11 touchscreens. [Technical limits](PORTING.md)

If you have neither Library script support nor a working KUAL, follow the [Kindle Modding Wiki](https://kindlemodding.org/) post-jailbreak steps for your device first. Margin does not install a jailbreak or a hotfix.

### 2. Unzip to Kindle storage

Connect with USB. Open the Kindle drive or its internal storage. Back up your books and extensions. Find **documents**. That level is the top of the drive, called **/mnt/us/** on the Kindle. You don't need to create mnt or us.

- **Windows** — choose **Extract All** and select the top of the Kindle drive. Merge the folders. If prompted to replace an existing Margin app, stop and follow [Upgrade](#upgrade).
- **Mac** — double-click the ZIP on your computer. Copy **Margin.sh** from the extracted documents folder into the Kindle’s **documents**. Copy the extracted **margin** folder into **extensions**. Create **extensions** if needed. Never replace the Kindle’s documents or extensions folders.
- **MTP** — use a compatible USB transfer app and copy the same contents into internal storage.

| Check these paths | What they do |
| --- | --- |
| documents/Margin.sh | Adds the Kindle Library shortcut with a compatible hotfix |
| extensions/margin/start.sh | Launches the same reader from Library or KUAL |
| extensions/margin/margin | Runs the app. Keep the other files in this folder with it. |

Leave any outer ZIP folder on your computer. Copy a DRM-free text EPUB to **Books** or **documents**.

### 3. Eject and tap Margin

Safely eject, unplug and hold the Kindle upright. Wait for indexing. Open **Library → Margin**. The entry may appear as **Margin.sh**. Alternatively use **KUAL → Margin** if available.

If prompted, choose **Yes, open the full reader** only for the model and firmware above. Choose **Other or unsure** otherwise. Other supported screen sizes go directly to the offline test. Tap **1** and then **2** in opposite corners. Each target times out after 30 seconds. Let the check close if touches miss. To reset the mode choice, exit and remove only **extensions/margin/reader-mode** over USB.

Open **Library → a book → Read now**. Tap right to advance, left to go back, the center for controls and the upper left to close the book. **Settings → Exit Margin** returns to Kindle.

## Start on boot

Optional on the full PW5 reader. Try opening a book, exiting and reopening first. **Settings → Startup → Enable** briefly makes the system partition writable to install **/etc/upstart/margin.conf**. Kindle firmware starts first, then Margin launches. You may briefly see Kindle Home. **Settings → More → Open last book** separately decides whether to resume your book. Adding or removing the Library shortcut never changes startup.

## Upgrade

Updates are manual. Margin 0.14 makes no background update checks. Visit [Margin on GitHub](https://github.com/TheKnightbane/Margin-for-Kindle) when you want a newer version. Follow that version’s release notes.

1. For a full 0.9–0.13.1 install, turn off **Settings → Startup** if enabled. Exit Margin. Back up **extensions/margin** and your books to your computer.
2. Extract the new ZIP on the computer. In the existing **extensions/margin** folder, replace only **margin**, **start.sh**, **menu.json**, **config.xml**, **LICENSE**, **Guide.md** and **source.zip** from the new version. Copy **documents/Margin.sh** to **documents**. Keep your preferences, notes, covers, custom landscape and dictionaries. Never replace the entire folder.
3. Eject, start manually and check your last page. Re-enable startup if desired. If it still says **Configured**, tap **Refresh** to register the new executable’s checksum. The shortcut-only ZIP needs no refresh.

Older **margin-test** installs use a separate folder. Keep a backup. Their reading history is not imported automatically. To roll back a full upgrade, disable startup, exit and restore the backed-up version before re-enabling startup.

## If something goes wrong

| Symptom | What to do |
| --- | --- |
| Kindle only charges | Unlock the Kindle, use a data cable and try another USB port. |
| No Library entry | Clear Library filters, check documents/Margin.sh and the hotfix’s script support. Make sure the file didn’t acquire .txt or .html. Try KUAL if supported. |
| Neither launcher opens | Check extensions/margin/start.sh for accidental folder nesting. Read extensions/margin/launch.log if present. Check CPU, fonts and X11 support. |
| Taps miss | Let the test time out. Use Settings → Tap test or remove only extensions/margin/touch-ok while closed to repeat. |
| Missing book | Try an unencrypted UTF-8 EPUB and choose Settings → More → Refresh library. |
| Stop automatic launch | Choose Settings → Startup → Disable. If Margin won’t open, remove only extensions/margin/start-on-boot via USB, eject and restart. This skips the job. Disable it in the app before removal. |

To uninstall, back up your notes and progress, sign out of any accounts, disable startup, exit and remove **documents/Margin.sh** and **extensions/margin**. Leave Books and the rest of documents and extensions in place.

[Report a test](https://github.com/TheKnightbane/Margin-for-Kindle/issues/new) with model, firmware, launch method and what happened. Omit serial numbers, account details, private titles and full logs.
