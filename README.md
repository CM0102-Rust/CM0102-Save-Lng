# CM 01/02 save language fix

*[Versão em português](README.pt.md)*

Puts the language files (`.lng`) back into a **Championship Manager 01/02 (3.9.68)** save that lost them.

## The problem

A normal save carries every language file (`eng.lng`, `fra.lng`, `ger.lng`...), with the translated names of clubs, nations and competitions. If a save loses them (for example when it was written while the game's temporary files were gone), the game finds no language file on load: the career opens in **English** and the language option is **greyed out**.

The files have to be **your own**, the ones in the `Data` folder of the game the career was started with: the game checks that their counts match the database inside the save. Files from another database give **"v3.9.68 Database..cpp 7784"** and the game stays in English.

## Download

Get **`embed_lng.exe`** from the [Releases](../../releases) page. It is a single file of about 290 KB: nothing to install.

## Use

1. Put `embed_lng.exe` in your game folder, next to `cm0102.exe` (the one with the `Data` folder).
2. Drag your `.sav` file onto `embed_lng.exe`.
3. It adds every `Data\*.lng` that the save is missing and writes a new `<name>_lng.sav` next to the save. **Your save is not changed.**
4. Load the new save in the game.

You can also run it from a command line: `embed_lng.exe SAVE.sav [FILE.lng ...]`. Without `.lng` files on the command line it takes `Data\*.lng` next to the exe, then next to the save.

## Without the tool

The game does the same if you let it: load the save, copy **all** the `.lng` files from your `Data` folder (including `eng.lng`) into the game folder, next to `cm0102.exe`, then save, quit and load again. Copy them after loading, because loading a save clears them from there.

## Build

Rust, no external crates: `cargo build --release` (the C runtime is linked statically, so the exe needs nothing else).

Made with the help of an AI (Claude).
