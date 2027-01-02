# Plica

[![Total GitHub downloads](https://img.shields.io/github/downloads/wmashr/plica/total.svg)](https://github.com/wmashr/plica/releases)

[Website](https://wmashr.github.io/plica/) · [Download Plica Setup for Windows x64](https://github.com/wmashr/plica/releases/download/v1.1.9/Plica-Setup-1.1.9.exe)

![Plica Studio](site/studio.jpg)

A Windows PDF reader and editor by wmashr. Built in Rust with Tauri, Leptos and Hayro.

Open a PDF and resize the window. Auto selects Mini below 420 × 330, Compact below 960 × 560 and Studio for larger windows. Either dimension can trigger the smaller layout. Use the top-left dropdown to lock a mode or resume Auto. Mini has a pin for always on top and floating controls that fade after two seconds. Press Esc to enter Studio. Reader modes hide editing tools without changing PDF permissions.

The reader preloads up to one page on each side and targets 14 million retained bitmap pixels. Total process memory also depends on the document, zoom and WebView2.

## Credits

Derived from [Paperbat](https://github.com/TargetZero1/paperbat) by Vijay Brara (TargetZero1) and the Paperbat contributors. The original [MIT license](LICENSE) and Git history are preserved.

## Build

Run the Windows portable workflow or follow its commands in .github/workflows/portable.yml. The executable uses the Windows WebView2 runtime.
