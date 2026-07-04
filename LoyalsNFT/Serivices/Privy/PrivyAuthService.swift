//
//  PrivyAuthService.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import Foundation
import PrivySDK

final class PrivyAuthService {
    private let privy: Privy
    private let defaultChainId = 43114 // Avalanche C-Chain

    init(privy: Privy = LoyalsPrivy.shared) {
        self.privy = privy
    }

    func getAuthState() async -> AuthState {
        await privy.getAuthState()
    }

    var authStateStream: AsyncStream<AuthState> {
        privy.authStateStream
    }

    func resolvedAuthState(timeoutSeconds: UInt64 = 8) async -> AuthState {
        let deadline = Date().addingTimeInterval(TimeInterval(timeoutSeconds))

        while Date() < deadline {
            let authState = await getAuthState()

            if authState.isResolved {
                return authState
            }

            do {
                try await Task.sleep(for: .milliseconds(250))
            } catch {
                return .unauthenticated
            }
        }

        return .unauthenticated
    }

    func signInWithAppleAndPrepareWallet() async throws -> LoyalsAuthSession {
        let user = try await privy.oAuth.login(with: OAuthProvider.apple)
        return try await makeSession(for: user)
    }

    func makeSession(for user: PrivyUser) async throws -> LoyalsAuthSession {
        let wallet = try await resolveEmbeddedEthereumWallet(for: user)

        await wallet.provider.switchChain(
            chainId: defaultChainId,
            rpcUrl: nil
        )

        return LoyalsAuthSession(
            privyUserId: user.id,
            walletAddress: wallet.address,
            chainId: defaultChainId
        )
    }

    func signOut() async {
        guard let user = await privy.getUser() else {
            return
        }

        await user.logout()
    }

    private func resolveEmbeddedEthereumWallet(
        for user: PrivyUser
    ) async throws -> EmbeddedEthereumWallet {
        if let existingWallet = user.embeddedEthereumWallets.first {
            return existingWallet
        }

        return try await user.createEthereumWallet(
            allowAdditional: false
        )
    }
}

struct LoyalsAuthSession: Equatable {
    let privyUserId: String
    let walletAddress: String
    let chainId: Int

    var shortAddress: String {
        guard walletAddress.count > 12 else { return walletAddress }
        return "\(walletAddress.prefix(6))...\(walletAddress.suffix(4))"
    }
}

private extension AuthState {
    nonisolated var isResolved: Bool {
        switch self {
        case .notReady:
            return false
        default:
            return true
        }
    }
}
