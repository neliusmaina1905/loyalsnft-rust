//
//  WalletAccountModel.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import Foundation
import SwiftData

@Model
final class WalletAccount {
    @Attribute(.unique) var id: String

    var privyUserId: String
    var address: String
    var chainId: Int
    var namespace: String
    var walletType: String
    var createdAt: Date
    var lastSeenAt: Date

    init(
        privyUserId: String,
        address: String,
        chainId: Int,
        namespace: String = "eip155",
        walletType: String = "privy_embedded_evm",
        createdAt: Date = .now,
        lastSeenAt: Date = .now
    ) {
        self.id = "\(chainId):\(address.lowercased())"
        self.privyUserId = privyUserId
        self.address = address
        self.chainId = chainId
        self.namespace = namespace
        self.walletType = walletType
        self.createdAt = createdAt
        self.lastSeenAt = lastSeenAt
    }
}
