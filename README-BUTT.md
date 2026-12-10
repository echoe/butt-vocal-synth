## Butt why?

because it's possible.

![VST picture](crates/butt-plugin/Screenshot.png)

## How to run locally

To run locally in a web browser, download this and bun, and then:
bun install;
bun run dev

## How to build the VST

### 1. Install prerequisites. This should be exhaustive but might not be

#### MacOS:
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
curl -fsSL https://bun.sh/install | bash

#### Linux:
Honestly I'm not sure. I did this:
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

#### Windows:
From Visual Studio Build Tools, install:

MSVC v143 (or the current MSVC x64/x86 build tools)
Windows 11 SDK (or Windows 10 SDK)

Install Rust from rustup.rs, accept defaults. ( If you already have Rust from the GNU toolchain, switch to MSVC: rustup default stable-msvc)

### 2. Actually build the plugins.

#### Linux:
cd to directory with code.
cargo build -p butt-plugin;
crates/butt-plugin/linux/build.sh --install

#### MacOS:
cd to directory with code.
cargo build -p butt-plugin;
crates/butt-plugin/macos/build.sh --install

This only builds a CLAP plugin for MacOS. It works well enough for me.


#### Windows:
cd to directory with code in powershell.
cargo build --release -p butt-plugin
powershell -ExecutionPolicy Bypass -File crates\butt-plugin\windows\build.ps1 -Install
