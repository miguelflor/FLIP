# 🎓 FLIP

**File List and Information Portal** - A modern desktop application for NOVA FCT students to access CLIP quickly and efficiently.

<div align="center">

![Tauri](https://img.shields.io/badge/Tauri-2.0-FFC131?style=for-the-badge&logo=tauri&logoColor=white)
![Vue.js](https://img.shields.io/badge/Vue.js-3-4FC08D?style=for-the-badge&logo=vue.js&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-007ACC?style=for-the-badge&logo=typescript&logoColor=white)
![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-38B2AC?style=for-the-badge&logo=tailwind-css&logoColor=white)

*Because accessing CLIP shouldn't require 20 clicks and 5 minutes of your time*

</div>

---

![FLIP Dashboard](dashboard.png)

---

## ✨ Features

### **Course Materials**
- Browse all your course files by semester/trimester, grouped by CLIP section
- Search files within a course or across every course whose files are loaded
- Choose in Settings which courses' file lists load ahead: the selected period's, all, or none
- See each file's date, size and uploader on hover
- Download a single file, or every file from a course as one ZIP (organized into folders by file type)

### **Weekly Schedule**
- Clean, color-coded weekly schedule view
- Show or hide the current semester's tests and exams on the schedule, hide the classes to see only the tests, and move between weeks
- Export the whole schedule as one calendar file (.ics) for Google Calendar, Outlook or Apple Calendar
- Export individual classes to Google Calendar
- Classes become weekly events that end with the semester
- Export the schedule as a PNG image
- Downloads and exports go to a folder you choose the first time, changeable in Settings

### **Evaluation Tests**
- See all of the current semester's evaluation tests right on the dashboard
- Date, time, course and rooms for each test at a glance
- Upcoming tests listed first, past ones greyed out at the bottom
- Flags tests you still need to enroll in

### **Cache**
- CLIP pages are cached locally so the app loads instantly
- Each page type has its own expiry: profile and photo 7 days, schedule and tests 1 day
- Course file lists are always fetched fresh, since CLIP's file links expire with the session
- The cache is an encrypted SQLCipher database whose key is kept in your OS keyring

### **Fast & Native**
- Desktop application built with Tauri, with a Rust backend
- Lightning-fast performance
- Cross-platform (Windows, macOS, Linux)
- Minimal memory footprint

### **Secure**
- Direct authentication with CLIP servers
- No data stored externally
- Optional "remember me" saves your login in the OS keyring (Windows Credential Manager, macOS Keychain, Secret Service on Linux)
- Automatically logs back in when the CLIP session expires
- Logging out forgets the saved login and clears the local cache
- Loads nothing from the internet but CLIP and FLIP's own GitHub releases (to check for updates): fonts are bundled with the app

### **Light & Dark Theme**
- Light, dark, or follow the system theme (in Settings), with accessible contrast

### **Portuguese & English**
- The app is in European Portuguese and English, following the system language or chosen in Settings

### **Automatic Updates**
- On launch, FLIP checks GitHub for a newer release and offers to install it and restart
- Updates are signed, and the app refuses one whose signature doesn't match

---

## 🛠️ Tech Stack

Built with modern, performant technologies:

- **Frontend**: Vue 3 + TypeScript + Tailwind CSS 4
- **Desktop**: Tauri 2 (Rust-based)
- **Build Tool**: Vite 8
- **Routing**: Vue Router

---

## Getting Started

### Download (Recommended)

Grab the latest pre-built installer for your OS from the most recent release — no toolchain required:

**[Download the latest release →](https://github.com/miguelflor/FLIP/releases/latest)**

[![Latest Release](https://img.shields.io/github/v/release/miguelflor/FLIP?style=for-the-badge&logo=github&label=Latest%20Release)](https://github.com/miguelflor/FLIP/releases/latest)

| OS | File to download |
|---|---|
| Windows (Intel/AMD) | `FLIP_<version>_x64-setup.exe` or `_x64_en-US.msi` |
| Windows (ARM) | `FLIP_<version>_arm64-setup.exe` or `_arm64_en-US.msi` |
| macOS (Apple Silicon) | `FLIP_<version>_aarch64.dmg` |
| macOS (Intel) | `FLIP_<version>_x64.dmg` |
| Linux (x86_64 / ARM64) | `.deb` (Debian/Ubuntu), `.rpm` (Fedora/openSUSE) or `.AppImage` (any distro) |

#### First launch

The installers aren't signed with a paid certificate yet, so your OS will warn you the first time:

- **Windows:** SmartScreen shows "Windows protected your PC". Click **More info → Run anyway**.
- **macOS:** macOS says FLIP can't be opened. Open **System Settings → Privacy & Security**, scroll down and click **Open Anyway**. If it instead says the app is *damaged*, run `xattr -cr /Applications/FLIP.app` in Terminal.
- **Linux:** for the AppImage, make it executable first: `chmod +x FLIP_*.AppImage`.

After that, FLIP updates itself: when a new version is out it offers to install it on launch. On Linux, updating a `.deb` or `.rpm` install asks for your password.

### Build from Source

#### Prerequisites

- [Node.js](https://nodejs.org/) (v20.19+ or v22.12+, required by Vite 8)
- [Rust](https://www.rust-lang.org/) (latest stable)
- The Tauri system dependencies for your OS (e.g. WebKitGTK on Linux): see the [Tauri prerequisites](https://tauri.app/start/prerequisites/)

#### Installation

1. **Clone the repository**
   ```bash
   git clone https://github.com/miguelflor/FLIP.git
   cd FLIP
   ```

2. **Install dependencies** (the root and the Vue app each have their own)
   ```bash
   npm install
   cd vue-app && npm install && cd ..
   ```

3. **Run in development mode**
   ```bash
   npm run tauri:dev
   ```

4. **Build for production**
   ```bash
   npm run tauri:build
   ```

   Installers will be created in `src-tauri/target/release/bundle/`

### Releasing

1. Bump the version to the same value in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`.
2. Tag and push: `git tag v0.4.0 && git push origin v0.4.0`. Tags with `-alpha`, `-beta` or `-rc` are published as prereleases. A prerelease tag (`v0.4.0-alpha`) keeps the plain version (`0.4.0`) in the files, because MSI installers only accept a numeric suffix (`0.4.0-1`).

The [release workflow](.github/workflows/release.yml) checks the tag against the versions, runs lint and tests, then builds for Windows, macOS and Linux (x64 and ARM64) and publishes the release.

To try the builds without releasing anything, run the workflow by hand (**Actions → Build and Release → Run workflow**) with *Publish* unticked. The installers are attached to the run instead.

Published releases are also signed for the auto-updater, which needs the `TAURI_SIGNING_PRIVATE_KEY` repository secret (the contents of the private key file), plus `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` if the key has a password. Its public key is `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`. Keep the private key safe: if it's lost, installed apps can't take updates any more, and users must reinstall by hand. Installed apps update from the latest non-prerelease release, so prereleases never reach them.

To sign and notarize the macOS build, add these repository secrets (needs an Apple Developer account): `APPLE_CERTIFICATE` (base64 `.p12`), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD` (app-specific password) and `APPLE_TEAM_ID`. Without them the app is ad-hoc signed.

---

## 📁 Project Structure

```
FLIP/
├── vue-app/              # Vue 3 frontend application
│   ├── src/
│   │   ├── components/   # Reusable Vue components
│   │   ├── composables/  # Shared state and logic (student, theme, toasts, queries)
│   │   ├── views/        # Page components (Login, Dashboard, AppLayout)
│   │   ├── lib/          # Utilities and helpers
│   │   └── router/       # Vue Router configuration
│   └── dist/             # Production build output
├── src-tauri/            # Tauri backend (Rust)
│   ├── src/              # Rust source code (CLIP session, scraping, cache)
│   ├── config.json       # Runtime options (e.g. enable logging)
│   ├── tauri.conf.json   # Tauri app configuration
│   └── Cargo.toml        # Rust dependencies
└── package.json          # Root scripts and dependencies
```

---

## Why FLIP?

CLIP is slow and requires too many clicks to access basic information. FLIP solves this by:

- **Instant Access** - No more navigating through endless menus
- **Everything in One Place** - Schedule, upcoming tests and course files on one dashboard
- **One-Click Actions** - Download files or export schedules instantly
- **Native Performance** - Desktop app built with Rust for maximum speed
- **Modern UI** - Clean, intuitive interface with smooth animations
- **Always Available** - Quick access from your desktop

**Time Comparison:**
- **CLIP**: 2-5 minutes to check schedule, 20+ clicks, frequent timeouts
- **FLIP**: 5 seconds, one click, always works ✨


---

## 📝 Available Scripts

```bash
# Development
npm run tauri:dev      # Run Tauri with Vue dev server

# Production
npm run tauri:build          # Build desktop app for your OS
npm run tauri:build:windows  # Cross-compile a Windows build (x86_64-pc-windows-gnu, needs MinGW)

# Vue only (without Tauri)
cd vue-app
npm run dev           # Run Vue dev server (port 1420)
npm run build         # Type-check and build Vue app
npm run lint          # Lint with ESLint (lint:fix to auto-fix)
npm test              # Run the frontend tests (Vitest; test:watch to keep running)

# Backend
cd src-tauri
cargo test            # Run the backend tests
```

The Vue-only dev server shows the UI, but anything that talks to CLIP needs the Tauri backend.

---

## Contributing

Contributions are welcome! Feel free to:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

---

## ⚠️ Important Notes

- **Not affiliated with NOVA FCT** - This is a student-made improvement project
- **Credentials are secure** - Authentication happens directly with CLIP servers
- **No external storage** - All data comes from CLIP; it is only cached locally (encrypted) on your machine
- **Use responsibly** - Don't overload CLIP servers

---

## 📄 License

Licensed under the [GNU General Public License v3.0](LICENSE).

---

## 🙏 Acknowledgments

- Built with [Tauri](https://tauri.app/), [Vue.js](https://vuejs.org/), and [Tailwind CSS](https://tailwindcss.com/)
- Made with ❤️ by NOVA FCT students

---

<div align="center">

**FLIP - Because your time is valuable** ⚡

*Stop wasting time on CLIP's slow interface. Start using FLIP.*

</div>
