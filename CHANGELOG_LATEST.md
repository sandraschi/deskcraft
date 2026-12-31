# DeskCraft v0.3.1

**Pre-release**, because the README has no Implemented / Partial / Planned feature matrix yet.

## New in 0.3.1

- Fixed: Copy and paste work with other programs, and web links open in the browser. Before, neither did. Languages such as Japanese and Chinese show up properly.
- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app.
- Shared window library updated to craft-biz v0.3.13: clickable groups in the side bar, warning and error text that is readable on every skin, and AI keys kept in the system credential store instead of a plain text file.

## New in 0.3.0

- Window: eleven skins, and a tabbed Help Center with readable tables and links (craft-biz v0.3.7).
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

## Downloads (Windows x64)

- `deskcraft-0.3.1-setup.exe`: installer for your user account, no admin rights needed.
- `deskcraft-app.exe`: the desktop window.
- `deskcraft.exe`: command line and MCP server.
- `deskcraft-v0.3.1.mcpb`: extension for Claude Desktop.
- `deskcraft-0.3.1-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.
