//
//  OpenSeaCollectionModel.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 01/07/2026.
//

import Foundation

struct OpenSeaCollection: Codable, Identifiable {
    let collection: String
    let name: String
    let description: String
    let imageURL: String
    let bannerImageURL: String
    let owner: String
    let safelistStatus: String
    let category: String
    let isDisabled: Bool
    let isNSFW: Bool
    let traitOffersEnabled: Bool
    let collectionOffersEnabled: Bool
    let openseaURL: String
    let projectURL: String
    let wikiURL: String
    let discordURL: String
    let telegramURL: String
    let twitterUsername: String
    let instagramUsername: String
    let contracts: [OpenSeaContract]
    let editors: [String]
    let fees: [OpenSeaCollectionFee]
    let requiredZone: String
    let rarity: OpenSeaCollectionRarity
    let totalSupply: Int
    let uniqueItemCount: Int
    let createdDate: String
    let pricingCurrencies: OpenSeaPricingCurrencies
    
    var id: String { collection }
    var isVerified: Bool { safelistStatus == "verified" }
    var shortOwner: String { owner.shortAddress }
    var displaySupply: String { totalSupply.formatted() }
    var listingCurrencySymbol: String { pricingCurrencies.listingCurrency.symbol }
    var floorPrice: Float { Float(pricingCurrencies.listingCurrency.ethPrice) ?? 0 }
    
    enum CodingKeys: String, CodingKey {
        case collection
        case name
        case description
        case imageURL = "image_url"
        case bannerImageURL = "banner_image_url"
        case owner
        case safelistStatus = "safelist_status"
        case category
        case isDisabled = "is_disabled"
        case isNSFW = "is_nsfw"
        case traitOffersEnabled = "trait_offers_enabled"
        case collectionOffersEnabled = "collection_offers_enabled"
        case openseaURL = "opensea_url"
        case projectURL = "project_url"
        case wikiURL = "wiki_url"
        case discordURL = "discord_url"
        case telegramURL = "telegram_url"
        case twitterUsername = "twitter_username"
        case instagramUsername = "instagram_username"
        case contracts
        case editors
        case fees
        case requiredZone = "required_zone"
        case rarity
        case totalSupply = "total_supply"
        case uniqueItemCount = "unique_item_count"
        case createdDate = "created_date"
        case pricingCurrencies = "pricing_currencies"
    }
}

struct OpenSeaContract: Codable, Identifiable {
    let address: String
    let chain: String
    
    var id: String { "\(chain)-\(address)" }
}

struct OpenSeaCollectionFee: Codable, Identifiable {
    let fee: Double
    let recipient: String
    let required: Bool
    
    var id: String { "\(recipient)-\(fee)-\(required)" }
}

struct OpenSeaCollectionRarity: Codable {
    let calculatedAt: String
    let maxRank: Int
    let totalSupply: Int
    let strategyID: String
    let strategyVersion: String
    
    enum CodingKeys: String, CodingKey {
        case calculatedAt = "calculated_at"
        case maxRank = "max_rank"
        case totalSupply = "total_supply"
        case strategyID = "strategy_id"
        case strategyVersion = "strategy_version"
    }
}

struct OpenSeaPricingCurrencies: Codable {
    let listingCurrency: OpenSeaCurrency
    let offerCurrency: OpenSeaCurrency
    
    enum CodingKeys: String, CodingKey {
        case listingCurrency = "listing_currency"
        case offerCurrency = "offer_currency"
    }
}

struct OpenSeaCurrency: Codable {
    let symbol: String
    let address: String
    let chain: String
    let image: String
    let name: String
    let decimals: Int
    let ethPrice: String
    let usdPrice: String
    
    enum CodingKeys: String, CodingKey {
        case symbol
        case address
        case chain
        case image
        case name
        case decimals
        case ethPrice = "eth_price"
        case usdPrice = "usd_price"
    }
}

extension OpenSeaCollection {
    static var mockCollection: OpenSeaCollection {
        mockCollection(
            collection: "loyals-alpha",
            name: "Loyals Alpha",
            description: "A curated collector project for early Loyals members. Holders get access to project drops, collector spaces, and marketplace perks across the Loyals ecosystem.",
            imageURL: "avax",
            bannerImageURL: "nft",
            category: "Collectibles",
            totalSupply: 10000,
            uniqueItemCount: 7428,
            listingCurrency: .mockAVAX
        )
    }
    
    static let mockTopCollections: [OpenSeaCollection] = [
        mockCollection(
            collection: "clonex",
            name: "CloneX",
            description: "A featured collection currently ranked across the Loyals marketplace.",
            imageURL: "nft3",
            bannerImageURL: "nft3",
            category: "Collectibles",
            totalSupply: 10000,
            uniqueItemCount: 6402,
            listingCurrency: .mockETH
        ),
        mockCollection(
            collection: "rebels",
            name: "Rebels",
            description: "A collector project with active offers and strong marketplace activity.",
            imageURL: "nft",
            bannerImageURL: "nft",
            category: "Art",
            totalSupply: 8600,
            uniqueItemCount: 5214,
            listingCurrency: .mockETH
        ),
        mockCollection(
            collection: "gorilla-por-club",
            name: "Gorilla Por Club",
            description: "A high-signal avatar collection tracked by Loyals collectors.",
            imageURL: "nft2",
            bannerImageURL: "nft2",
            category: "PFPs",
            totalSupply: 7200,
            uniqueItemCount: 4811,
            listingCurrency: .mockETH
        ),
        mockCollection(
            collection: "designer-bear",
            name: "Designer Bear",
            description: "A playful collectible series with a strong floor and loyal holders.",
            imageURL: "nft3",
            bannerImageURL: "nft3",
            category: "Collectibles",
            totalSupply: 5000,
            uniqueItemCount: 3109,
            listingCurrency: .mockETH
        )
    ]
    
    static let mockTrendingCollections: [OpenSeaCollection] = [
        mockCollection(
            collection: "squid-games-guards",
            name: "Squid Games Guards",
            description: "A trending collection with highlighted items and active marketplace interest.",
            imageURL: "avax",
            bannerImageURL: "nft2",
            category: "Trending",
            totalSupply: 20,
            uniqueItemCount: 16,
            listingCurrency: .mockETH
        ),
        mockCollection(
            collection: "asa-mitaka",
            name: "Asa Mitaka",
            description: "A trending collector favorite moving through the Loyals marketplace.",
            imageURL: "avax",
            bannerImageURL: "nft",
            category: "Trending",
            totalSupply: 16,
            uniqueItemCount: 12,
            listingCurrency: .mockETH
        ),
        mockCollection(
            collection: "designer-bear-trending",
            name: "Designer Bear",
            description: "A fast-moving collection with new marketplace activity.",
            imageURL: "avax",
            bannerImageURL: "nft3",
            category: "Trending",
            totalSupply: 12,
            uniqueItemCount: 9,
            listingCurrency: .mockETH
        )
    ]
    
    private static func mockCollection(
        collection: String,
        name: String,
        description: String,
        imageURL: String,
        bannerImageURL: String,
        category: String,
        totalSupply: Int,
        uniqueItemCount: Int,
        listingCurrency: OpenSeaCurrency
    ) -> OpenSeaCollection {
        .init(
            collection: collection,
            name: name,
            description: description,
            imageURL: imageURL,
            bannerImageURL: bannerImageURL,
            owner: "0x35d4A9c86F63e3C7108B4E93623Bf05C13B9668b",
            safelistStatus: "verified",
            category: category,
            isDisabled: false,
            isNSFW: false,
            traitOffersEnabled: true,
            collectionOffersEnabled: true,
            openseaURL: "https://opensea.io/collection/\(collection)",
            projectURL: "https://loyals.xyz",
            wikiURL: "",
            discordURL: "https://discord.gg/loyals",
            telegramURL: "",
            twitterUsername: "loyalsnft",
            instagramUsername: "loyalsnft",
            contracts: [
                .init(address: "0x7a25db2a6f4e4a2b6d1c9318f4f3a3e3f8e9f18a", chain: "avalanche")
            ],
            editors: [
                "0x35d4A9c86F63e3C7108B4E93623Bf05C13B9668b"
            ],
            fees: [
                .init(fee: 2.5, recipient: "0x35d4A9c86F63e3C7108B4E93623Bf05C13B9668b", required: true)
            ],
            requiredZone: "",
            rarity: .init(
                calculatedAt: "2026-07-01T09:52:52.683Z",
                maxRank: totalSupply,
                totalSupply: totalSupply,
                strategyID: "openrarity",
                strategyVersion: "1.0"
            ),
            totalSupply: totalSupply,
            uniqueItemCount: uniqueItemCount,
            createdDate: "2026-07-01T09:52:52.683Z",
            pricingCurrencies: .init(
                listingCurrency: listingCurrency,
                offerCurrency: .mockETH
            )
        )
    }
}

extension OpenSeaCurrency {
    static var mockAVAX: OpenSeaCurrency {
        .init(
            symbol: "AVAX",
            address: "0x0000000000000000000000000000000000000000",
            chain: "avalanche",
            image: "avax",
            name: "Avalanche",
            decimals: 18,
            ethPrice: "0.30",
            usdPrice: "24.16"
        )
    }
    
    static var mockETH: OpenSeaCurrency {
        .init(
            symbol: "ETH",
            address: "0x0000000000000000000000000000000000000000",
            chain: "ethereum",
            image: "eth",
            name: "Ether",
            decimals: 18,
            ethPrice: "0.42",
            usdPrice: "3540.45"
        )
    }
}
