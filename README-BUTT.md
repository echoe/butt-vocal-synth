## Butt why?

because I can.

To run locally:
bun install;
bun run dev

To build the VST:
cd to directory with code.
cargo build -p butt-plugin;
crates/butt-plugin/linux/build.sh --install

Windows and MacOS builds in progress. They will be:

cd to directory with code.
cargo build -p butt-plugin;
crates/butt-plugin/macos/build.sh --install

cd to directory with code in powershell.
powershell -ExecutionPolicy Bypass -File crates\butt-plugin\windows\build.ps1 -Install
