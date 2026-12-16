# Changelog — Veiga's S3CC Splitter

## V2.0.1 — Maintenance release (2026-12-14)

**Release branch:** `main`

**Version:** `2.0.1` across the Tauri app and Rust workspace.

### Summary — changes since V2.0.0

A WinUI 3 consistency pass that standardizes the Splitter's interface on the shared Manager/Packer design, plus layout and list refinements.

### Added

- **Column headers above the resource list** ("Package" / "Categoria"), matching the Packer and Manager.
- **Startup message popup**, consistent with the Manager and Packer.

### Changed

- The right-hand column shows the **CC content category** (derived from the CASP ClothingType) as plain text, instead of the resource type (CASP/OBJD).
- **Resource rows show only the resource name**, at the Packer's list font size; the type (CASP/OBJD) and Type/Group lines left the list. The preview sidebar now follows the Packer's layout: name, resource type (CASP/OBJD) where the Packer shows the source, and the full **TGI** (replacing the old Instance line).
- **Version label moved above the social divider** and **removed from the title bar** — the title bar shows the app name only; the version stays in the OS window/taskbar title.
- **Standard geometry aligned with the Manager/Packer:** header height, search field (magnifier and placeholder), filter, checkbox column, header "select visible" control, mode tabs (no strip behind them), and general spacing.
- Theme button uses the palette icon.
- Sidebar runs full height with a fixed social row pinned to its bottom; footer button widths equalized; footer sits within the list width.
- Single-action dialogs no longer show a close "X".
- EA App theme accent kept blue (`#276AFC`).

### Fixed

- **Selected-row fill** matched to the Packer (white overlay at 8%, replacing the darker grey it used).
- **Row inset and spacing** corrected: the selected-row accent sits 8px from the list-card edge, and rows use 10px vertical spacing, matching the Packer.
- Focus outline (high-contrast), neutral disabled fill, and social-footer icon hover states unified with the Packer and Manager.
- Progress popup message sits at the start of the card, like the Packer, instead of near the middle.
- Category recognition no longer reads the file name: only the CASP ClothingType (s3pi BodyTypes) decides, so hair/makeup/clothing with "eye" in the title no longer land in Eyes; Scalp, Face, Shoes, FirstAccessory, EyeColor and pet types now classify correctly, including export folders.

### Improved

- The shared WinUI 3 standard (Fluent controls, fonts, radii, focus, density) is applied across the list box, rows, preview, headers and dividers, consistent with the Manager and Packer.

## V2.0.0 — Final release

**Release branch:** `main`

**Version:** `2.0.0` across the Tauri app and Rust workspace.

This changelog covers the features included in the final V2.0.0 release. Earlier development labels remain only as historical context.

### Summary — changes since Beta 2

Everything added after the Beta 2 prerelease, grouped:

- **New:** thumbnails in the Merger list; hover tooltips on the Merger buttons (PT/EN/ES); working s3pe-compatible compression ("Enable compression" was previously ignored), byte-identical to s3pe (112/112).
- **Fixed:** merging `.dbc` files no longer fails with a false "TGI conflict" on the DCCache catalog (`0x7672F0C5`); skins keep their DDS when split from a Splitter merge (names read from the manifest, textures taken from the TONE itself); "GLAM SKIN_Alien" is grouped with "GLAM SKIN" so 5 merged skins show as 5, not 6; the EA toddler body normal map is recognized as a default skin slot; the "Cancel operation" button no longer wraps.
- **Changed:** the language control matches S3CC Manager (12 px label, content-width button, arrow 8 px after the code).
- **Improved:** smaller executables (LTO, stripped symbols), a 2.8 KB icon-font subset, and removal of unused functions and dependencies.
- **Removed:** the "Beta" label across the title, versions, artifact names and tag — this is the final V2.0.0; the `0x7672F0C5` catalog is also left out of merged output.

The dated sections below detail each change.

### DBC catalog no longer blocks merges (2026-12-06)

- **Fixed:** merging two `.dbc` files no longer fails with a false "TGI conflict" on resource `0x7672F0C5`. That resource is each DCCache file's own internal content index, so it always differs between files; it is now skipped during the merge and left out of the merged output, matching the legacy merger. Genuine conflicts between real resources are still reported.

### Merger tooltips and top bar polish (2026-12-06)

- **Added:** hover text on the Merger buttons (Add Packages, Merge Packages, Clear List and the remove button on each row), in English, Portuguese and Spanish.
- **Changed:** the language control now uses the same geometry as S3CC Manager: a 12px label, a button sized to its content and the arrow 8px after the language code.
- **Fixed:** the "Cancel operation" button no longer wraps onto two lines in Portuguese and Spanish.

### Skin splitting in merged packages (2026-12-06)

- **Skins keep their DDS when split from a Splitter merge.** Merged packages store each source's _KEY in the merge manifest (for Unmerge), so the resource names were missing and a skin tone's textures, found by name, were left out. Names are now read from the manifest too, and a tone's textures are also taken from the instances listed in the TONE itself, which works even without names.
- **Same title + suffix = same skin.** A tone whose title is another tone's title plus a suffix ("GLAM SKIN_Alien" next to "GLAM SKIN_custom_0/1") is grouped with it when they share textures, so 5 merged skins show as 5, not 6.
- Compression checked against a package saved by s3pe: all 112 compressed resources are byte-identical.

### Compression like s3pe and skin detection (2026-12-06)

- **"Enable compression" now works.** It used to be ignored. When it is on, clones/package exports compress every resource that would be written uncompressed (the rebuilt KEY and resources stored uncompressed in the source) with the same RefPack compressor s3pe uses for new or edited resources (s3pi `Tiger.DBPFCompression`, level 5), and record it in the index the same way (`0xFFFF`). Resources that are already compressed keep their original bytes, as s3pe does for unchanged resources; recompressing them would make the file larger.
- New `sims3_pack::refpack_compress` module with round-trip tests against the s3pi decompressor.
- Default skin replacements: the EA toddler body normal map (`puBody_n`, `0x19D137BA2DC4D6CF`) is now recognized as a default skin slot.

### Merger list thumbnails (2026-12-06)

- Each package in the Merger list shows its thumbnail, found the same way as the resource preview (CAS part, skin tone, object, pattern or face; then the game's thumbnail caches; then any thumbnail stored in the package). Thumbnails load a few at a time in the background and are cached; the default image is shown when none is found.

### Performance and cleanup (2026-12-05)

- **Smaller executables:** release builds use link-time optimization, one codegen unit and stripped symbols.
- **Smaller icon font:** Font Awesome (all icon fonts bundled for two arrows and four dialog symbols) replaced by "S3CC UI Icons", a subset of the same Font Awesome Free 6.7.2 fonts in `src/ui/icons.css` (identical rendering), shared with S3CC Packer.
- Removed three unused functions and the unused `sha2`, `generic-array` and `thiserror` dependencies of the package crates.

### WinUI 3 — padronização de geometria e controles (2026-10-22)

- Aplicada a camada compartilhada `src/winui3-strict.css` por último, seguindo a [geometria Microsoft Windows 11](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/geometry): **4 px** em controles/listas, **8 px** em overlays/dialogs, **0 px** em faces encaixadas.
- Revisadas sidebar, outer/content pane, listas, preview, botões, campos de busca, ComboBox, Theme/Idioma, menus, modais, mensagens, barra de progresso e scrollbars.
- Unificados tokens, tipografia/densidade e tratamento de estados hover/focus/pressed, mantendo as cores de cada tema, atalhos e funções de cada programa.
- Incluídos `src/winui3-strict.test.mjs`, `.github/workflows/winui3-strict-ui.yml` e `WINUI3_PARITY.md`.
- **Status:** aplicação e checagem estática; aprovação visual integral depende de inspeção em execução/Windows, DPI, acessibilidade, responsividade e testes de funções. Não representa migração para WinUI 3 nativo nem correção de bugs funcionais.

### Drop-zone instruction copy (2026-10-22)

- **Splitter:** "Selecione ou arraste um arquivo aqui".
- **Merger:** "Selecione ou arraste pastas ou arquivos aqui".
- Preserve the icon and the separate **`.package • .dbc`** format line under both instructions, including when switching between Portuguese, English, and Spanish.
- V2.0.0 keeps its established drop behavior; this is a wording/layout consistency change only, with no changes to package parsing or merging.
- Added regression coverage for all three language strings and the format-line DOM structure.

### Version metadata and file chooser (2026-10-22)

- User-facing title standardized to **Veiga's S3CC Splitter V2.0.0** for the final release.
- The final release is built from `main`; older development branches are retained as historical references.
- Native Splitter and Merger **Open** file dialog filter label changed from **Package** to **`*.package`**. Supported extensions remain `.package` and `.dbc`; source selection capabilities are otherwise unchanged.
- Application metadata and test expectations use **2.0.0** in npm, Tauri, and every Rust workspace crate. Portable packages identify **V2.0.0** and their platform.

### Improved — Manager WinUI 3 layout parity (2026-10-22)

- **Manager header consistency (2026-10-22):** renamed the localized Splitter welcome heading to **Packages para Separar** (PT/ES; **Packages to Split** in EN) and matched the Merger heading's primary text color and weight. Recentered the Theme icon/label and language control in the topbar; aligned their 16px/14px geometry and the 12px regular EN/ES/PT language menu with the latest Manager. The selected language option is hidden from the flyout and exposed through the trigger. PR #22.


- Unified the **language / EN-PT-ES abbreviation / theme** topbar geometry with the latest S3CC Manager reference (`MrDavidVeiga/S3CC-Manager`, `fix/canonical-category-folders-20261019`), including spacing, 14 px labels, Fluent control heights and 12/16 px icons.
- Matched the Manager **content filter ComboBox and name/Instance ID SearchBox** typography, colors, dimensions, dropdown radius and focus styling.
- Reused the Manager's **results list shell** (`manager-list-card` and `package-list` classes) with 18 px outer radius and 28 px fixed list-header spacing, without replacing the Splitter's resource virtualizer.
- Restored the Manager's **WinUI 3 native Fluent scrollbar** (12 px stable channel; 4 px resting thumb inset, 2 px on hover, 1 px when pressed) for resources, Merger inputs, preview and filter dropdown.
- Matched the main **content panel (outer)** border, corner radius, fill and padding beside the sidebar.
- Restyled **info / warning / error / success / confirmation dialogs** with Manager-style state icons, localized text layout, themed surfaces and centered 120 px action buttons, retaining the Splitter's existing modal keyboard behavior.
- Added UI parity regression tests; frontend test/build validation passed on both branches, and the WinUI browser visual smoke passed after correcting the initial 140 px modal-button mismatch to 120 px.
- **Scope:** visual, HTML and CSS parity only. No change to resource merge/export engines or claims about player-specific storage performance. See PRs [#19](https://github.com/MrDavidVeiga/veiga-s3cc-splitter/pull/19) and [#20](https://github.com/MrDavidVeiga/veiga-s3cc-splitter/pull/20).

### Added — Core Splitter, Merger, and reversible operations

- **Splitter** and **Merger** in the same desktop application, with distinct operating modes.
- Open, scan, and inspect supported .package/.dbc files for The Sims 3, with logical content grouping and resource details.
- Filter by content category, search by name or **Instance ID**, and select an item, a range (**Shift + click**), or the visible filtered result set.
- New scans begin with no resource selected; **Select All / Select None** operate only on currently visible results.
- Export selected content with associated resources where recognized, plus supported options for thumbnail inclusion, compression, and clone packages.
- Create merged packages from multiple inputs or supported dragged folders while avoiding identical TGI duplicates and **rejecting conflicting TGI data**.
- **Veiga Merge Manifest** retains original source filenames, recorded ownership, selected CASP/OBJD anchors, and per-source metadata needed for supported **Unmerge**.
- **Unmerge / Revert** reconstructs component packages from valid manifest-backed merges, including original names where recorded.
- **Remove from Merged** works for manifest-backed merges and also offers dependency-aware removal for packages without a valid Veiga manifest, with required backup protection.
- Differentiate **Duplicate**, **TGI Conflict**, and **Same Name** using logical resource relationships rather than relying only on names or shared dependencies.
- Present removal confirmation ratios (X/X) according to either manifest-backed source-package counts or non-manifest logical-item counts.

### Added — CLIP, poses, and PoseList support

- Recognize ordinary **CLIP** entries as **Clip**, not automatically as poses.
- Mark content as **Pose** only when a matching **PoseList XML explicitly references a CLIP resource** in the package.
- Treat a detected PoseList as a logical pose item and include linked CLIP resources, the matching S3SA registrar, and associated icon resources when present.
- Do **not** infer pose classification from a package filename or naming convention.
- When merging multiple PoseLists, combine unique **Pose** entries into one XML, retain a matching S3SA registrar, skip extraneous empty templates and deduplicate repeated CLIP keys.
- Preserve original PoseList XML and associated S3SA data in the Veiga Merge Manifest so Unmerge can restore original source packages instead of redistributing the consolidated XML.
- Support removal of the combined PoseList XML and registrar when a consolidated pose item is selected, retaining dependencies still needed by other content.
- The branch README reports *two experimental in-game checks* (Juniper registrar TEST_A and ROSELIPA registrar TEST_B), both showing 18 usable poses. This does not establish universal compatibility across all pose packs.

**Suggestion credit: GreatDaySimmer.** The original suggestion to **add pose support** came from **GreatDaySimmer**. Project implementation and subsequent test outcomes are separate from this suggestion credit; do not assign all pose engineering or gameplay tests to a person without a specific source.

### Added — Resource thumbnail fallback

- Prefer an embedded thumbnail linked to the selected resource whenever it is usable.
- When a normal resource lacks a package thumbnail, search supported game thumbnail-cache packages under the actual The Sims 3 user-data folder's Thumbnails directory — including localized folder names (Os Sims 3, Los Sims 3, Les Sims 3, Die Sims 3…) and Documents redirected to OneDrive, using the same discovery as S3CC Packer, with Documents/Electronic Arts/The Sims 3 kept as fallback: **CASThumbnails.package**, **ObjectThumbnails.package**, and **DownloadsThumbnails.package**.
- Try the most relevant cache first and identify candidates by Instance ID. If neither embedded nor external thumbnails match, the preview is unavailable or shows the interface's established llama fallback where applicable; no unrelated image should be treated as a match.

### Improved — Performance and user interface

- Use more efficient indexed access and memory-mapped package handling for scanning/preview where implemented, with virtualized resource lists and guarded expensive relationship analysis.
- Improve large-package scanning, export, and memory behavior, informed by real CC-library reports; progress messages remain visible during lengthy processing.
- WinUI 3-inspired themes and visual parity with the companion S3CC Manager (including localized theme labels, relevant indicators and EA App blue accent).
- Responsive English/Portuguese/Spanish interface, with **Theme / Tema** and **Idioma / Language** and PT/EN/ES codes sized consistently at **14 px** while retaining intended font-weight differences.
- Center status text and progress bar on the Splitter work surface **without a backing card**; display an animated progress marquee while the backend remains busy rather than only when it updates progress milestones.
- Center the Merger's empty-state message to align with the Splitter's initial message; restore the regular top-aligned list when sources are present.
- Standardize compact centered **Cancel / Remove / OK** dialog buttons around **120 px** and preserve usable layouts on narrow windows.
- Prioritize real thumbnail previews and keep the original llama image when an in-package visual fallback is necessary.
- Maintain themed dialogs, clearer duplicate/conflict indicators, content list actions, and keyboard interaction.

### Fixed or guarded — Integrity and reversibility

- **Duplicate detection:** avoid treating shared resources or the same displayed name as proof of duplicated CC; indicate unverified same-name cases separately.
- **TGI conflicts:** cancel ambiguous merges instead of silently choosing conflicting payload data.
- **Source ownership and names:** retain original package-name metadata for supported Unmerge workflows, following tester feedback about names changing or being lost.
- **Merge / Unmerge payload integrity:** read back each rebuilt TGI and compare its raw chunk bytes, compression metadata and `unknown2` against its source or manifest-preserved data before finalizing the file.
- **Removing merged content:** preserve resources still shared by retained items and use a verified bit-for-bit backup before replacing a non-manifest source.
- **PoseList reversal:** retain original XML/registrar resources needed for source reconstruction even when a consolidated, playable merged PoseList is produced.

### Known issues / open investigations

- **Skin replacement evidence — PARTIAL.** Splitter recognizes 38 adult/child EA skin texture TGIs from the supplied Cmar references and 15 EA TONE TGIs found in the installed game packages. Exact TONE matches are marked as default-replacement evidence; TONE IDs outside that compiled EA inventory are marked as probable non-default, and mixed IDs stay Unverified. This is resource-level evidence tied to the inspected EA inventory, not a guarantee for every game installation or every mixed skin package.
- **Reported gameplay lag — environment-specific.** The report was attributed to the player's game/storage performance, not demonstrated as a regression caused by this merger. Keep it separate from merger compatibility unless a same-machine, same-storage A/B comparison shows otherwise.
- **Catalog names — UNCONFIRMED CAUSE.** GreatDaySimmer observed some Build/Buy items without names or displaying source package filenames after unmerging through Splitter and merging with s3pe. The origin of this naming behavior has not been established.
- **Catalog names — validation gate:** reproduce the affected Build/Buy items from the same original packages, inspect their OBJD/STBL resources before and after each merge path, then confirm the displayed names in-game. An automated package-open check alone is insufficient.
- **Unmerge scope:** requires a valid Veiga Merge Manifest; non-manifest removal can preserve detectable shared resources but cannot reconstruct the exact original packages automatically.
- **Performance and content compatibility:** passing automated checks or opening a DBPF file does not by itself establish smooth gameplay or proper catalog labels. Keep original CC packages and test one merged variant at a time.

### Community contributions — specific credit for ideas, reports and tests

- **GreatDaySimmer (greatdaysimmer):**
  - **Suggested adding pose support** — including the impetus for the CLIP/PoseList work in this release.
  - Provided reports and test cases about original merged/unmerged package filenames and duplicate classification.
  - Shared real-world Merger/Unmerge testing.
  - Reported a gameplay slowdown later attributed to the player's game/storage conditions, plus Build/Buy catalog-name differences that remain under investigation.
- **Jacinda:** suggested **Shift + click** range selection and reported an export/Select All crash with hundreds of items.
- **quietlyshout:** reported large-export RAM usage and duplicate-name export problems; suggested more compact/resizable presentation and clearer duplicate indicators.
- **starshiphelix:** suggested **Instance ID** search for locating specific CC found through external tools.
- **Kitilith / sims3-rs:** upstream credit for the Sims 3 DBPF-reading foundation, separate from end-user feedback.

Names above credit the **specific suggestion, bug report, or test**, not exclusive implementation authorship. No contributor is assigned an unverified change.

### Builds, versioning, and history

- Earlier development snapshots used temporary labels and branches; those names are not part of the final V2.0.0 release.
- **V2.0.0** is the current final release and contains the integrated Splitter, Merger, CLIP/Pose List, and manifest-backed Unmerge features.
- **v1.0.0 (historical initial release):** desktop Splitter package opening, resource selection and export, supported previews, and early portable/release workflows.
- The release workflow builds eight Windows, Linux, and macOS targets. Each release ZIP includes its executable, README.txt, and LICENSE.txt.
- Older development branches remain for historical reference. New work starts from `main`.

### Documentation policy

- README.txt describes the released capabilities; RELEASE_V2.0.0.md records the platform package contents.
- Add each accepted change to this changelog with one of these statuses: **Added**, **Improved**, **Fixed**, **Known issue**, or **Experimental / pending**.
- Credit community members for suggestions, reports, or testing where identified by a source. Record the bug report separately from its eventual verified fix. Do not backdate undated historical changes.

