# FolioWing

A Windows PDF reader and editor by wmashr. Built in Rust with Tauri, Leptos and Hayro.

Open a PDF and select **Compact** for page navigation and zoom without editing controls. Press **Esc** to return. Compact mode does not lock or change the PDF.

The reader preloads up to two pages on each side and targets 20 million retained bitmap pixels. Total process memory also depends on the document, zoom and WebView2.

## Credits

Derived from [Paperbat](https://github.com/TargetZero1/paperbat) by Vijay Brara (TargetZero1) and the Paperbat contributors. The original [MIT license](LICENSE) and Git history are preserved.

## Build

Run the Windows portable workflow or follow its commands in .github/workflows/portable.yml. The executable uses the Windows WebView2 runtime.
