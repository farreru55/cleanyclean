# CleanyClean

When I noticed how many unused dependency and build folders had piled up across projects, I built CleanyClean to find them and let me choose what to remove.

![CleanyClean application screenshot](image.png)

## How it works

```mermaid
flowchart TD
    A[Choose a folder] --> B[Select project types]
    B --> C[Scan subfolders]
    C --> D{Folder name matches an enabled type?}
    D -- No --> C
    D -- Yes --> E{Marker files configured?}
    E -- No --> F[Add folder to results]
    E -- Yes --> G{Marker found beside the folder?}
    G -- No --> C
    G -- Yes --> F
    F --> H[Review matches and select folders]
    H --> I[Delete selected folders]
```

For project types with marker files, CleanyClean checks for those files in the target folder's parent directory. Types without markers, such as Python, match by folder name alone.

## Supported project types

| Type | Folders searched for | Project markers |
| --- | --- | --- |
| Rust | `target` | `Cargo.toml` |
| Node.js | `node_modules` | `package.json` |
| PHP / Laravel | `vendor` | `composer.json` |
| Flutter / Dart | `build`, `.dart_tool` | `pubspec.yaml` |
| JVM (Java / Kotlin / Scala) | `target`, `build`, `.gradle`, `out` | Maven, Gradle, or SBT build files |
| .NET | `bin`, `obj` | `*.csproj`, `*.fsproj`, `*.vbproj`, `*.sln`, `*.slnx` |
| Go | `bin` | `go.mod` |
| C / C++ | `build`, `cmake-build-debug`, `cmake-build-release` | `CMakeLists.txt`, `Makefile`, `meson.build` |
| Swift | `.build` | `Package.swift` |
| Python | `venv`, `.venv`, `__pycache__` | None |

You can enable or disable types before scanning.

## Run

You need a Rust toolchain with Cargo installed.

```bash
cargo run --release
```

Run the tests with:

```bash
cargo test
```

## Windows executable

The GitHub Actions workflow builds `cleanyclean.exe` on Windows. To run it manually, open **Actions**, choose **Build Windows executable**, and select **Run workflow**. Download the `cleanyclean-windows-x86_64` artifact from the completed run.

Pushing a version tag such as `v0.1.0` runs the same workflow. The artifact is kept for 30 days; this workflow does not create a GitHub Release.

## Add a custom type

Open **Add custom type**, enter a name and one or more target folder names, then optionally enter marker files. Separate multiple folder names or markers with commas. Marker patterns such as `*.csproj` match files by extension.

Custom types are kept for the current run and are not saved when the app closes.

## Deleting folders

Deletion is permanent. Review the listed paths and uncheck anything you want to keep before selecting **Delete**.
