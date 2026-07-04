//
//  TrendingNFTItemModel.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 19/06/2026.
//

import Foundation

struct TrendingNFTItem: Identifiable, Equatable {
    let id: String
    let name: String
    let floorPrice: Float
    let currency: String
    let imageName: String
    let numberOfItems: Int
}

extension TrendingNFTItem {
    static let mockItems: [TrendingNFTItem] = [
        .init(
            id: "squid-games-guards",
            name: "Squid Games Guards",
            floorPrice: 0.30,
            currency: "ETH",
            imageName: "nft2",
            numberOfItems: 20
        ),
        .init(
            id: "asa-mitaka",
            name: "Asa Mitaka",
            floorPrice: 0.42,
            currency: "ETH",
            imageName: "nft4",
            numberOfItems: 16
        ),
        .init(
            id: "designer-bear",
            name: "Designer Bear",
            floorPrice: 0.26,
            currency: "ETH",
            imageName: "nft5",
            numberOfItems: 12
        )
    ]
}
