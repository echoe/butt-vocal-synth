## Butt why?

because it's possible.

![VST picture](crates/butt-plugin/Screenshot.png)

## How to use

Play any key above C3. Tweak the knobs and the graphic updates.
Note: There is a specific graphic just for the bestiary version as well, the best way to make actual plugins according to Claude was just to rewrite the plugin GUI in rust, so that's what happened.

## Downloads?

I've built images locally of this plugin. They've only been tested there, but you can download them if you want:
https://github.com/echoe/butt-vocal-synth/releases/tag/v0.0.1

## How to run locally in Chimera

The Butt synth is in the Beastiary. To run it locally in a web browser, download this and bun and prerequisites, and then:
bun install;
bun run dev

Click through and have fun :)

For MacOS for instance, when installing the prerequisites, you have to install rust, bun, and then get this specific target to compile chimera:
```rustup target add wasm32-unknown-unknown```

## How to build the VST

### 1. Install prerequisites. This should be exhaustive but might not be

#### MacOS:
```
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
curl -fsSL https://bun.sh/install | bash
```

#### Linux:
Honestly I'm not sure. I think I just installed rust and development tools:
```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
It will vary depending on your flavor of linux.

#### Windows:
From Visual Studio Build Tools, install:

```
MSVC v143 (or the current MSVC x64/x86 build tools)
Windows 11 SDK (or Windows 10 SDK)
```

Also install Rust from rustup.rs, accept defaults. ( If you already have Rust from the GNU toolchain, switch to MSVC: ```rustup default stable-msvc```)

### 2. Actually build the plugins.

#### Linux:
cd to directory with code.
```
cargo build -p butt-plugin;
crates/butt-plugin/linux/build.sh --install
```

#### MacOS:
cd to directory with code.
```
cargo build -p butt-plugin;
crates/butt-plugin/macos/build.sh --install
```

NOTE: This only builds a CLAP plugin for MacOS in my testing. It works well enough for me.

#### Windows:
cd to directory with code in powershell.
```
cargo build --release -p butt-plugin
powershell -ExecutionPolicy Bypass -File crates\butt-plugin\windows\build.ps1 -Install
```
