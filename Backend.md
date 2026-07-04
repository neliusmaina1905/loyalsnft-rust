# LoyalsNFT Backend Reference

This file documents the planned backend contract for the iOS app. The backend itself will live in another directory/repository. Keep this file in the iOS repo so UI agents can build screens, models, and API clients against the intended server shape.

## Current iOS Integration State

- The app already signs in with Apple through Privy and creates/reuses a Privy embedded EVM wallet.
- The default chain is Avalanche C-Chain: `43114`.
- The app stores local wallet records with SwiftData in `WalletAccount`.
- NFT gallery screens currently use mock/OpenSea-shaped data. The app has a local SwiftData `NFTItem` model, but no backend NFT fetch/sync service yet.
- Profile, gallery stats, notifications, favorites, watchlist, and marketplace data are currently UI placeholders or mock data.

## Backend Direction

Use:

- PostgreSQL for relational app data.
- JSONB for flexible NFT, listing, event, and notification metadata.
- Redis for hot cache and refresh coordination.
- Object storage such as S3 or Cloudflare R2 for avatars and banners.
- A CDN domain such as `https://cdn.loyals.app` for public media URLs.

MongoDB can work for flexible NFT documents, but PostgreSQL + JSONB is the better default for Loyals because wallet ownership, profiles, favorites, watchlists, notifications, device tokens, future community data, and marketplace activity are relational.

## Auth Model

Authenticated iOS requests should include the Privy auth token. The backend must verify the token before trusting `privyUserId`, wallet ownership, or profile update requests.

The primary identity relationship is:

```text
Privy user -> private user row -> user_wallets -> wallet -> public wallet profile
```

The public identity should be wallet-address based. The private user record should not be exposed except through authenticated `/me` responses.

## Endpoint Summary

| Area | Method | Path | iOS Usage |
| --- | --- | --- | --- |
| Auth | POST | `/api/v1/auth/sync` | Run after Privy Apple sign-in and embedded wallet creation. |
| Auth | GET | `/api/v1/me` | Refresh current account state on launch. |
| Profiles | GET | `/api/v1/profiles/:address` | Profile tab and public collector/owner views. |
| Profiles | PATCH | `/api/v1/profiles/:address` | Edit profile fields after ownership check. |
| Uploads | POST | `/api/v1/uploads/avatar/presign` | Get signed upload URL for avatar image. |
| Uploads | POST | `/api/v1/uploads/banner/presign` | Get signed upload URL for banner image. |
| Uploads | POST | `/api/v1/uploads/confirm` | Confirm uploaded media and create media asset row. |
| Wallet NFTs | GET | `/api/v1/wallets/:address/nfts` | Gallery tab NFT grid. |
| Wallet NFTs | POST | `/api/v1/wallets/:address/nfts/refresh` | Pull-to-refresh gallery. |
| Wallet NFTs | GET | `/api/v1/wallets/:address/collections` | Gallery collection filters. |
| NFTs | GET | `/api/v1/nfts/:chainId/:contractAddress/:tokenId` | NFT detail screen. |
| Collections | GET | `/api/v1/collections/:chainId/:contractAddress` | Collection detail screen. |
| Explore | GET | `/api/v1/explore/featured` | Featured collections in Explore. |
| Marketplace | GET | `/api/v1/marketplace/home` | Combined marketplace home payload. |
| Watchlist | GET | `/api/v1/me/watchlist` | Watchlist and alert settings. |
| Watchlist | POST | `/api/v1/me/watchlist/collections` | Watch collection alerts. |
| Watchlist | POST | `/api/v1/me/watchlist/nfts` | Watch NFT alerts. |
| Watchlist | DELETE | `/api/v1/me/watchlist/:id` | Remove watchlist item. |
| Favorites | GET | `/api/v1/me/favorites/nfts` | Favorited NFT list. |
| Favorites | POST | `/api/v1/me/favorites/nfts` | Favorite an NFT. |
| Favorites | DELETE | `/api/v1/me/favorites/nfts/:id` | Remove favorite. |
| Devices | POST | `/api/v1/devices/register` | Register APNs device token. |
| Notifications | GET | `/api/v1/me/notifications` | Notification inbox. |
| Notifications | PATCH | `/api/v1/me/notifications/:id/read` | Mark notification read. |
| Notifications | GET | `/api/v1/me/notification-preferences` | Load notification preferences. |
| Notifications | PATCH | `/api/v1/me/notification-preferences` | Save notification preferences. |

## 1. Auth And Session Endpoints

### `POST /api/v1/auth/sync`

Runs after the user signs in with Apple through Privy and the app has an embedded wallet address.

Purpose:

- Tell the backend this Privy user exists.
- Tell the backend this wallet address belongs to this user.
- Create the public wallet profile if it does not exist.
- Return the current app state needed by the iOS shell.

Request:

```json
{
  "privyUserId": "did:privy:abc123",
  "walletAddress": "0x123...",
  "chainId": 43114,
  "walletType": "privy_embedded_evm"
}
```

Backend flow:

1. Verify the Privy auth token.
2. Create or update `users`.
3. Create or update `wallets`.
4. Link `users` to `wallets` through `user_wallets`.
5. Create default `wallet_profiles` row.
6. Return the user's current app state.

Response:

```json
{
  "user": {
    "id": "user_123"
  },
  "wallet": {
    "address": "0x123...",
    "chainId": 43114,
    "walletType": "privy_embedded_evm"
  },
  "profile": {
    "address": "0x123...",
    "displayName": null,
    "avatarUrl": null,
    "bannerUrl": null,
    "bio": null
  }
}
```

Tables touched: `users`, `wallets`, `user_wallets`, `wallet_profiles`.

### `GET /api/v1/me`

Returns the authenticated user's current backend state.

Used when the app launches or refreshes account state.

Response:

```json
{
  "wallet": {
    "address": "0x123...",
    "chainId": 43114
  },
  "profile": {
    "displayName": "Sylus",
    "avatarUrl": "https://cdn.loyals.app/avatar.png",
    "bannerUrl": "https://cdn.loyals.app/banner.png"
  },
  "stats": {
    "nftsOwned": 24,
    "collections": 8,
    "favorites": 3,
    "watchlist": 4
  },
  "entitlements": {
    "pro": false
  }
}
```

Tables read: `users`, `wallets`, `user_wallets`, `wallet_profiles`, `favorite_nfts`, `watchlist_items`, `wallet_nft_holdings`, `notification_preferences`.

## 2. Profile Endpoints

### `GET /api/v1/profiles/:address`

Fetches the public profile attached to a wallet address. Public auth is not required unless private fields are added later.

Response:

```json
{
  "address": "0x123...",
  "displayName": "Rocky Collector",
  "avatarUrl": "https://cdn.loyals.app/avatar.png",
  "bannerUrl": "https://cdn.loyals.app/banner.png",
  "bio": "Avalanche NFT collector",
  "websiteUrl": null,
  "xUrl": null,
  "stats": {
    "nftsOwned": 24,
    "collections": 8,
    "favorites": 3
  }
}
```

### `PATCH /api/v1/profiles/:address`

Updates the public profile for a wallet address. Auth is required, and the backend must verify the logged-in Privy user controls this address.

Request:

```json
{
  "displayName": "Sylus",
  "avatarUrl": "https://cdn.loyals.app/avatars/0x123.png",
  "bannerUrl": "https://cdn.loyals.app/banners/0x123.png",
  "bio": "Collecting Avalanche NFTs.",
  "websiteUrl": "https://loyals.app",
  "xUrl": "https://x.com/sylusabel1"
}
```

Backend checks:

1. Request is authenticated.
2. Privy user owns this wallet address.
3. Strings are safe and valid.
4. Avatar and banner URLs are from the approved storage/CDN.
5. Update `wallet_profiles`.
6. Clear Redis profile cache.

Tables touched: `wallet_profiles`, `user_wallets`, `wallets`, `media_assets`.

## 3. Upload Endpoints

Do not send image files through the API as base64 payloads. The iOS flow should be:

1. Ask backend for a signed upload URL.
2. Upload image directly to S3/R2.
3. Confirm upload with backend.
4. Update profile with the returned public URL.

### `POST /api/v1/uploads/avatar/presign`

Request:

```json
{
  "contentType": "image/png",
  "fileSize": 480000
}
```

Response:

```json
{
  "uploadUrl": "https://storage-upload-url...",
  "storageKey": "avatars/0x123/avatar_abc.png",
  "publicUrl": "https://cdn.loyals.app/avatars/0x123/avatar_abc.png",
  "expiresIn": 300
}
```

### `POST /api/v1/uploads/banner/presign`

Request:

```json
{
  "contentType": "image/jpeg",
  "fileSize": 1200000
}
```

Response:

```json
{
  "uploadUrl": "https://storage-upload-url...",
  "storageKey": "banners/0x123/banner_abc.jpg",
  "publicUrl": "https://cdn.loyals.app/banners/0x123/banner_abc.jpg",
  "expiresIn": 300
}
```

### `POST /api/v1/uploads/confirm`

Request:

```json
{
  "storageKey": "avatars/0x123/avatar_abc.png",
  "assetType": "avatar",
  "publicUrl": "https://cdn.loyals.app/avatars/0x123/avatar_abc.png"
}
```

Backend flow:

1. Check the storage key belongs to the authenticated wallet/user.
2. Optionally verify the file exists in object storage.
3. Store `media_assets`.
4. Return asset data.

## 4. Wallet NFT Endpoints

### `GET /api/v1/wallets/:address/nfts`

Example:

```text
GET /api/v1/wallets/0x123/nfts?chainId=43114&cursor=abc
```

Used by the Gallery tab.

Backend flow:

1. Check Redis cache.
2. If hot cache exists, return it.
3. If no hot cache, check Postgres cache.
4. If stale or missing, call Moralis.
5. Normalize NFT data.
6. Upsert into `nft_cache`.
7. Upsert into `wallet_nft_holdings`.
8. Return clean response.

Response:

```json
{
  "items": [
    {
      "id": "43114:0xabc:12",
      "chainId": 43114,
      "contractAddress": "0xabc",
      "tokenId": "12",
      "name": "Rocky #12",
      "description": "A collectible NFT.",
      "imageUrl": "https://...",
      "collectionName": "The Destructibles",
      "collectionAddress": "0xabc",
      "contractType": "ERC721",
      "possibleSpam": false,
      "verifiedCollection": true,
      "floorPrice": "1.2",
      "floorPriceUsd": "42.50"
    }
  ],
  "nextCursor": "..."
}
```

Tables touched: `nft_cache`, `wallet_nft_holdings`, `collection_cache`, optional `nft_traits`.

### `POST /api/v1/wallets/:address/nfts/refresh`

Used when the user pulls to refresh the Gallery tab.

Early development can refresh synchronously. Production should queue a refresh job and return current cached data or refresh status.

Async response:

```json
{
  "status": "refresh_queued",
  "message": "Refreshing wallet NFTs."
}
```

Synchronous response:

```json
{
  "status": "refreshed",
  "items": []
}
```

### `GET /api/v1/wallets/:address/collections`

Returns collections represented in a wallet. Used for Gallery filters.

Response:

```json
{
  "items": [
    {
      "chainId": 43114,
      "contractAddress": "0xabc",
      "name": "The Destructibles",
      "imageUrl": "https://...",
      "nftCount": 4,
      "floorPrice": "1.2",
      "verified": true
    }
  ]
}
```

Backend source: `wallet_nft_holdings` plus `collection_cache`, with Moralis collection endpoint fallback.

## 5. NFT And Collection Detail Endpoints

### `GET /api/v1/nfts/:chainId/:contractAddress/:tokenId`

Used by NFT Detail.

Response:

```json
{
  "id": "43114:0xabc:12",
  "chainId": 43114,
  "contractAddress": "0xabc",
  "tokenId": "12",
  "name": "Rocky the Destroyer",
  "description": "Part of The Destructibles.",
  "imageUrl": "https://...",
  "animationUrl": null,
  "collection": {
    "name": "The Destructibles",
    "contractAddress": "0xabc",
    "slug": "the-destructibles"
  },
  "traits": [
    {
      "traitType": "Mood",
      "value": "Playful"
    }
  ],
  "market": {
    "floorPrice": "1.2",
    "lastSalePrice": "0.9",
    "currency": "AVAX"
  }
}
```

Backend source: Postgres cache, Moralis metadata endpoint, and OpenSea listing/market data if needed.

### `GET /api/v1/collections/:chainId/:contractAddress`

Used by Collection Detail.

Response:

```json
{
  "chainId": 43114,
  "contractAddress": "0xabc",
  "name": "The Destructibles",
  "description": "A collection of destructive pet collectibles.",
  "imageUrl": "https://...",
  "bannerUrl": "https://...",
  "floorPrice": "1.2",
  "floorPriceUsd": "42.50",
  "totalSupply": 5000,
  "ownerCount": 1200,
  "volume": "9000",
  "source": "opensea"
}
```

Backend source: `collection_cache`, OpenSea, Moralis, and later manual featured data.

## 6. Explore And Marketplace Home Endpoints

### `GET /api/v1/explore/featured`

Example:

```text
GET /api/v1/explore/featured?chainId=43114
```

Used by Explore tab.

Response:

```json
{
  "items": [
    {
      "chainId": 43114,
      "contractAddress": "0xabc",
      "name": "The Destructibles",
      "imageUrl": "https://...",
      "bannerUrl": "https://...",
      "tagline": "Featured Avalanche collection",
      "floorPrice": "1.2",
      "isSponsored": false
    }
  ]
}
```

Tables: `featured_collections`, `collection_cache`.

Recommended `featured_collections` fields: `id`, `collection_cache_id`, `title`, `tagline`, `position`, `is_sponsored`, `starts_at`, `ends_at`, `created_at`.

### `GET /api/v1/marketplace/home`

Used by the Marketplace/Explore home screen so iOS does not need to call five endpoints on first load.

Response:

```json
{
  "featuredCollections": [],
  "recentListings": [],
  "recentSales": [],
  "watchedUpdates": [],
  "trendingCollections": []
}
```

Backend source: cached OpenSea data, cached Moralis data, `featured_collections`, `marketplace_activity_cache`, `marketplace_listings_cache`, `watchlist_items`.

## 7. Watchlist Endpoints

Favorites are lightweight UI preferences. Watchlists mean "notify me" or "track this."

### `GET /api/v1/me/watchlist`

Response:

```json
{
  "items": [
    {
      "id": "watch_123",
      "type": "collection",
      "chainId": 43114,
      "contractAddress": "0xabc",
      "name": "The Destructibles",
      "imageUrl": "https://...",
      "eventTypes": ["listing_created", "sale", "floor_change"],
      "thresholdPrice": "1.0",
      "currency": "AVAX"
    }
  ]
}
```

### `POST /api/v1/me/watchlist/collections`

Request:

```json
{
  "chainId": 43114,
  "contractAddress": "0xabc",
  "eventTypes": ["listing_created", "sale", "floor_change"],
  "thresholdPrice": "1.0",
  "currency": "AVAX"
}
```

Backend flow:

1. Verify authenticated wallet.
2. Ensure collection exists in `collection_cache`.
3. Insert watchlist item.
4. Start monitoring events through jobs or OpenSea Stream if needed.

### `POST /api/v1/me/watchlist/nfts`

Request:

```json
{
  "chainId": 43114,
  "contractAddress": "0xabc",
  "tokenId": "12",
  "eventTypes": ["listing_created", "sale"]
}
```

### `DELETE /api/v1/me/watchlist/:id`

Backend flow:

1. Verify ownership of watchlist item.
2. Delete row.
3. Stop matching that rule for future notifications.

## 8. Favorite Endpoints

### `GET /api/v1/me/favorites/nfts`

Response:

```json
{
  "items": [
    {
      "favoriteId": "fav_123",
      "nft": {
        "chainId": 43114,
        "contractAddress": "0xabc",
        "tokenId": "12",
        "name": "Rocky #12",
        "imageUrl": "https://..."
      }
    }
  ]
}
```

### `POST /api/v1/me/favorites/nfts`

Request:

```json
{
  "chainId": 43114,
  "contractAddress": "0xabc",
  "tokenId": "12"
}
```

Backend flow:

1. Verify auth.
2. Ensure NFT exists in `nft_cache`, fetching if needed.
3. Insert favorite row.

### `DELETE /api/v1/me/favorites/nfts/:id`

Deletes a favorite NFT.

## 9. Device And Notification Endpoints

### `POST /api/v1/devices/register`

Registers an APNs token for the current device.

Request:

```json
{
  "deviceToken": "apns_token_here",
  "platform": "ios",
  "environment": "sandbox",
  "appVersion": "1.0.0",
  "deviceId": "generated-device-id"
}
```

Backend flow:

1. Link token to current user/wallet.
2. Mark previous duplicate token rows inactive if needed.
3. Store app version and environment.

### `GET /api/v1/me/notifications`

Examples:

```text
GET /api/v1/me/notifications
GET /api/v1/me/notifications?status=unread
```

Response:

```json
{
  "items": [
    {
      "id": "notif_123",
      "type": "watched_collection_listing",
      "category": "watchlist",
      "title": "New listing",
      "body": "The Destructibles has a new listing at 1.2 AVAX.",
      "status": "unread",
      "priority": "normal",
      "deepLink": "loyals://collection/43114/0xabc",
      "createdAt": "2026-07-01T12:00:00Z"
    }
  ]
}
```

### `PATCH /api/v1/me/notifications/:id/read`

Backend flow:

1. Verify notification belongs to current wallet.
2. Set `status = read`.
3. Set `read_at`.

### `GET /api/v1/me/notification-preferences`

Response:

```json
{
  "walletActivityEnabled": true,
  "marketplaceAlertsEnabled": true,
  "watchlistAlertsEnabled": true,
  "priceAlertsEnabled": true,
  "platformUpdatesEnabled": false,
  "securityAlertsEnabled": true,
  "pushEnabled": true,
  "inAppEnabled": true
}
```

### `PATCH /api/v1/me/notification-preferences`

Request:

```json
{
  "watchlistAlertsEnabled": true,
  "priceAlertsEnabled": false,
  "platformUpdatesEnabled": false
}
```

Backend flow:

1. Upsert preferences for wallet.
2. Future notification jobs respect these preferences.

## Minimal Tables

Start lean with:

- `users`
- `wallets`
- `user_wallets`
- `wallet_profiles`
- `media_assets`
- `nft_cache`
- `wallet_nft_holdings`
- `collection_cache`
- `watchlist_items`
- `favorite_nfts`
- `device_tokens`
- `notification_preferences`
- `notifications`

Add later:

- `marketplace_listings_cache`
- `marketplace_activity_cache`
- `transaction_intents`
- `communities`
- `community_contract_refs`
- gamification tables

## Suggested Implementation Order

1. `users`, `wallets`, and `user_wallets`.
2. `POST /api/v1/auth/sync`.
3. `wallet_profiles`.
4. Profile `GET` and `PATCH`.
5. Upload presign and confirm.
6. NFT gallery cache.
7. Wallet NFTs endpoint.
8. Collection cache.
9. Favorites.
10. Watchlist.
11. Notification preferences.
12. Notification inbox.
13. APNs device registration.

Do not start with marketplace home. Start with identity, gallery, and profiles because those are the foundation for the current iOS app.

## iOS Agent Guidance

When building UI or app services in this repo:

- Do not call Moralis or OpenSea directly from iOS for app-critical views. Use the Loyals backend contracts in this file.
- Keep Privy as the mobile auth/wallet provider, then sync the verified session through `/api/v1/auth/sync`.
- Treat wallet address + chain ID as the stable public identity key.
- Keep mock data available for previews, but isolate it from production API models and services.
- Build API DTOs to match this file, then map them into SwiftUI view state and SwiftData cache models.
- Use pull-to-refresh on Gallery with `POST /api/v1/wallets/:address/nfts/refresh`.
- Use the upload presign flow for avatar and banner changes.
- Avoid adding backend implementation files to this iOS repo unless explicitly requested.
