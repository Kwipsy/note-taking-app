# My App

Local-first block-based notes and goal tracker. Flutter UI, Rust core, SQLite storage.

## Requirements (Windows)

1. Visual Studio with the "Desktop development with C++" workload
2. Rust via https://rustup.rs (stable, MSVC)
3. Flutter SDK (https://flutter.dev), unzipped to a path without spaces, `bin` folder on PATH
4. Windows Developer Mode enabled (Settings -> For developers)
5. Bridge code generator, version must match the one in `my_app/pubspec.yaml`:
   ```
   cargo install flutter_rust_bridge_codegen --version X.Y.Z --locked
   ```
6. VS Code with the Flutter and rust-analyzer extensions (optional)

Run `flutter doctor` and fix anything it flags.

## Running

```
cd my_app
flutter pub get
flutter run -d windows
```

The first build is slow because it compiles Rust and SQLite.

## After changing Rust API functions

Anything in `my_app/rust/src/api/` that changes a signature needs:

```
cd my_app
flutter_rust_bridge_codegen generate
```

(or `generate --watch` to do it automatically on save). Rust changes need a full app restart, not hot reload.

## Notes

- The database is `notes.db`, created on first launch. It is not committed to git.
- `.vscode/settings.json` points rust-analyzer at `my_app/rust/Cargo.toml`.