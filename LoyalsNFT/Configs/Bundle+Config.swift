//
//  Bundle+Config.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import Foundation

extension Bundle {
    var privyAppId: String {
        requiredString(for: "PRIVY_APP_ID")
    }

    var privyAppClientId: String {
        requiredString(for: "PRIVY_APP_CLIENT_ID")
    }
    //privy_app_secret_4MU25DexcQ2z4eXSRiPvchQ3wm1zLNjgMELD9ismAZdaw6wnhKuDbG9SJMxb495ZUBmdTyud7c1GUM5A6wE1G69e

    private func requiredString(for key: String) -> String {
        guard let value = object(forInfoDictionaryKey: key) as? String,
              !value.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        else {
            preconditionFailure("Missing required Info.plist value for \(key).")
        }

        return value
    }
}
