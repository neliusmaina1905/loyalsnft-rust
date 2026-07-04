//
//  LiveBidModel.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 16/06/2026.
//

import Foundation

struct LiveBidModel: Codable, Identifiable {
    let id: String
    let name: String
    let image: String
    let description: String
    let floorPrice: Float
    let isBookmarked: Bool
    let deadline: Date
}

extension LiveBidModel {
    static var mockLiveBid: LiveBidModel {
        .init(id: "1",
              name: "LoyalNFT",
              image: "nft",
              description: "sylusabel",
              floorPrice: 0.36,
              isBookmarked: false,
              deadline: .now
              )
    }
    static func mockLiveBids() -> [LiveBidModel] {
        return [
            .mockLiveBid,
            .init(id: "2",
                  name: "LoyalNFT",
                  image: "nft2",
                  description: "sylusabel",
                  floorPrice: 0.36,
                  isBookmarked: false,
                  deadline: .now
                  ),
            .init(id: "3",
                  name: "LoyalNFT",
                  image: "nft3",
                  description: "sylusabel",
                  floorPrice: 0.36,
                  isBookmarked: false,
                  deadline: .now
                  )
            ]
    }
}
