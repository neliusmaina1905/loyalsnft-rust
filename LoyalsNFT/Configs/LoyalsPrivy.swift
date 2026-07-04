//
//  LoyalsPrivy.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import Foundation
import PrivySDK

enum LoyalsPrivy {
    static let shared: Privy = {
        let config = PrivyConfig(
            appId: Bundle.main.privyAppId,
            appClientId: Bundle.main.privyAppClientId,
            loggingConfig: .init(
                logLevel: .verbose
            )
        )

        return PrivySdk.initialize(config: config)
    }()
}
