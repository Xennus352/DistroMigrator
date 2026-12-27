# DistroMigrator website — design and development specification

**Prepared:** 3 December 2026  
**Product:** DistroMigrator  
**Website stack:** Next.js App Router, TypeScript, shadcn/ui, Tailwind CSS  
**Design reference:** [FyroDB](https://fyrodb.vercel.app/)  
**Deliverable:** A public product website with downloads and documentation.

## 1. Project goal and scope

Build a developer-focused website for the existing DistroMigrator desktop app. Visitors should understand the product, check whether their systems are supported, obtain a verified installer, and learn how to scan, export, import, and review a migration.

Use the reference's restrained technical presentation as inspiration. Write original DistroMigrator content and create original migration visuals. Do not copy FyroDB's logo, database illustration, benchmark data, source code, or wording.

This is a separate website project. The desktop application continues to use Tauri, Rust, React, and TypeScript. Next.js and shadcn/ui are for the website; this brief does not request a rewrite of the desktop app.

Suggested project location: a new `website/` directory beside the existing `desktop/` directory. Keep the desktop build and website build independent.

### Primary audience

- Windows users preparing to move software to another Windows or Linux machine.
- Linux users changing distributions or rebuilding a workstation.
- Developers who want a readable inventory of applications, tools, and selected configuration files.

### Primary visitor journey

1. Understand what DistroMigrator does.
2. Review platform and migration limitations.
3. Choose a published installer for the correct OS and architecture.
4. Follow the installation guide.
5. Scan and export on the source machine.
6. Import the Markdown backup on the target machine and review the package plan.

## 2. Product facts and current status

The following product facts were checked against the local desktop source and build records. Website features specified later are proposed implementation requirements, not features already built on a website.

### Implemented desktop functionality

- Detects the host OS, Linux distribution family, available package managers, and selected command-line tools.
- Scans supported package managers for installed software; explicit/user-installed package lists are used where the manager supports that distinction.
- Discovers selected configuration files through an allowlist and allows users to select additional files or folders.
- Exports a readable Markdown file with structured JSON blocks for reliable re-import.
- Imports that backup and previews package-manager commands before installation.
- Maps a limited set of package names between operating systems and Linux families.
- Leaves unknown Windows/Linux package mappings unselected for review.
- Streams package-installation progress within the desktop app.
- Provides requirement checks and optional requirement installation in Settings.
- Provides Windows Settings → Uninstall DistroMigrator, with confirmation and the installer-owned uninstaller.
- Contains a signed-update checking mechanism; a working published update feed must still be configured and verified for a release.

### Current build facts

- Local application version: `0.1.0`.
- Windows x64 setup EXE and Linux x64 DEB/RPM packages were built on 2 December 2026.
- The frontend production build and 19 Rust tests passed during validation.
- A live Arch Linux scan and Markdown export/import round trip were checked.
- Windows was cross-compiled and statically checked for its GUI subsystem, uninstall confirmation, DM icon resources, and runtime imports.
- The local installers are unsigned; they are not published application updates.
- Windows installation, startup, scanning, and uninstall still require testing on real Windows 10/11 systems.
- Building a DEB/RPM does not verify runtime compatibility with every Debian-, Fedora-, or SUSE-based release. The build host was Arch Linux.

These build checks are engineering information. Do not turn the test count into a marketing performance statistic.

### Public repository and publication status

Configured repository: [Xennus352/DistroMigrator](https://github.com/Xennus352/DistroMigrator).

During inspection, the public repository file listing exposed a license but not the desktop source tree, and a published installer release could not be verified. Recheck before implementing public source/download claims.

- A GitHub repository link is appropriate.
- A public source-code availability claim requires the actual source to be published.
- The repository has an MIT license; link to the real license rather than inventing legal text.
- Local OpenBot attachments and local filesystem paths are not public download URLs.
- Keep download URLs unset until their public assets have been published and verified.

### Accurate positioning

Use:

> DistroMigrator inventories your software, exports a Markdown backup, and helps you review compatible package installations on another machine.

Do not claim:

- Every application can move between Windows and Linux.
- Every Linux distribution or OS version is supported or tested.
- Application binaries, licenses, or an entire operating system are cloned.
- All configuration files are restored automatically.
- Detected runtime versions are automatically recreated exactly on another OS.
- The product is completely offline: package installation and update checking can use the network.
- The current local builds are signed, publicly released, or production-certified.

## 3. Reference design observations

The reference homepage uses a slim navigation bar, a two-column hero, large tight typography, a dark navy technical background, a faint grid, cyan/blue accents, and an original technical illustration. Lower sections present evidence, a code panel, documentation links, and a simple footer. Its documentation uses a left navigation sidebar, readable article column, right-hand contents navigation, search, and theme controls. See the inspected [homepage](https://fyrodb.vercel.app/) and [documentation page](https://fyrodb.vercel.app/docs/getting-started).

At the inspected desktop size, the main content was about 1,184 px wide, the header about 65 px high, and the hero heading about 85 px. Its CSS declares Inter and JetBrains Mono. These measurements describe that viewport, not fixed dimensions to copy at every screen size. The browser reported font-file loading failures, so exact font rendering was not fully verified.

### Adaptation for DistroMigrator

| Reference pattern | DistroMigrator implementation |
| --- | --- |
| Large split hero | Clear migration headline beside an original machine → Markdown → machine visual |
| Technical illustration | Windows/Linux devices, a Markdown file, and a review step |
| Benchmark content | Supported workflows, compatibility details, and the real desktop interface |
| Terminal panel | A readable Markdown backup preview and installation guidance |
| Documentation cards | Installation, scanning, restoring, and troubleshooting |
| Documentation shell | Sidebar, article, table of contents, search, and theme switch |

Do not invent benchmark numbers, download counts, customer logos, testimonials, or GitHub stars to fill the reference's evidence sections.

## 4. Website structure and navigation

### Main routes

| Route | Purpose |
| --- | --- |
| `/` | Product overview, workflow, compatibility summary, and download entry point |
| `/downloads` | Published installers, release status, checksums, and OS-specific guidance |
| `/compatibility` | Detailed scanner, migration, architecture, and package availability limits |
| `/docs` | Documentation introduction or redirect to the getting-started guide |
| `/docs/getting-started` | First migration walkthrough |
| `/docs/installation/windows` | Windows setup, WebView2, and uninstall instructions |
| `/docs/installation/linux` | Package formats, prerequisites, and distribution-specific notes |
| `/docs/scan-and-export` | Package inventory, selected files, warnings, and Markdown export |
| `/docs/import-and-restore` | Import, mappings, command review, and selected installation |
| `/docs/backup-format` | Schema v1 and the four machine-readable blocks |
| `/docs/package-managers` | Manager-specific behavior and privileges |
| `/docs/troubleshooting` | Scan failures, unsigned installers, missing prerequisites, and uninstall repair |
| `/changelog` | Verified public release notes and clearly separated development build notes |
| `/license` | License summary with a link to the actual repository license |

### Desktop navigation

- DM logo and DistroMigrator name → homepage.
- Get started → `/docs/getting-started`.
- Compatibility → `/compatibility`.
- Downloads → `/downloads`.
- What's new → `/changelog`.
- Search documentation control with `Ctrl+K` / `⌘K`.
- GitHub link and theme switch.

On mobile, use a shadcn `Sheet` for navigation. Keep the brand, menu button, and download entry point visible without horizontal overflow.

## 5. Homepage specification and draft copy

Keep the homepage compact and product-focused. Put detailed explanations in documentation. Use one main idea per section and consistent left/right edges.

### Section 1 — Hero

**Eyebrow:** `Windows + Linux · Markdown backups`

**H1:**

> Desktop app migration  
> for Windows and Linux.

**Supporting copy:**

> Scan installed packages, export a Markdown backup, and review compatible apps before installing them on another machine.

**Primary action:** `Download DistroMigrator` → `/downloads`.

**Secondary action:** `Read the guide` → `/docs/getting-started`.

**Supporting note:**

> Cross-OS installation depends on available packages. Review every migration plan.

**Hero visual:** An original, lightweight SVG composition showing source machine → Markdown backup → review → target machine. Use the DM logo, recognizable Windows/Linux symbols, and thin connection lines. Make both directions understandable without suggesting that all apps are interchangeable. The diagram is explanatory; it must not simulate a real scan or show invented package counts.

Use a faint CSS grid and a restrained cyan light field behind the illustration. The illustration remains legible without animation. Do not reuse the database-layer artwork from the reference.

If a clean, current desktop screenshot is available, it may replace the diagram as the hero's main visual. Do not use the previously reported scan-error screenshot as promotional product imagery.

### Section 2 — The migration workflow

**Heading:** `A readable backup, a reviewed install`

**Introduction:**

> Keep a software inventory you can inspect, then choose what belongs on the next machine.

Four concise steps:

1. **Scan your machine.** Read supported package inventories and choose configuration files.
2. **Export Markdown.** Keep the package list and selected file contents in one readable backup.
3. **Review the target.** Check mappings, warnings, and package-manager commands.
4. **Install selected apps.** Run the chosen package installations on the target OS.

Place a real, current app screenshot beside this explanation when one is available. Capture it with private paths and configuration values excluded. Until then, use the migration diagram rather than an empty screenshot frame or fictional success screen.

### Section 3 — Compatibility summary

**Heading:** `Windows and Linux package managers`

**Copy:**

> DistroMigrator works through the package managers available on each machine. Package names and app availability can change across systems.

Present a compact, factual manager list and link to `/compatibility`. Keep scanner support separate from availability of a tested installer. Do not use a strip of distro logos as proof of universal binary support.

**Action:** `Check compatibility` → `/compatibility`.

### Section 4 — Markdown backup preview

**Heading:** `A backup you can read`

**Copy:**

> Readable sections explain the inventory. Versioned JSON blocks preserve the data used during import.

Use a syntax-highlighted code panel styled with the same restraint as the reference's terminal block. Its toolbar provides a filename and copy button.

Display an explicitly labeled illustrative excerpt, not a fake result from the visitor's computer:

```markdown
# DistroMigrator backup

## System packages

### pacman

git, neovim

## Detected toolchains

## Selected configuration files
```

The panel is an excerpt, not an importable backup. Link to `/docs/backup-format` for the complete schema and real format details. Do not offer this excerpt as a working downloadable backup.

### Section 5 — Documentation and final action

**Heading:** `Your first migration`

Documentation links:

- **Install DistroMigrator** — Choose the correct package and check prerequisites.
- **Scan and export** — Build a readable inventory and choose configuration files.
- **Import and restore** — Review mappings and run selected installations.
- **Fix scan problems** — Understand warnings, missing managers, and uninstall repair.

Use four compact linked panels with clear hover and keyboard-focus states.

Final line:

> Prepare your next machine with a backup you can inspect.

Final primary action: `Download DistroMigrator` → `/downloads`.

### Footer

Include the DM brand, documentation, compatibility, downloads, changelog, GitHub, and actual license link. Use the current year automatically. Do not add invented contact details or an unconfirmed company name.

## 6. Downloads page and release handling

### Initial installer inventory

These files exist as local build artifacts. They must not appear as public downloads until their verified public URLs are supplied.

| Platform | Architecture | Local artifact | Public download state |
| --- | --- | --- | --- |
| Windows | x64 | `DistroMigrator_0.1.0_x64-setup.exe` | URL not yet verified |
| Linux, DEB format | x64 / amd64 | `DistroMigrator_0.1.0_amd64.deb` | URL not yet verified |
| Linux, RPM format | x86_64 | `DistroMigrator-0.1.0-1.x86_64.rpm` | URL not yet verified |

Do not display an MSI, AppImage, macOS, ARM, or 32-bit download unless that exact artifact exists and has been published.

### Required behavior

- Use an OS hint only to suggest an option; users can always select another OS manually.
- Do not automatically download anything or assume architecture from a user-agent string.
- Each available asset shows version, OS, architecture, format, file size, publication date, signing status, and SHA-256 checksum when verified.
- Keep copy-checksum controls separate from the file-download link.
- Show `Installers are not published yet` when the release catalog contains no public assets. Keep documentation accessible in that state.
- A homepage download action can still open `/downloads`; it must not point to a missing file.
- Do not fabricate GitHub release asset URLs from a filename alone.
- Separate an unsigned local/development build from a signed published release.
- Never instruct users to disable Windows security protections. Document signing status and installation requirements plainly.
- A broken release feed or missing asset must produce an honest unavailable state, not a successful download message.

### Data model

Keep one typed release catalog as the source of truth:

```typescript
type ArtifactFormat = "exe" | "msi" | "deb" | "rpm" | "appimage";

type DownloadArtifact = {
  id: string;
  platform: "windows" | "linux";
  architecture: "x64";
  format: ArtifactFormat;
  filename: string;
  availability: "local-only" | "published";
  url: string | null;
  sha256: string | null;
  sizeBytes: number | null;
  signing: "unsigned" | "signed" | "unknown";
};

type Release = {
  version: string;
  channel: "development" | "stable";
  publishedAt: string | null;
  notes: string[];
  artifacts: DownloadArtifact[];
};
```

Validate that a published asset has a verified HTTPS URL, a valid checksum when claimed, and positive file size when shown. Do not hardcode private local paths in browser bundles.

For the first implementation, maintain the catalog in the website repository. Optional future automation may read public GitHub Releases at build time, cache the result, and retain the last verified catalog on failure. Never expose a GitHub token in client-side code. Keep the website download catalog separate from the desktop updater's signed manifest requirements.

## 7. Compatibility information

### Scanner and restore families implemented in the desktop code

| System family | Native managers / stores | Important qualification |
| --- | --- | --- |
| Windows 10/11 target | WinGet, Scoop, Chocolatey | x64 build exists; real Windows runtime checks remain pending |
| Debian / Ubuntu and derivatives | APT/manual package inventory | Native scanner exists; local DEB runtime coverage is not universal |
| Arch and derivatives | Pacman; yay/paru detected for AUR workflows | Live Arch scan/export/import checked; do not imply all AUR packages are portable |
| Fedora / RHEL / Rocky / AlmaLinux | DNF family | Native scanner exists; enabled repositories and distro versions matter |
| openSUSE family | Zypper | Native scanner exists; repository availability matters |
| Alpine family | apk/world inventory | Scanner exists; Alpine/musl needs a suitable native GUI build |
| Cross-distro stores where available | Flatpak, Snap, Homebrew | Availability and installation permissions depend on the host |

Also explain:

- NixOS, Gentoo, Void, and Slackware do not currently have native system-package scanners/installers in this app.
- A glibc-built Linux package is not a universal Alpine/musl build.
- Detection of an OS or package manager is different from end-to-end runtime verification.
- Known aliases are a curated subset. For example, a known Git package ID may map to the target's package name, but the manager still determines whether it can be installed.
- Linux-to-Windows native-package mappings currently target WinGet; WinGet IDs must not be sent to Scoop or Chocolatey.
- Unknown cross-OS names are left unselected for review.
- Offline Windows inventory contains display names when manager scans return no packages. Those names are included in the backup but lack verified installation IDs.
- Windows, Linux, and architecture choices must be visible in documentation and on downloads.

## 8. Documentation content requirements

### Getting started

Write a complete desktop walkthrough: install → scan → choose files → export → transfer the `.md` file → import on the target → inspect mappings and commands → install selected packages.

Explain that users transfer the backup themselves. The website does not upload their inventory or remotely scan their computer.

### Windows installation and uninstall

- Use the published setup EXE when one is available.
- Explain WebView2 provisioning and that the bootstrapper may need network access.
- Explain the current unsigned-build status separately from the future signed release path.
- Document Settings → Uninstall DistroMigrator → confirmation → Windows uninstaller.
- The app closes after the uninstaller launches successfully; cancelling the app confirmation keeps it open.
- Windows can request administrator approval depending on the installation.
- Missing uninstall files or registration require repairing/reinstalling into the same location, then retrying.
- Backups and applications installed through migration are not intentionally removed by the app's uninstall action.

### Linux installation

Document DEB and RPM installation through the target distribution's package manager, with the actual published filename and verified package requirements. Check package metadata before publishing commands. List tested distro versions explicitly as testing is completed; do not infer them from a package extension.

Linux uninstall uses the system package manager. Only show additional formats once corresponding builds exist.

### Scan and export

Cover detected managers, user-installed versus complete inventories, manual file selection, filtering, warnings, and exporting a Markdown file. Explain that tool detection does not mean every global ecosystem package is separately inventoried.

Known configuration files are discovered through an allowlist. Source symlinks and common generated/cache directories are skipped. Individual configuration files over the current 2 MiB limit may be omitted; imports currently have a 16 MiB file limit. Recheck these constants if the app changes.

### Backup format

Explain schema version 1 and these exact markers:

- `distro-migrator:metadata`
- `distro-migrator:packages`
- `distro-migrator:tools`
- `distro-migrator:dotfiles`

The JSON blocks are the import source of truth. Human-readable package headings alone are not enough for restoration. Configuration contents can be UTF-8 or base64 encoded. Preserve markers and valid JSON when editing a real backup.

Do not upload real user configurations as documentation examples. A backup can contain private configuration values and should be stored appropriately.

### Import and restore

Cover source/target differences, manager detection, known mappings, unknown mappings, selection, command preview, permissions, installation progress, and failure details. Configuration content is backed up but currently applied manually. Existing installations are not removed by the package-restore flow.

### Troubleshooting

Include specific guidance for:

- WinGet scan timeouts and App Installer / manager availability.
- Offline Windows inventory without installable IDs.
- Missing managers, repository packages, or runtime dependencies.
- A package that exists on one OS but not the other.
- Invalid backup metadata, edited JSON, or oversized backups.
- Windows uninstall registration or missing uninstall files.
- Differences between a build check and real Windows/distro runtime testing.

Do not invent a DistroMigrator command-line interface. The current app is a desktop GUI.

## 9. Visual system

These are proposed DistroMigrator tokens, not an extracted copy of FyroDB's stylesheet.

### Color direction

| Token | Dark theme | Light theme | Purpose |
| --- | --- | --- | --- |
| Background | `#0B1019` | `#F7FAFC` | Page ground |
| Surface | `#111B29` | `#FFFFFF` | Code panels and contained UI |
| Raised surface | `#172335` | `#EDF4F8` | Hover and selected areas |
| Foreground | `#EDF3FC` | `#142235` | Primary text |
| Muted foreground | `#A5B5CB` | `#52657C` | Supporting copy |
| Border | `#29384D` | `#D7E3EB` | Quiet separators |
| Brand accent | `#38D8F6` | `#087791` | DM cyan, links, focus, diagram lines |
| Secondary accent | `#8A9EFF` | `#465BD6` | Limited secondary technical detail |

Check actual contrast for every text/background pairing. Map these through shadcn CSS variables; do not scatter unrelated hex values throughout components.

### Typography and spacing

- Use Inter for interface/body text and JetBrains Mono for code and technical labels. Self-host through the chosen Next.js font approach; do not hotlink the reference's font files.
- Desktop hero heading: approximately 64–88 px, responsive with `clamp()`; mobile: approximately 40–48 px.
- Heading line height: approximately 1.03–1.1, with moderate negative tracking.
- Body text: 16–18 px; hero support text: 18–20 px.
- Documentation text: 16–17 px with a 1.65–1.8 line height.
- Use a shared centered landing-page container around 1,200 px, with 20–24 px mobile gutters.
- Use a consistent 4/8 px spacing scale, thin separators, 8–12 px control radii, and restrained panel radii.
- Make the hero feel open and substantial. Avoid wrapping every paragraph in a card.

### Motion and interaction

Use CSS for normal hover, focus, and press feedback. A subtle, optional diagram line pulse is enough. Keep navigation and content readable without animation.

Avoid scroll-jacking, forced carousels, autoplay sound, exaggerated parallax, 3D tilt, and a heavy WebGL dependency for this initial site. Respect `prefers-reduced-motion`.

Theme preference should support system, dark, and light modes. Apply it before first paint to avoid a visible theme flash. Dark is the visual direction for the initial design preview; users retain control over their preferred theme.

## 10. shadcn/ui component plan

| Component | Use |
| --- | --- |
| `Button` | Primary downloads, guide links, and secondary actions |
| `Sheet` | Mobile site navigation and docs sidebar |
| `Command` + `Dialog` | Searchable documentation palette |
| `Tabs` | User-controlled OS installation guidance |
| `Table` | Compatibility and release information |
| `Badge` | Verified version/channel and artifact state |
| `Tooltip` | Icon-only controls and checksum affordances |
| `Separator` | Consistent navigation and section dividers |
| `ScrollArea` | Long documentation navigation when needed |
| `Alert` | Unavailable downloads, limitations, and installation notes |
| `DropdownMenu` | Theme mode choices |

Treat shadcn as reusable accessible primitives. Customize typography, spacing, borders, and brand tokens so the result does not look like a default admin dashboard. Use Lucide icons for interface controls and authentic product/OS marks where appropriate.

Do not add pricing, account menus, a billing dashboard, or a sign-up flow without a separate product requirement.

## 11. Technical architecture

### Required and supporting technologies

| Layer | Technology | Responsibility |
| --- | --- | --- |
| Framework | Next.js App Router | Routing, layouts, static generation, and metadata |
| Language | TypeScript, strict mode | Typed page content, docs, and download data |
| UI primitives | shadcn/ui | Accessible controls and shared components |
| Styling | Tailwind CSS | Responsive layout and theme tokens |
| UI runtime | React | Interactive controls within the Next.js app |
| Theme | `next-themes` | Persisted system/light/dark selection |
| Documentation | Local Markdown/MDX | Version-controlled documentation content |
| Code highlighting | Shiki, rendered during build/server rendering | Readable examples without a large client-side highlighter |
| Icons | Lucide React plus real DM/OS assets | Interface and platform recognition |
| Search | A generated local docs index | Fast documentation lookup without an account or external service |

Use the official [Next.js setup guide](https://nextjs.org/docs/app/getting-started/installation) and [shadcn Next.js integration](https://ui.shadcn.com/docs/installation/next) during implementation. Use mutually compatible stable package versions and commit the lockfile. Record the selected Node.js version and package manager. Do not assume the reference's internal framework was verified merely because its appearance is being used as inspiration.

### Rendering model

- Default to Server Components and statically generated content.
- Use Client Components only for theme controls, mobile navigation, docs search, tabs, and copy controls.
- Keep the initial release catalog local and typed; the initial website does not need a database, user accounts, or an authenticated API.
- Compile trusted local MDX. Never execute arbitrary remotely fetched MDX or visitor-uploaded backups as code.
- Generate a title/heading/description/URL search index at build time. Group results by guide and section, and show a clear no-results state.
- Generate documentation pages from a known content manifest. Missing slugs return the real 404 page.
- For a small docs collection, client-side text search is sufficient. Add a dedicated search engine only when content volume justifies it.

### Suggested directory structure

```text
website/
├── src/
│   ├── app/
│   │   ├── layout.tsx
│   │   ├── globals.css
│   │   ├── not-found.tsx
│   │   ├── sitemap.ts
│   │   ├── robots.ts
│   │   ├── (marketing)/
│   │   │   ├── page.tsx
│   │   │   ├── downloads/page.tsx
│   │   │   ├── compatibility/page.tsx
│   │   │   ├── changelog/page.tsx
│   │   │   └── license/page.tsx
│   │   └── docs/
│   │       ├── layout.tsx
│   │       └── [[...slug]]/page.tsx
│   ├── components/
│   │   ├── ui/
│   │   ├── site-header.tsx
│   │   ├── site-footer.tsx
│   │   ├── theme-provider.tsx
│   │   ├── theme-toggle.tsx
│   │   ├── migration-diagram.tsx
│   │   ├── download-options.tsx
│   │   ├── code-block.tsx
│   │   ├── copy-button.tsx
│   │   └── docs/
│   │       ├── sidebar.tsx
│   │       ├── table-of-contents.tsx
│   │       ├── search-dialog.tsx
│   │       └── mdx-components.tsx
│   └── lib/
│       ├── site.ts
│       ├── docs.ts
│       ├── navigation.ts
│       ├── releases.ts
│       └── utils.ts
├── content/docs/
├── public/
│   ├── brand/
│   ├── screenshots/
│   └── search-index.json
├── mdx-components.tsx
├── components.json
├── next.config.ts
├── package.json
└── pnpm-lock.yaml
```

If the chosen MDX setup uses the root `mdx-components.tsx` convention, use that single integration entry point and re-export presentation components from `src/components/docs/`; avoid maintaining two competing MDX component registries.

### Initial setup commands

Run these in the project parent directory during implementation, not inside the desktop application:

```bash
pnpm create next-app@latest website --ts --tailwind --eslint --app --src-dir --import-alias '@/*'
```

Then enter the newly created `website` directory and initialize the shared UI:

```bash
pnpm dlx shadcn@latest init
pnpm dlx shadcn@latest add button sheet command dialog tabs table badge tooltip separator scroll-area alert dropdown-menu
pnpm add next-themes lucide-react
```

Follow the selected Next.js/MDX integration's official instructions for the documentation dependencies and configuration. Include scripts for development, production build, TypeScript checking, linting, and the selected tests. Run ESLint directly through the package script; do not assume an old framework-specific lint command exists.

## 12. Documentation layout and interactions

### Desktop

Use a persistent site header with three content regions below it:

- Left sidebar: approximately 240–256 px, grouped documentation links, active-page indication.
- Article: approximately 680–800 px, comfortable typography, inline links, and highlighted code blocks.
- Right table of contents: approximately 200–240 px where space permits.

At narrower widths, remove the right column first. Replace the left sidebar with a sheet on mobile. Keep code blocks horizontally scrollable inside their own frame.

### Expected behavior

- Search opens through its button and `Ctrl+K` / `⌘K`.
- Escape closes dialogs; keyboard focus is trapped and restored appropriately.
- Search results navigate to real pages and heading anchors.
- Active sidebar links have semantic current-page state, not color alone.
- Heading anchors account for the sticky header.
- Long guides have previous/next links where a meaningful order exists.
- Copy controls announce success or failure and provide selectable text when clipboard access fails.
- Installation tabs change only after the visitor selects a tab.
- No newsletter, contact form, or other submission flow is required for the initial site.

## 13. Assets and brand requirements

### Existing assets

- Desktop logo source: `desktop/public/dm.png`.
- Desktop icon family: `desktop/src-tauri/icons/`, including the regenerated DM ICO/PNG assets.
- Existing Linux distribution marks: `desktop/public/`, including Arch, Debian, Ubuntu, Fedora, Kali, and Parrot assets.

Paths here are relative to the DistroMigrator project parent. Check usage rights and file quality before copying assets into the website.

The DM source image is rectangular and includes a light background. Preserve its aspect ratio; use a suitable contained brand tile rather than stretching it. A future transparent/vector wordmark can be supplied separately. Do not change the user's brand to the reference's brand.

### Assets needed before a polished public launch

- A clean current screenshot of scanning/exporting with no private data or error state.
- A clean restore-preview screenshot demonstrating review and warnings accurately.
- An original migration diagram if used in the hero.
- Responsive image variants and useful alt text for informative images.
- Website favicon, app icons, and an original Open Graph image using DM branding.

Use decorative SVGs with `aria-hidden`; keep essential workflow information in live text. Do not fabricate screenshots with fake completed installs or fake real-user data.

## 14. Responsive, accessible, and performance requirements

### Responsive checks

Verify at 390, 768, 1,024, 1,440, and 1,920 px widths. Include a narrow 320 px overflow check.

- Mobile hero stacks text before the visual.
- Navigation and documentation sheets remain keyboard accessible.
- Downloads remain understandable without a wide table.
- Tables and code blocks scroll within their containers rather than widening the page.
- All essential actions remain available without hover.
- Content height follows readability; avoid rigid viewport heights that clip translations, larger text, or smaller laptop screens.

### Accessibility

Target WCAG 2.2 AA practices: sufficient contrast, semantic landmarks, one page-level H1, ordered headings, visible focus, descriptive links, keyboard-operable controls, a skip link, labeled icon buttons, and reduced-motion support. Use comfortable touch targets, with a 44 px design target for primary controls.

Do not convey signing state, availability, active navigation, or warnings through color alone. Test both themes and 200% text zoom.

### Performance targets, not existing measurements

Aim for LCP ≤ 2.5 s, CLS ≤ 0.1, and INP ≤ 200 ms under an agreed representative measurement setup. Record actual results separately; do not display targets as achieved marketing statistics.

Use optimized images, explicit image dimensions, self-hosted fonts, static content, small client-side islands, and lazy loading for below-the-fold media. Avoid adding an animation framework solely for simple hover effects.

## 15. Metadata, privacy, and deployment

### SEO and discoverability

Draft homepage title: `DistroMigrator — Desktop app migration for Windows and Linux`.

Draft description:

> Scan installed software, export a readable Markdown backup, and review compatible package installations with DistroMigrator for Windows and Linux.

Provide unique metadata for each guide, canonical URLs after the real domain is selected, sitemap and robots files, and a branded social preview. Do not invent an official domain. Only include structured-data properties, prices, ratings, and availability that are actually supported by published product facts.

### Privacy

The initial website is informational. It does not request backups, configuration files, inventories, or sign-in credentials. Browser examples must not imply that the website can scan installed desktop applications.

Keep analytics optional and avoid adding third-party tracking by default. Any future telemetry or form collection needs its own disclosed behavior.

### Deployment plan

Prepare a production Next.js build suitable for a selected Next.js-capable host. The reference is on a Vercel URL, but this brief does not authorize deploying, connecting a domain, or publishing release files.

Decide between normal Next.js hosting and static export at implementation time. A static export must pre-generate every docs route and must not depend on request-time API routes or server-only release fetching. Keep all public URLs configurable so the site can move hosts.

Before publication, verify the actual installer URLs, checksums, license link, source availability, release status, screenshots, compatibility statements, and Windows runtime testing status.

## 16. Implementation sequence

1. Scaffold the separate website and configure TypeScript, Tailwind, shadcn, fonts, and theme tokens.
2. Build the shared header, footer, mobile navigation, and theme controls.
3. Implement the homepage with original migration artwork and truthful product copy.
4. Add the typed download catalog, its unavailable state, and the compatibility page.
5. Add the documentation shell, content manifest, MDX rendering, headings, and search index.
6. Write the installation, scan/export, restore, format, and troubleshooting guides.
7. Add verified changelog entries, licensing information, metadata, sitemap, and social assets.
8. Check keyboard access, both themes, responsive layouts, download integrity, and production builds.
9. Review the completed site and assets before a separately authorized publication step.

## 17. Acceptance criteria

- [ ] The implementation uses Next.js App Router, TypeScript, shadcn/ui, and Tailwind CSS.
- [ ] Website code is separate from the desktop application.
- [ ] The visual result follows the reference's technical clarity while using original DM branding and visuals.
- [ ] Every page and navigation route in the agreed scope exists or has an intentional documented redirect.
- [ ] The homepage explains scan → Markdown → review → selected install.
- [ ] Download controls use verified assets or an honest unavailable state.
- [ ] No local file path, fabricated release URL, absent package format, or fake public release is advertised.
- [ ] Compatibility distinguishes scanner implementation, binary format, app availability, and runtime testing.
- [ ] Manual configuration restoration and unknown mappings are explained.
- [ ] The Windows uninstall guide matches the actual Settings flow.
- [ ] Search, theme selection, mobile sheets, and copy controls work with keyboard and pointer input.
- [ ] Documentation examples are synthetic and clearly identified; no private configurations are exposed.
- [ ] Missing docs slugs and missing release data have tested failure states.
- [ ] No fake benchmarks, testimonials, usage statistics, or scan outcomes are present.
- [ ] Both themes and all target viewport sizes have been checked.
- [ ] Production build, TypeScript checks, and linting pass.
- [ ] Focused tests cover release-data validation, unavailable downloads, docs search, and important navigation.
- [ ] Public launch claims match verified source/release availability and actual OS testing.

## 18. Decisions and remaining publication inputs

Chosen for this brief: a separate marketing/download/documentation website, compact technical homepage, dark-first design preview with full theme control, local MDX, and a typed static release catalog.

Still needed before public publication:

- Verified public installer URLs and release status.
- Real Windows 10/11 install, startup, scan, and uninstall validation.
- Named Linux versions/architectures that have actually been runtime tested.
- Clean current application screenshots.
- Final public domain and hosting choice.
- Confirmation that the intended app source has been published if the site will describe it as publicly available source code.

These inputs do not block building the website shell and documentation. They do block presenting unverified public downloads and broad compatibility claims as established facts.

## 19. Sources and verification notes

### Inspected reference

- [FyroDB homepage](https://fyrodb.vercel.app/): inspected live for homepage structure and computed visual styles.
- [FyroDB documentation](https://fyrodb.vercel.app/docs/getting-started): inspected live for documentation navigation and column structure.

### Implementation documentation

- [Next.js installation and App Router setup](https://nextjs.org/docs/app/getting-started/installation).
- [shadcn/ui with Next.js](https://ui.shadcn.com/docs/installation/next).

### Product sources

- [Configured public DistroMigrator repository](https://github.com/Xennus352/DistroMigrator): checked for visible source/license/release information.
- Local `desktop/README.md` and `desktop/BUILD-RESULTS.md`.
- Local `desktop/src-tauri/src/models.rs`, `packages.rs`, `restore.rs`, `markdown.rs`, `installer.rs`, `system.rs`, and `uninstall.rs`.
- Local `desktop/src/features/settings/SettingsView.tsx` and the current installer artifacts.

The product facts in this specification come primarily from the local app implementation. The website architecture, visual tokens, page organization, draft copy, and acceptance criteria are proposed requirements. This document is the handoff brief; it does not mean a website has been implemented or published.
