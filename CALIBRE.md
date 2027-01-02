# Calibre over Wi-Fi · Margin 0.14

The full Paperwhite 5 preview supports Calibre’s Content server. Use a trusted private network. Transfers use plain HTTP. Keep protected servers protected. If your server requires HTTPS, Basic authentication or remote access, use USB instead.

## Connect

Start **Connect/share → Start Content server** on your computer. In **Home → Calibre → Server & login**, choose **Find servers** or **Enter address**. Confirm the private IPv4 address and port on your computer before signing in. Digest credentials last for this session. Select a library, then browse by author, series or tag. Tap a book to download it. Open the saved title in Calibre again to refresh its details or compare progress.

**Progress is optional.** Create a decimal column in Calibre with the lookup name **margin_progress**. Choose **Reading progress** on a saved Calibre title. Confirm which percentage to replace. Sending requires a signed-in account with write permission. Using a percentage on the Kindle estimates a location. It cannot reproduce a specific line or sync annotations.

## Browse and troubleshoot

- **Find servers** searches your local network briefly. If nothing appears, enter the IPv4 address and port shown by Calibre, for example **192.168.1.10:8080**. Guest Wi-Fi may isolate devices.
- **Choose library** changes the library for this session. **Authors**, **Series** and **Genres & tags** narrow the results. **Get all** in a series supports up to 100 results. Each EPUB can be up to 128 MiB. Existing files are skipped.
- **Library → Downloads** opens your saved books offline. Margin stores them in **Books/Margin** using the Calibre UUID. Another copy elsewhere may appear separately.
- **Refresh details** updates the download record and fills a missing cover where possible. Hand-assigned series take priority. Existing EPUB files stay intact.
- If a server rejects the request, check the address, account permissions and Digest support. Stop the server when finished. Credentials are discarded on leaving Calibre. No background sync runs.
