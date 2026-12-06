# zjsmooth-scroll

Animated scrolling for Zellij terminal panes, in the spirit of neovim's neoscroll.
Scroll-mode half-page / page keys glide over ~150 ms instead of jumping, so you can
follow where you are. The final position is identical to the native keys.

## Install

Zellij downloads the plugin from the latest GitHub release; use this location in the
config below:

```kdl
zjsmooth-scroll location="https://github.com/iibabyy/zjsmooth-scroll/releases/latest/download/zjsmooth-scroll.wasm"
```

Zellij caches downloaded plugins by URL and doesn't fetch them again, so to pick up a
newer release, delete the cached `.wasm` (the all-digit file names in Zellij's cache
directory, e.g. `~/Library/Caches/org.Zellij-Contributors.Zellij/` on macOS) and start a
new session.

## Build from source

The plugin must be built for `wasm32-wasip1`:

```sh
rustup target add wasm32-wasip1
cargo build --release
mkdir -p ~/.config/zellij/plugins
cp target/wasm32-wasip1/release/zjsmooth-scroll.wasm ~/.config/zellij/plugins/zjsmooth-scroll.wasm
```

Then use `location="file:~/.config/zellij/plugins/zjsmooth-scroll.wasm"` instead.

`Cargo.toml` depends on the local `../zellij/zellij-tile` checkout; switch it to a
crates.io version of `zellij-tile` matching your Zellij if you don't have one.

## Configure (`~/.config/zellij/config.kdl`)

```kdl
plugins {
    zjsmooth-scroll location="https://github.com/iibabyy/zjsmooth-scroll/releases/latest/download/zjsmooth-scroll.wasm" {
        duration_ms 150      // animation length, 0 = no animation
        frame_ms 16          // tick interval
        easing "quadratic"   // linear | quadratic | cubic | sine
    }
}

load_plugins {
    zjsmooth-scroll
}

keybinds {
    scroll {
        bind "u" { MessagePlugin "zjsmooth-scroll" { name "zjsmooth-scroll"; payload "half_up"; }; }
        bind "d" { MessagePlugin "zjsmooth-scroll" { name "zjsmooth-scroll"; payload "half_down"; }; }
        bind "Ctrl b" "PageUp" "left" "h" { MessagePlugin "zjsmooth-scroll" { name "zjsmooth-scroll"; payload "page_up"; }; }
        bind "Ctrl f" "PageDown" "right" "l" { MessagePlugin "zjsmooth-scroll" { name "zjsmooth-scroll"; payload "page_down"; }; }
    }
}
```

Payloads: `half_up`, `half_down`, `page_up`, `page_down`. Invalid config values fall back to defaults.

## Grant permissions (once)

The plugin needs `ReadApplicationState` and `ChangeApplicationState`. Zellij usually
shows the permission prompt the first time the background instance loads; answer `y`.
If no prompt appears, open the plugin once and grant it there:

```sh
zellij plugin --floating -- https://github.com/iibabyy/zjsmooth-scroll/releases/latest/download/zjsmooth-scroll.wasm
```

The pane shows "permissions granted — you can close this pane". Re-do this after
changing the plugin location.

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
