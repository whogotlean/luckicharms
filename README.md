# Lucki Charms

A community Windows x64 fork of **Suspect Native 3.0.1**. This beta focuses on reducing texture streaming stalls and keeping headroom for graphics memory. Development hardware was a Ryzen 7 5800X and Radeon RX 7800 XT. Performance varies by scene, driver and hardware.

[Download the Windows beta](https://github.com/whogotlean/luckicharms/releases) · [Changes and attribution](CHANGES.md) · [Credits](CREDITS.md)

## Play

1. Extract the Windows release ZIP into a writable folder of its own. Keep it separate from other builds, which may use the same internal filenames. Use your own compatible game installation (build 1.0.2.1). No game, saves or personal shader caches are included.
2. In PowerShell in the extracted folder, set `$env:SUSPECT_NATIVE_GAME_DIR = 'X:\YourGameFolder'` for that session. Point it at the folder containing `game_scarlett_master.exe`. Run `.\luckicharms.exe`. The launcher also checks its own directory first.
3. Allow the initial preparation to finish. The launcher creates the Windows program locally in the adjacent `native` folder. Keep those generated files private. First visits to new scenes may still cause shader compilation pauses.
4. Open **F1** for settings. Frame generation remains optional. If needed, use `.\luckicharms.exe get-fsr` to request the upstream AMD runtime download.

### Console profiles in beta.3

A fresh profile starts with Series X at 3840x2160. Selecting Series S at first launch requests 1920x1080. Both request 60 FPS, hardware ray tracing, full textures and the game's own scaling. These are output targets. The 4K default can be demanding. Use F1 to adjust your settings, including frame generation. Existing settings.ini files are left in place. Switching consoles later keeps saved picture choices.

For a controlled comparison, Play-Console.ps1 selects Series X by default or takes -Console series-s. Its overrides apply to that launch, including disabling frame generation. See [native review](NATIVE-REVIEW.md) for limitations.

By default, this build uses `%LOCALAPPDATA%\luckicharms`. Existing SUSPECT_NATIVE environment overrides still take precedence. Keep separate backups of your own saves. The public launcher is unsigned. Check the SHA-256 against the release checksums.

## Console comparison runs

From a new build folder, use `.\Play-Console.ps1 -Console series-x -GameDir 'X:\YourGameFolder'` or substitute `series-s`. Add `-Preview` to print the preset without launching. The comparison pins 4K for X or 1080p for S, with full texture detail, stock draw distance and population, hardware RT, a 60 FPS cap and no generated frames. Each comparison stores its data separately in `review-profiles/series-s` or `review-profiles/series-x`. Use a fresh directory for a clean comparison. The ordinary launcher remains configurable. See [review notes](NATIVE-REVIEW.md) for limits and tests.

## Beta limitations

The public build has no active trainer. The optional built-in benchmark is unavailable because its upstream save is excluded. Some inherited labels and internal filenames still say Suspect. Hardware-specific visual issues, interpolation artifacts and frame drops are possible. No minimum frame rate is promised. For a bug report include hardware, driver version, settings and steps to reproduce. Remove private paths from logs and never upload game files or saves.

## Build from source

Use Windows x64, Rust 1.98.1 MSVC, Visual Studio C++ build tools with a Windows SDK, and PowerShell. Run `powershell -NoProfile -File .\Build-LuckiCharms.ps1` in the source root. The script builds the native library and maker first, then embeds both in the launcher. It fetches Microsoft Direct3D 12 Agility SDK 1.620.2 from NuGet and checks the package hash and runtime signature. To provide that package locally use `-AgilityPackage <path-to-nupkg>`. The executable lands in `target\public`. Do not distribute the build work folder.

## Credits and license

Based on [Suspect](https://github.com/DKSus17/Suspect), Darner and Hustler. See [CHANGES.md](CHANGES.md), [NOTICE.md](NOTICE.md), [CREDITS.md](CREDITS.md) and [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). The source is available under [GPL-3.0-or-later](LICENSE), subject to the included third-party notices. Microsoft's D3D12 runtime is distributed under its own terms in the release. All trademarks and artwork belong to their respective owners. This independent project has no official affiliation or endorsement.
