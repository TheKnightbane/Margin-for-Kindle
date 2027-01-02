# Trying Margin on other Kindles

[One ZIP for both modes](INSTALL.md) · [Build instructions](source/RELEASING.md)

Open **Margin** from Library or KUAL. On a 1236 × 1648 screen choose **Other or unsure** unless you have the specified Paperwhite 5 and firmware. Other compatible sizes enter the offline test automatically. The offline test disables startup, sleep-screen replacement, online services and hardware light control. Both modes use **extensions/margin**. Back up existing data first.

## What the offline test checks

1. The launcher checks for 32-bit ARMv7 Linux and VFPv3 or compatible CPU features. Other architectures stop here.
2. The app looks for its fonts and the X11 display. It accepts 8, 16 (little-endian RGB565) or 32 bits per pixel and scanline padding of 8, 16 or 32 bits. Portrait width must be 600–1920 pixels, height at most 2400 and width divided by height between 0.70 and 0.80. Use X11 dimensions, not a framebuffer’s virtual size.
3. It maps the logical 1236 × 1648 page to the display. Touch coordinates use the same mapping. Smaller displays may show softer lettering. Color modes, stylus input and physical page buttons are unverified.
4. Two opposite touch targets guard first launch. Each times out after 30 seconds. This checks basic alignment, not every control. A successful check is saved for that geometry in **touch-ok**.

The desktop suite exercises 11 screen dimensions at three pixel formats. These 33 simulations test layout and touch mapping. Physical compatibility still needs device testing.

## Help test

Start with a book you know. Check each corner, a forward and backward turn, a bookmark, a font-size change, exit and resume. Submit a [device report](https://github.com/TheKnightbane/Margin-for-Kindle/issues/new?title=Margin%200.14). Include only the model, firmware, result and any relevant error with private details removed. KTerm is optional. The read-only commands **uname -m** and **fbset** can help diagnose geometry. The first two numbers on the geometry line are visible width and height.
