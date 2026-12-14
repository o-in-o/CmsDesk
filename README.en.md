# CmsDesk — Windows Macro Recorder

[Русский README](README.md) · [CmsDesk website](https://o-in-o.github.io/CmsDesk/)

CmsDesk is an open-source Windows app for recording and replaying mouse and keyboard actions. Edit a recording as a script or a flowchart, or write your own automation from scratch.

[Download CmsDesk.exe for Windows x64](https://github.com/o-in-o/CmsDesk/releases/latest/download/CmsDesk.exe). Run the executable directly.

## Record and replay a macro

1. Select **Record**, then perform the actions you want to capture in another window.
2. Select **Finish** to add the recorded mouse actions, keystrokes, and delays to the editor.
3. Return the target window to its starting state and press **F5** to replay the script. Keep the window in the same position if the script uses screen coordinates.

Use **Ctrl+Alt+F11** to start or finish recording from another window and **Ctrl+Alt+F8** to stop recording or replay.

You can check syntax before running a script, step through commands, inspect variables, and configure repeats and delays.

## Start with Windows

In the **Settings** menu, turn on **Start CmsDesk at Windows sign-in**. **Run the last script at Windows sign-in** also runs the last saved script you started from the editor, with the same repeats and interval. The menu shows the name of that script. The script waits at least 5 seconds before its first action, and Ctrl+Alt+F8 stops it. If an unsaved draft is recovered after a crash, the script does not run. CmsDesk shows startup as off when it is disabled in Task Manager.

## Use a Clickermann script

CmsDesk was inspired by Clickermann 4.13 and can open its `.cms` files. Compatibility depends on the commands in the script. Check the syntax before running an existing script and consult the [command compatibility table](docs/commands.md).

## Build from source

Use Rust 1.91 or later with the `x86_64-pc-windows-msvc` target, the MSVC x64 tools, and the Windows SDK.

```powershell
.\tools\build-native.ps1
```

The executable is written to `out/CmsDesk-Native/CmsDesk.exe`. Add `-Check` to check formatting and run Clippy and tests.

[Architecture (Russian)](docs/architecture.md) · [MIT License](LICENSE)
