//
//  BuySheetViewItemModel.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 24/06/2026.
//

import Foundation
import SwiftUI

struct BuySheetViewItemModel: Identifiable {
    let id: String
    let name: String
    let description: String
    let imageName: String
    let backgroundColor: Color
    
    let onTapAction: (() -> Void)?
}


extension BuySheetViewItemModel {
    static func items() -> [BuySheetViewItemModel] {
        [
            BuySheetViewItemModel(
                id: "1",
                name: "Send",
                description: "Transfer tokens or collectibles to any Avalanche or other EVM addresses instantly.",
                imageName: "chevron.up.2",
                backgroundColor: .purple,
                onTapAction: nil
            ),
            BuySheetViewItemModel(
                id: "3",
                name: "Swap",
                description: "Swap tokens or collectibles across supported Avalanche and any other EVM networks.",
                imageName: "rectangle.2.swap",
                backgroundColor: .accent,
                onTapAction: nil
            ),
            BuySheetViewItemModel(
                id: "2",
                name: "Receive",
                description: "Receive crypto tokens or collectibles from any Avalanche or other EVM addresses.",
                imageName: "chevron.down.2",
                backgroundColor: .green,
                onTapAction: nil
            ),
            BuySheetViewItemModel(
                id: "4",
                name: "Buy",
                description: "Buy tokens or collectibles with supported payments across Avalanche and other EVM.",
                imageName: "bag.fill.badge.plus",
                backgroundColor: .brown,
                onTapAction: nil
            )
        ]
    }
}
