//
//  NFTItemModel.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import Foundation
import SwiftData

@Model
final class NFTItem {
    @Attribute(.unique) var id: String

    var contractAddress: String
    var tokenId: String
    var chainId: Int
    var ownerAddress: String

    var name: String?
    var collectionName: String?
    var imageURL: String?
    var metadataURL: String?

    var cachedAt: Date
    var isFavorite: Bool

    init(
        contractAddress: String,
        tokenId: String,
        chainId: Int,
        ownerAddress: String,
        name: String? = nil,
        collectionName: String? = nil,
        imageURL: String? = nil,
        metadataURL: String? = nil,
        cachedAt: Date = .now,
        isFavorite: Bool = false
    ) {
        self.id = "\(chainId):\(contractAddress.lowercased()):\(tokenId)"
        self.contractAddress = contractAddress
        self.tokenId = tokenId
        self.chainId = chainId
        self.ownerAddress = ownerAddress
        self.name = name
        self.collectionName = collectionName
        self.imageURL = imageURL
        self.metadataURL = metadataURL
        self.cachedAt = cachedAt
        self.isFavorite = isFavorite
    }
}
