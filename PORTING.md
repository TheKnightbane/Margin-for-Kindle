# Build Margin Test for another jailbroken Kindle

[← Back to Margin](README.md) · [Build helper](port.py) · [0.9 release](https://github.com/TheKnightbane/Margin-for-Kindle/releases/tag/v0.9.0-preview)

**What you’ll get** — a separate **Margin Test** entry in KUAL for trying the library, touch controls and local EPUB reader. The helper builds from the source inside the 0.9 release. It adapts the X11 display and taps to your screen size. It leaves the regular Margin folder alone.

> [!WARNING]
> This is an experimental port. It has not been tested on a second physical Kindle. A jailbreak alone does not guarantee compatibility. Back up your books and extensions first. Keep automatic startup off. If you already use Margin on the tested PW5 configuration, follow the [standard installation](README.md#install).

## 1. Check the Kindle

Start in portrait orientation. On the **Kindle**, open **KUAL → KTerm** if installed. At the prompt, enter each command and press Return. Do not type the prompt itself. These checks only read information.

```sh
uname -m
fbset
```

| Check | What to look for |
| --- | --- |
| Processor | This helper targets `armv7l` with hardware floating point. For other architectures, stop here. |
| Screen | In `geometry 1072 1448 1088 2896 8`, the visible width is **1072** and height is **1448**. This is an example. Ignore the next two numbers, which describe the virtual buffer. |
| Orientation and shape | Width at least 600, height at most 2200, portrait, width divided by height between 0.72 and 0.78. These are helper limits, not a list of supported devices. |
| Software | Working KUAL and an accessible X11 display. A device with only a different display backend needs a different port. |

If available, run the following in KTerm to check X11.

```sh
DISPLAY=${DISPLAY:-:0} xdpyinfo | grep -E 'dimensions:|depth of root window|bits_per_pixel'
```

Use the X11 **dimensions** in portrait. Look up the root depth in the pixmap formats. Its **bits_per_pixel** must be 8 or 32. A root depth of 24 can use 32 bits per pixel. If the utility is missing, that alone tells you nothing about X11. If you cannot confirm the requirements, [ask for help](https://github.com/TheKnightbane/Margin-for-Kindle/issues/new?title=Device%20support%20request) before installing. Never send a serial number or full Device Info photo.

## 2. Prepare your computer

Use macOS or Linux with Python 3.9+, a working native build toolchain and [stable Rust with rustup](https://www.rust-lang.org/tools/install). The following commands run on the **computer**, not the Kindle. No administrator privileges are needed for the helper.

Create an empty folder. Download both files into it.

- [port.py](https://raw.githubusercontent.com/TheKnightbane/Margin-for-Kindle/main/port.py) — use **Save Link As** or GitHub’s **Download raw file**. Keep the name `port.py`, without an HTML or TXT extension. [Review the code](port.py) before running it.
- [Margin-0.9-PW5.zip](https://github.com/TheKnightbane/Margin-for-Kindle/releases/download/v0.9.0-preview/Margin-0.9-PW5.zip) — leave it zipped. The helper checks the [published checksum](SHA256SUMS) and uses the included source. Do not copy this ZIP or its PW5 binary onto your other Kindle.

Open Terminal in that folder. On a Mac you can type `cd ` with a trailing space, drag the folder into Terminal and press Return.

```sh
rustup target add armv7-unknown-linux-musleabihf
python3 port.py 1072 1448
```

**Replace 1072 and 1448 with your own confirmed width and height.** Rust downloads dependencies on the computer. The helper runs a coordinate test before cross-compiling. Only proceed if the terminal prints **Built margin-test**. If a build fails, move the incomplete folder aside before trying again.

## 3. Try a manual launch

1. Exit any running reader. Connect over USB and open the Kindle storage. In **extensions**, check for an existing **margin-test** folder. Back it up and move it aside if present.
2. Copy the generated **margin-test** folder into **extensions**. Leave the build cache on your computer. Verify `extensions/margin-test/start.sh` and `extensions/margin-test/margin` are present.
3. Eject safely. Open **KUAL → Margin Test**. Keep the device in portrait. Start offline with a local DRM-free EPUB. Avoid changing hardware light settings during this test.
4. Check all four corners in the tour, open Library, search for a title, turn pages in both directions, add a bookmark and exit through Settings. Reopen the test entry to check resume.

The test build disables automatic startup, the sleep artwork listener and Z-Library account access. Its settings and reading progress are separate. The included upstream README describes the original PW5 release. Follow this guide for the test build.

## 4. Troubleshoot or remove

| Symptom | Next step |
| --- | --- |
| No KUAL entry | Check for a nested folder. The correct path is `extensions/margin-test/menu.json`. Close and reopen KUAL. |
| It exits immediately | Read `extensions/margin-test/launch.log` over USB. An unexpected X11 size means the detected geometry differs from the build. Check orientation. Do not remove the size check. |
| No usable font | Check the device’s fonts. The fallback accepts a licensed TrueType font named `Fast_Sans.ttf` in the Kindle’s fonts folder. |
| Touch misses, cropped text or a blank screen | Stop the test. Exit normally if possible, otherwise restart the Kindle. The test extension does not register a boot job. |
| Remove the test | Exit, reconnect over USB, save any test preferences you want and remove only `extensions/margin-test`. Eject safely. |

[Report the result](https://github.com/TheKnightbane/Margin-for-Kindle/issues/new?title=Margin%20Test%20device%20report) with model, generation, firmware, architecture, screen size, which checks passed, and any relevant error text. Redact filenames and private data. Do not attach account files or your full log.

## How the port works

Margin retains its 1236 × 1648 logical canvas. The helper scales changed rectangles to the physical X11 window, samples the canvas using nearest-neighbor scaling and maps both touch press and release back to logical coordinates. Fine text can lose detail, and screens with slightly different proportions can show stretching. Alternative processors, non-X11 systems, rotation and other pixel formats require engineering beyond this helper.

The 1072 × 1448 example is a build test only. Passing it does not certify display refresh, touch, performance, power management or any additional Kindle model.
