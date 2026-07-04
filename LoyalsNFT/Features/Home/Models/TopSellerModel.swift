//
//  TopSellerModel.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 15/06/2026.
//

import Foundation

struct TopSellerResponse: Codable {
    let collections: [TopSellerModel]
    let next: String?
}

struct TopSellerModel: Codable, Identifiable {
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
    let contracts: [TopSellerContract]
    
    var id: String { collection }
    var isVerified: Bool { safelistStatus == "verified" }
    var shortOwner: String { owner.shortAddress }
    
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
    }
}

struct TopSellerContract: Codable, Identifiable {
    let address: String
    let chain: String
    
    var id: String { "\(chain)-\(address)" }
}

extension TopSellerModel {
    static var mockSeller: TopSellerModel {
        .init(
            collection: "loyals-alpha",
            name: "Loyals Alpha",
            description: "A curated collector project for early Loyals members.",
            imageURL: "avax",
            bannerImageURL: "nft4",
            owner: "0x35d4A9c86F63e3C7108B4E93623Bf05C13B9668b",
            safelistStatus: "verified",
            category: "Collectibles",
            isDisabled: false,
            isNSFW: false,
            traitOffersEnabled: true,
            collectionOffersEnabled: true,
            openseaURL: "https://opensea.io/collection/loyals-alpha",
            projectURL: "https://loyals.xyz",
            wikiURL: "",
            discordURL: "https://discord.gg/loyals",
            telegramURL: "",
            twitterUsername: "loyalsnft",
            instagramUsername: "loyalsnft",
            contracts: [
                .init(address: "0x7a25db2a6f4e4a2b6d1c9318f4f3a3e3f8e9f18a", chain: "avalanche")
            ]
        )
    }
    
    static func mockSellers() -> [TopSellerModel] {
        [
            .mockSeller,
            .init(
                collection: "pixel-vault-pass",
                name: "Pixel Vault Pass",
                description: "Access passes for drops, bids, and private collector rooms.",
                imageURL: "AppIcon",
                bannerImageURL: "nft2",
                owner: "0xcf541E1B518BBa321eE01Ff19AFcC32545aA36B1",
                safelistStatus: "verified",
                category: "Memberships",
                isDisabled: false,
                isNSFW: false,
                traitOffersEnabled: false,
                collectionOffersEnabled: true,
                openseaURL: "https://opensea.io/collection/pixel-vault-pass",
                projectURL: "https://pixelvault.example",
                wikiURL: "",
                discordURL: "https://discord.gg/pixelvault",
                telegramURL: "",
                twitterUsername: "pixelvault",
                instagramUsername: "pixelvault",
                contracts: [
                    .init(address: "0x41fF35C4d7F52d08129D4fE57d099f98572cA660", chain: "ethereum")
                ]
            ),
            .init(
                collection: "avax-legends",
                name: "AVAX Legends",
                description: "High-signal trading cards from builders across the Avalanche ecosystem.",
                imageURL: "avax",
                bannerImageURL: "nft5",
                owner: "0x4df1a3194512F0fE3Ef1A78A6C588e5C95eD69fb",
                safelistStatus: "requested",
                category: "Trading Cards",
                isDisabled: false,
                isNSFW: false,
                traitOffersEnabled: true,
                collectionOffersEnabled: true,
                openseaURL: "https://opensea.io/collection/avax-legends",
                projectURL: "https://avaxlegends.example",
                wikiURL: "",
                discordURL: "",
                telegramURL: "https://t.me/avaxlegends",
                twitterUsername: "avaxlegends",
                instagramUsername: "avaxlegends",
                contracts: [
                    .init(address: "0x2fA4D385dF4A9A78cA71A77057C85c318b4c4Dd0", chain: "avalanche")
                ]
            )
        ]
    }
}

extension String {
    var shortAddress: String {
        guard count > 10 else { return self }
        return "\(prefix(6))...\(suffix(4))"
    }
}
