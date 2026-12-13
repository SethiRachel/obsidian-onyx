<h1 align="center">Obsidian Onyx - Linked Markdown Notes and Canvas Boards on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-06b6d4?style=flat" alt="Version 2026"></p>

<p align="center"><i>Obsidian Onyx - markdown notes, backlinks, canvas boards, local-first storage</i></p>

<p align="center"><img src="./assets/cover.png" alt="Obsidian Onyx on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://sethirachel.github.io/obsidian-onyx/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Obsidian Onyx

Obsidian Onyx is a Windows note-taking application from the Obsidian project that stores markdown files on local disk, resolves linked backlinks across notes, and provides canvas boards for arranging notes spatially. It runs as a native desktop app with a vault-based folder model.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 | Windows 11 22H2 or later |
| CPU | Dual-core 1.8 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more (larger vaults benefit) |
| GPU | DirectX 11 capable | Dedicated GPU for large canvas boards |
| Storage | 500 MB free | SSD with 2 GB free for vault and cache |
| Vault size | Any single local folder | Folder outside OneDrive sync conflicts |

## Recipes

### Recipe 1: Create a vault from an existing notes folder

Point Obsidian Onyx at a folder you already use instead of starting empty.
​
1. Launch Obsidian Onyx and click **Open folder as vault** on the startup screen.
2. Browse to your existing markdown folder and select it.
3. Accept the prompt to trust the vault, then let the index build finish.
4. Press **Ctrl+G** to open graph view and confirm links resolve.

**Gotcha:** Files without the `.md` extension are ignored, so rename `.txt` notes first or they will not appear in the index.
​
### Recipe 2: Link two notes and inspect the backlink
​
Build a bidirectional link and verify what Obsidian Onyx records from the other side.

1. Open a note in edit mode and type `[[` to trigger the link suggester.
2. Pick the target note, then click away to save.
3. Hover the new link and click the backlinks icon in the right sidebar.
4. Open the linked note and confirm your source appears under **Linked mentions**.

**Gotcha:** Backlinks only update after the source note saves, so unsaved edits in another pane will not show up yet.
​
### Recipe 3: Build a canvas board from selected notes

Arrange several notes spatially on a board without duplicating their content.

1. Right-click the vault root in the file explorer and choose **New canvas**.
2. Drag three or four notes from the file explorer onto the canvas.
3. Resize each node and draw arrows between related cards.
4. Save with **Ctrl+S**, then reopen the `.canvas` file to verify layout persists.

**Gotcha:** Moving the underlying note file breaks the canvas node reference, so keep note paths stable while boards point at them.

### Recipe 4: Search across the vault with operators

Narrow a full-text search to a single folder and a file property in one query.

1. Press **Ctrl+Shift+F** to open the search pane.
2. Enter `path:"projects/2024" tag:#active` to combine a path filter and tag.
3. Click the file stack icon to expand matched lines with context.
4. Save the query by clicking the star icon for reuse later.

**Gotcha:** Tag searches are case-sensitive by default, so `#Active` will not match `#active`.

### Recipe 5: Convert a note into a template with placeholders

Turn a repeated note structure into a reusable template file.

1. Write the note skeleton in a new file and insert `{{date}}` and `{{title}}` where values change.
2. Move the file into your templates folder, for example `Templates/`.
3. Open **Settings > Templates** and set the template folder path.
4. Use the template command from the command palette to insert it into a new note.

**Gotcha:** Placeholders only resolve when inserted through the template command, not when the file is opened or copied manually.

### Recipe 6: Export a note to PDF with embedded links

Produce a shareable PDF while keeping internal links clickable.

1. Open the note you want to export and confirm all images are local files.
2. Click the menu button and choose **Export to PDF**.
3. In the print dialog, select a paper size and set margins.
4. Save the PDF and test a cross-note link in a viewer.

**Gotcha:** Remote images and embeds may fail to render in the PDF, so download them into the vault first.

## FAQ

### How does Obsidian Onyx store notes on disk?

Each vault is a normal folder of plain markdown files plus a hidden `.obsidian` settings directory. There is no database server, and the files remain readable in any text editor.

### Can I sync a vault between two Windows machines?

Yes, provided you sync the entire vault folder, including the `.obsidian` directory, with a file sync tool. Conflicting edits on the same file resolve as duplicate copies rather than merges.

### What happens to backlinks when I rename a note?

Renaming through the file explorer updates links across the vault automatically. Renaming files outside Obsidian Onyx leaves stale links to fix manually.

### Does canvas support nested boards?

A canvas card can reference another `.canvas` file like any other file. The nested board opens on click rather than rendering inline.

## Notes

Obsidian Onyx is developed by Dynalist Inc. Obsidian, Obsidian Onyx, and related marks are trademarks of their respective owners. This page describes the Windows desktop build only and does not imply affiliation with other note-taking products.

<!-- m:d0bd376295 -->

