# LoyalsNFT Agent Guide

This repository is an iOS SwiftUI app for LoyalsNFT. Use this file as the shared operating guide for Claude, Codex, and other coding agents working in the project.

## Project Snapshot

- App target: `LoyalsNFT`
- Xcode project: `LoyalsNFT.xcodeproj`
- Main app entry: `LoyalsNFT/App/LoyalsNFTApp.swift`
- Backend contract reference: `Backend.md`
- UI framework: SwiftUI
- Persistence: SwiftData
- Navigation: SwiftfulRouting
- Authentication/wallet integration: Privy iOS SDK
- Image/loading and UI dependencies are resolved through Swift Package Manager in `LoyalsNFT.xcodeproj/project.xcworkspace/xcshareddata/swiftpm/Package.resolved`.

## Repository Layout

- `LoyalsNFT/App`: app bootstrap and root application setup.
- `LoyalsNFT/Features`: feature modules grouped by product area.
  - `Auth`
  - `Buy`
  - `Explore`
  - `Gallery`
  - `Home`
  - `NFTs`
  - `Onboarding`
  - `Profile`
  - `Tabs`
  - `Wallet`
- `LoyalsNFT/UI`: reusable views, constants, fonts, and shared UI components.
- `LoyalsNFT/Configs`: app configuration helpers.
- `LoyalsNFT/Serivices`: service integrations. Keep the existing folder spelling unless doing an intentional project-wide rename.
- `LoyalsNFT/Assets.xcassets`: images, icons, token art, app icon, and accent color.
- `LoyalsNFT/*.json`: bundled local animation or sample data assets.
- `Backend.md`: planned backend API and data contract for UI/API-client work. The backend implementation lives outside this repo.

## Backend Reference

Before building UI that depends on authentication sync, profiles, uploads, gallery NFTs, collections, marketplace data, favorites, watchlists, devices, or notifications, read `Backend.md`.

Important backend assumptions:

- The iOS app signs in with Privy, creates or reuses an embedded EVM wallet, then syncs to the backend with `POST /api/v1/auth/sync`.
- The primary chain is Avalanche C-Chain, `chainId` `43114`.
- The stable public identity is wallet address + chain ID.
- The planned backend stack is PostgreSQL + JSONB + Redis, with S3/R2-style object storage for avatar and banner uploads.
- The iOS app should call the Loyals backend for app data instead of calling Moralis/OpenSea directly from production UI.
- Do not add backend implementation files to this iOS repo unless explicitly requested.

## Build And Verification

Prefer Xcode's scheme-aware build tooling:

```sh
xcodebuild -project LoyalsNFT.xcodeproj -scheme LoyalsNFT -destination 'platform=iOS Simulator,name=iPhone 16' build
```

If the simulator name is unavailable, list destinations first:

```sh
xcodebuild -project LoyalsNFT.xcodeproj -scheme LoyalsNFT -showdestinations
```

Before considering code complete:

- Build the `LoyalsNFT` scheme when the change affects Swift, assets, entitlements, packages, or project settings.
- Run tests if a test target is added later.
- For UI changes, verify the affected screen in a simulator or SwiftUI preview when practical.
- Do not update `Package.resolved` or project settings unless the task requires dependency or target changes.

## Coding Conventions

- Match the existing SwiftUI-first style.
- Keep feature-specific views, models, and view models inside their feature folder.
- Put genuinely shared UI in `LoyalsNFT/UI/Components`.
- Put app-wide constants in `LoyalsNFT/UI/Constants`.
- Keep SwiftData models stable. Data model changes can affect persisted user data.
- Use `@State`, `@Environment`, `@Bindable`, and `@Observable` patterns consistently with nearby code.
- Keep previews working when adding or changing SwiftUI views.
- Prefer small, focused views over very large view bodies when complexity grows.
- Use existing assets and typography before adding new visual systems.

## Architecture Notes

- `LoyalsNFTApp` creates a SwiftData `ModelContainer` for `WalletAccount` and `NFTItem`, then injects it into the root view.
- `RootView` owns authentication bootstrapping and switches between splash, welcome, and the signed-in tab UI.
- `RootTabBarView` defines the main app tabs: Home, Explore, Buy, Gallery, and Profile.
- Privy configuration and auth code live under `Configs` and `Serivices/Privy`.

## Agent Guardrails

- Preserve user work. The repository may have uncommitted changes; inspect before editing and avoid reverting unrelated files.
- Keep changes scoped to the requested task.
- Do not commit, reset, rebase, or discard changes unless explicitly asked.
- Do not add secrets, API keys, private keys, provisioning profiles, or user-specific machine paths.
- Treat `Info.plist`, entitlements, signing settings, and bundle identifiers as sensitive project configuration.
- Avoid broad project-file edits. Xcode project changes are easy to make noisy; only touch `project.pbxproj` when necessary.
- Do not rename files or folders just to clean up spelling or organization unless the task asks for it.
- Keep generated assets out of the repo unless they are required app assets and intentionally referenced.

## Dependency Notes

Current SwiftPM dependencies include:

- `privy-ios`
- `SwiftfulRouting`
- `SwiftfulUI`
- `SwiftfulRecursiveUI`
- `SDWebImage`
- `SDWebImageSwiftUI`
- `dotlottie-ios`
- `hugeicons-swift`

When adding a dependency, prefer Swift Package Manager through Xcode and document why the dependency is needed.

## Product Context

LoyalsNFT appears to be a mobile NFT wallet/gallery and marketplace-style app with onboarding, authentication, token buying flow, NFT detail screens, profile, and gallery experiences. Preserve that product direction when making UI or navigation changes.
