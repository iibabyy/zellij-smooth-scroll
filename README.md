# zellij-smooth-scroll

Animated scrolling for Zellij terminal panes, in the spirit of neovim's neoscroll.
Scroll-mode half-page / page keys glide over ~150 ms instead of jumping, so you can
follow where you are. The final position is identical to the native keys.

## Build

The plugin must be built for `wasm32-wasip1`:

```sh
rustup target add wasm32-wasip1
cargo build --release
mkdir -p ~/.config/zellij/plugins
cp target/wasm32-wasip1/release/zellij-smooth-scroll.wasm ~/.config/zellij/plugins/smooth-scroll.wasm
```

`Cargo.toml` depends on the local `../zellij/zellij-tile` checkout; switch it to a
crates.io version of `zellij-tile` matching your Zellij if you don't have one.

## Configure (`~/.config/zellij/config.kdl`)

```kdl
plugins {
    smooth-scroll location="file:~/.config/zellij/plugins/smooth-scroll.wasm" {
        duration_ms 150      // animation length, 0 = no animation
        frame_ms 16          // tick interval
        easing "quadratic"   // linear | quadratic | cubic | sine
    }
}

load_plugins {
    smooth-scroll
}

keybinds {
    scroll {
        bind "u" { MessagePlugin "smooth-scroll" { name "smooth-scroll"; payload "half_up"; }; }
        bind "d" { MessagePlugin "smooth-scroll" { name "smooth-scroll"; payload "half_down"; }; }
        bind "Ctrl b" "PageUp" "left" "h" { MessagePlugin "smooth-scroll" { name "smooth-scroll"; payload "page_up"; }; }
        bind "Ctrl f" "PageDown" "right" "l" { MessagePlugin "smooth-scroll" { name "smooth-scroll"; payload "page_down"; }; }
    }
}
```

Payloads: `half_up`, `half_down`, `page_up`, `page_down`. Invalid config values fall back to defaults.

## Grant permissions (once)

The plugin needs `ReadApplicationState` and `ChangeApplicationState`. Zellij usually
shows the permission prompt the first time the background instance loads; answer `y`.
If no prompt appears, open the plugin once and grant it there:

```sh
zellij plugin --floating -- file:~/.config/zellij/plugins/smooth-scroll.wasm
```

The pane shows "permissions granted — you can close this pane". Re-do this after
moving the `.wasm` to a different path.

## Tests

```sh
cargo test --target aarch64-apple-darwin   # use your host triple
```

The animation logic (`src/animation.rs`) has no Zellij dependency; the plugin entry
point is compiled only for wasm. If your default rustc lacks the wasm target, use a toolchain that has it
(e.g. `cargo +1.95.0 build --release`).

## Known limitations

- Terminal panes only; plugin panes are ignored.
- The mouse wheel is not animated.
- In alternate-screen apps or apps with mouse tracking, Zellij's per-line scroll
  command sends arrow keys / mouse events to the app instead of scrolling the
  scrollback (server behavior in `scroll_terminal_up/down`), so the app scrolls by
  that many lines.
