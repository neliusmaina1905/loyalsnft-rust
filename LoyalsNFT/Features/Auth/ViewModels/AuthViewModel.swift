//
//  AuthViewModel.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import Foundation
import Observation
import SwiftData
import PrivySDK

@MainActor
@Observable
final class AuthViewModel {
    enum Phase: Equatable {
        case loading
        case signedOut
        case signingIn
        case signedIn
        case offlineAuthenticated
        case error
    }

    var phase: Phase = .loading
    var session: LoyalsAuthSession?
    var errorMessage: String?

    var isAuthenticated: Bool {
        session != nil || phase == .offlineAuthenticated
    }

    @ObservationIgnored
    private let authService: PrivyAuthService

    @ObservationIgnored
    private var authStateTask: Task<Void, Never>?

    @ObservationIgnored
    private var hasBootstrapped = false

    init(authService: PrivyAuthService) {
        self.authService = authService
    }

    convenience init() {
        self.init(authService: PrivyAuthService())
    }

    deinit {
        authStateTask?.cancel()
    }

    func bootstrap(modelContext: ModelContext) async {
        guard !hasBootstrapped else { return }
        hasBootstrapped = true

        phase = .loading
        errorMessage = nil

        await handleAuthState(
            await authService.resolvedAuthState(),
            modelContext: modelContext
        )

        listenForAuthChanges(modelContext: modelContext)
    }

    func continueWithApple(modelContext: ModelContext) async {
        phase = .signingIn
        errorMessage = nil

        do {
            let session = try await authService.signInWithAppleAndPrepareWallet()
            self.session = session
            saveWallet(session, modelContext: modelContext)
            phase = .signedIn
        } catch {
            self.errorMessage = error.localizedDescription
            self.phase = .error
        }
    }

    func signOut() async {
        await authService.signOut()
        session = nil
        phase = .signedOut
    }

    private func listenForAuthChanges(modelContext: ModelContext) {
        authStateTask?.cancel()

        authStateTask = Task { @MainActor [weak self] in
            guard let self else { return }

            for await authState in authService.authStateStream {
                await self.handleAuthState(
                    authState,
                    modelContext: modelContext
                )
            }
        }
    }

    private func handleAuthState(
        _ authState: AuthState,
        modelContext: ModelContext
    ) async {
        switch authState {
        case .notReady:
            phase = .loading

        case .unauthenticated:
            session = nil
            phase = .signedOut

        case .authenticatedUnverified:
            phase = .offlineAuthenticated

        case .authenticated(let user):
            do {
                let session = try await authService.makeSession(for: user)
                self.session = session
                saveWallet(session, modelContext: modelContext)
                phase = .signedIn
            } catch {
                errorMessage = error.localizedDescription
                phase = .error
            }

        @unknown default:
            errorMessage = "Unsupported authentication state."
            phase = .error
        }
    }

    private func saveWallet(
        _ session: LoyalsAuthSession,
        modelContext: ModelContext
    ) {
        let walletId = "\(session.chainId):\(session.walletAddress.lowercased())"

        let descriptor = FetchDescriptor<WalletAccount>(
            predicate: #Predicate { wallet in
                wallet.id == walletId
            }
        )

        do {
            let existingWallets = try modelContext.fetch(descriptor)

            if let wallet = existingWallets.first {
                wallet.lastSeenAt = .now
                wallet.privyUserId = session.privyUserId
            } else {
                let wallet = WalletAccount(
                    privyUserId: session.privyUserId,
                    address: session.walletAddress,
                    chainId: session.chainId
                )

                modelContext.insert(wallet)
            }

            try modelContext.save()
        } catch {
            errorMessage = error.localizedDescription
        }
    }
}
