//
//  OpenSeaNFTModel.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 01/07/2026.
//

import Foundation

struct OpenSeaNFTResponse: Codable {
    let nft: OpenSeaNFT
}

struct OpenSeaNFT: Codable, Identifiable {
    let identifier: String
    let collection: String
    let contract: String
    let tokenStandard: String
    let name: String
    let description: String
    let imageURL: String
    let displayImageURL: String
    let displayAnimationURL: String
    let metadataURL: String
    let openseaURL: String
    let updatedAt: String
    let isDisabled: Bool
    let isNSFW: Bool
    let originalImageURL: String
    let originalAnimationURL: String
    let traits: [OpenSeaNFTTrait]
    let estimatedValueUSD: Double
    let animationURL: String
    let isSuspicious: Bool
    let creator: String
    let owners: [OpenSeaNFTOwner]
    let rarity: OpenSeaNFTRarity
    let subscription: OpenSeaNFTSubscription
    let agentBinding: OpenSeaNFTAgentBinding
    
    var id: String { "\(contract)-\(identifier)" }
    var shortCreator: String { creator.shortAddress }
    var displayImageName: String { displayImageURL.isEmpty ? imageURL : displayImageURL }
    var displayValueUSD: String { "$\(estimatedValueUSD.formatted(.number.precision(.fractionLength(2))))" }
    
    enum CodingKeys: String, CodingKey {
        case identifier
        case collection
        case contract
        case tokenStandard = "token_standard"
        case name
        case description
        case imageURL = "image_url"
        case displayImageURL = "display_image_url"
        case displayAnimationURL = "display_animation_url"
        case metadataURL = "metadata_url"
        case openseaURL = "opensea_url"
        case updatedAt = "updated_at"
        case isDisabled = "is_disabled"
        case isNSFW = "is_nsfw"
        case originalImageURL = "original_image_url"
        case originalAnimationURL = "original_animation_url"
        case traits
        case estimatedValueUSD = "estimated_value_usd"
        case animationURL = "animation_url"
        case isSuspicious = "is_suspicious"
        case creator
        case owners
        case rarity
        case subscription
        case agentBinding = "agent_binding"
    }
}

struct OpenSeaNFTTrait: Codable, Identifiable {
    let traitType: String
    let displayType: String
    let maxValue: String
    
    var id: String { "\(traitType)-\(displayType)-\(maxValue)" }
    
    enum CodingKeys: String, CodingKey {
        case traitType = "trait_type"
        case displayType = "display_type"
        case maxValue = "max_value"
    }
}

struct OpenSeaNFTOwner: Codable, Identifiable {
    let address: String
    let quantity: Int
    let quantityString: String
    
    var id: String { address }
    var shortAddress: String { address.shortAddress }
    
    enum CodingKeys: String, CodingKey {
        case address
        case quantity
        case quantityString = "quantity_string"
    }
}

struct OpenSeaNFTRarity: Codable {
    let strategyID: String
    let strategyVersion: String
    let rank: Int
    
    enum CodingKeys: String, CodingKey {
        case strategyID = "strategy_id"
        case strategyVersion = "strategy_version"
        case rank
    }
}

struct OpenSeaNFTSubscription: Codable {
    let expiresAt: String
    let isRenewable: Bool
    let isExpired: Bool
    
    enum CodingKeys: String, CodingKey {
        case expiresAt = "expires_at"
        case isRenewable = "is_renewable"
        case isExpired = "is_expired"
    }
}

struct OpenSeaNFTAgentBinding: Codable {
    let agentID: String
    let bindingContract: String
    let agent: OpenSeaNFTAgent
    let registeredBy: String
    
    enum CodingKeys: String, CodingKey {
        case agentID = "agent_id"
        case bindingContract = "binding_contract"
        case agent
        case registeredBy = "registered_by"
    }
}

struct OpenSeaNFTAgent: Codable {
    let chain: String
    let tokenID: String
    let contractAddress: String
    
    enum CodingKeys: String, CodingKey {
        case chain
        case tokenID = "token_id"
        case contractAddress = "contract_address"
    }
}

extension OpenSeaNFT {
    static var mockNFT: OpenSeaNFT {
        mockNFT(
            identifier: "42",
            name: "Loyals Alpha #42",
            collection: "loyals-alpha",
            imageName: "nft2"
        )
    }
    
    static func mockNFT(
        identifier: String,
        name: String,
        collection: String,
        imageName: String
    ) -> OpenSeaNFT {
        .init(
            identifier: identifier,
            collection: collection,
            contract: "0x7a25db2a6f4e4a2b6d1c9318f4f3a3e3f8e9f18a",
            tokenStandard: "erc721",
            name: name,
            description: "A membership collectible from the \(collection) collection with access to curated drops, collector rewards, and marketplace benefits.",
            imageURL: imageName,
            displayImageURL: imageName,
            displayAnimationURL: "",
            metadataURL: "https://metadata.loyals.xyz/42",
            openseaURL: "https://opensea.io/assets/avalanche/0x7a25db2a6f4e4a2b6d1c9318f4f3a3e3f8e9f18a/42",
            updatedAt: "2026-07-01T09:52:52.683Z",
            isDisabled: false,
            isNSFW: false,
            originalImageURL: "nft2",
            originalAnimationURL: "",
            traits: [
                .init(traitType: "Background", displayType: "string", maxValue: "Neon"),
                .init(traitType: "Tier", displayType: "string", maxValue: "Alpha"),
                .init(traitType: "Access", displayType: "string", maxValue: "Collector")
            ],
            estimatedValueUSD: 8614.08,
            animationURL: "",
            isSuspicious: false,
            creator: "0x35d4A9c86F63e3C7108B4E93623Bf05C13B9668b",
            owners: [
                .init(address: "0xcf541E1B518BBa321eE01Ff19AFcC32545aA36B1", quantity: 1, quantityString: "1")
            ],
            rarity: .init(strategyID: "openrarity", strategyVersion: "1.0", rank: 42),
            subscription: .init(
                expiresAt: "2026-07-01T09:52:52.683Z",
                isRenewable: true,
                isExpired: false
            ),
            agentBinding: .init(
                agentID: "agent-loyals-42",
                bindingContract: "0x2fA4D385dF4A9A78cA71A77057C85c318b4c4Dd0",
                agent: .init(
                    chain: "avalanche",
                    tokenID: "42",
                    contractAddress: "0x7a25db2a6f4e4a2b6d1c9318f4f3a3e3f8e9f18a"
                ),
                registeredBy: "0x35d4A9c86F63e3C7108B4E93623Bf05C13B9668b"
            )
        )
    }
}
