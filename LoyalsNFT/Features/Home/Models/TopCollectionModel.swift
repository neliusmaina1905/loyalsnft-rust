//
//  TopCollectionModel.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 16/06/2026.
//

import Foundation
struct TopCollectionModel: Codable, Identifiable {
    let id: String
    let itemIndex: Int
    let name: String
    let imageName: String
    let description: String
    let price: Float
    let currency: String
    let isSaved: Bool
}

extension TopCollectionModel {
    static var mockCollection: TopCollectionModel {
        .init(
            id: "1",
            itemIndex: 1,
            name: "CloneX",
            imageName: "nft3",
            description: "0xfc4...9bf",
            price: 26.95,
            currency: "ETH",
            isSaved: true
        )
    }

    static func mockCollections() -> [TopCollectionModel] {
        [
            .mockCollection,
            .init(
                id: "2",
                itemIndex: 2,
                name: "Rebels",
                imageName: "nft",
                description: "0x8a1...21e",
                price: 26.62,
                currency: "ETH",
                isSaved: false
            ),
            .init(
                id: "3",
                itemIndex: 3,
                name: "Gorilla Por Club",
                imageName: "nft2",
                description: "0x19c...60a",
                price: 26.24,
                currency: "ETH",
                isSaved: false
            ),
            .init(
                id: "4",
                itemIndex: 4,
                name: "Designer Bear",
                imageName: "nft3",
                description: "0xa7f...43d",
                price: 26.01,
                currency: "ETH",
                isSaved: true
            ),
            .init(
                id: "5",
                itemIndex: 5,
                name: "Wet Potato Brain",
                imageName: "AppLogo",
                description: "0xb31...88c",
                price: 25.79,
                currency: "ETH",
                isSaved: false
            ),
            .init(
                id: "6",
                itemIndex: 6,
                name: "Slumber 44",
                imageName: "nft",
                description: "0xb31...88c",
                price: 25.79,
                currency: "ETH",
                isSaved: false
            ),
            .init(
                id: "7",
                itemIndex: 7,
                name: "Extertensials",
                imageName: "nft2",
                description: "0xb31...88c",
                price: 25.79,
                currency: "ETH",
                isSaved: false
            ),
            .init(
                id: "8",
                itemIndex: 8,
                name: "Good Brain",
                imageName: "nft3",
                description: "0xb31...88c",
                price: 25.79,
                currency: "ETH",
                isSaved: false
            ),
        ]
    }
}

