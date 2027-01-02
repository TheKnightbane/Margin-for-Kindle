# Manual Kindle releases

Use a clean checkout with Rust, Python 3 and fonts for the desktop tests. Run these commands from the project root. The target linker is configured in source/.cargo/config.toml.

~~~sh
rustup target add armv7-unknown-linux-musleabihf
cd source
cargo test --locked -- --test-threads=1
cargo test --locked --features portable -- --test-threads=1
RUSTFLAGS="-C target-feature=+crt-static --remap-path-prefix=$HOME=/build" cargo build --locked --release --target armv7-unknown-linux-musleabihf
cd ..
python3 packaging/make-kindle.py source/target/armv7-unknown-linux-musleabihf/release/lean-launcher
python3 packaging/test_install.py
~~~

Before publishing, check the version in the launcher, reader, package name and guide. Verify both shortcuts on real hardware, then check exit, resume, startup and USB recovery. Test at least one alternate display before expanding the compatibility list. Keep release ZIPs and SHA256SUMS together on GitHub. Readers choose when to download a new build and copy it over USB. The Library shortcut itself can stay in place across app upgrades.
