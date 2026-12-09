# TSM CN — WoW Auction Data Sync (App · Addon · Backend)

Syncs in-game auction house prices to a self-hosted server and feeds the aggregated
`AppData.lua` back to TradeSkillMaster — no TSM Desktop App required.

**Version:** App `1.2.4` · Addon `TSM_CNScan 2.0.0` · Backend `2.0.0`
**Last updated:** 2026-12-09

## Repositories

| Repo | Contents | URL |
|------|----------|-----|
| `tsm-cn-app` | Tauri desktop app (Vue 3 + Rust) | https://github.com/wietrade/tsm-cn-app |
| `tsm-cn-addon` | In-game addons (`TSM_CNScan` + third-party TSM) | https://github.com/wietrade/tsm-cn-addon |
| `tsm-cn-backend` | Node.js + SQLite server | https://github.com/wietrade/tsm-cn-backend |

## Endpoints

| Purpose | URL |
|---------|-----|
| API (upload scans / download AppData) | `https://api-tsmcn.nowhub.org` |
| App update manifest | `https://www3.nowhub.org/update.json` |
| Addon manifest (versions + downloads) | `https://www1.nowhub.org/addons.json` |
| Fallbacks | `https://wietrade.github.io/...` → self-hosted API |

## Features

**Desktop app**
- Server URL and API key are built in — nothing to fill in
- Multiple game directories with automatic flavour detection (`Wow.exe` / `WowClassic.exe` → retail / classic era / MoP / titan / TBC / forever)
- Addon detection with one-click install/update (download → sha256 verify → replace `Interface\AddOns\<addon>`)
- Automatic update checks on startup (app + addons), banner with "Download" / "Ignore"
- Theme (system / light / dark), close to tray, auto-sync interval, account detection, logs

**Addon (`TSM_CNScan`)**
- `/cnscan scan` scans the full auction house into `TSM_CNScanDB`
- Uploaded by the desktop app; requires `TradeSkillMaster` and `TradeSkillMaster_AppHelper` (third-party)

**Backend**
- `POST /api/v1/auction-scan`, `GET /api/v1/appdata`, `GET /api/v1/status`
- `GET /api/v1/addons/manifest`, `GET /addons/<file>`, `GET /api/v1/app/update`

## Quick Start (Users)

1. Download from [Releases](https://github.com/wietrade/tsm-cn-app/releases/latest) — Windows `.msi` / portable `.exe`, macOS `.dmg`
2. Open the app → **配置** → **浏览** → pick your `Wow.exe` or `WowClassic.exe`
3. If an addon shows "未安装", click **安装**
4. Run `/cnscan scan` in game once; the app syncs automatically
5. Prices show up in TSM

> Fully exit the game before updating addons — locked files cannot be replaced.

## Development

```bash
# App
cd app
npm install
npm run dev                 # Vite dev server (frontend only)
npx tauri dev               # full desktop app

$env:TSM_CN_API_KEY="<api-key>"   # inject at compile time
npx tauri build

# Backend
cd backend
npm test
npm start                   # needs .env: PORT / HOST / API_KEYS
```

**Build output**
- Windows: `src-tauri/target/release/tsm-cn-app.exe` + `bundle/msi/*.msi`
- macOS: `bundle/dmg/*.dmg`
- Linux: `bundle/appimage/*.AppImage`

## Releasing

| What | Steps |
|------|-------|
| App | bump version (`package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`) → commit → `git tag vX.Y.Z` + push → CI builds 3 platforms → create Release → bump `latest` in `app/docs/update.json` |
| Addon | zip `TSM_CNScan-X.Y.Z.zip` (top-level folder must be `TSM_CNScan/`) → put in `addon/docs/addons/` → update `latest` / `files` in `addon/docs/addons.json` |

Both JSON files are served by GitHub Pages (custom domains `www3` / `www1`) and take effect within a minute — no service restart needed.

## Project Structure

```
app/        Tauri desktop app (src/ Vue 3, src-tauri/ Rust, docs/ update manifest)
addon/      In-game addons + docs/ addon manifest
backend/    Node.js server (src/, test/, data/)
```

## Documentation

- [PROJECT_OVERVIEW.md](PROJECT_OVERVIEW.md) — Chinese overview of the whole project
- [PROJECT_STRUCTURE.md](PROJECT_STRUCTURE.md) — directory layout of the three repos
- [README.md](README.md) · [BUILD_GUIDE.md](BUILD_GUIDE.md) · [DEVELOPMENT.md](DEVELOPMENT.md) — app docs (this repo)
- [Addon README](https://github.com/wietrade/tsm-cn-addon/blob/main/README.md) · [PLUGIN_MODIFICATION_GUIDE.md](https://github.com/wietrade/tsm-cn-addon/blob/main/PLUGIN_MODIFICATION_GUIDE.md)
- [SERVER_DEPLOYMENT_TESTING.md](https://github.com/wietrade/tsm-cn-backend/blob/main/SERVER_DEPLOYMENT_TESTING.md) — backend repo
- `legacy/` — old push guides kept for history

## License

GPL-2.0 for our code (see [LICENSE](LICENSE)). `TradeSkillMaster*` addons are third-party
and remain under their own licenses; this project does not redistribute them.