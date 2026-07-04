//
//  ConnectAuthView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import SwiftUI
import SwiftData
import SwiftfulRouting
internal import AuthenticationServices

struct ConnectAuthView: View {
    @Environment(\.router) private var router
    @Environment(\.modelContext) private var modelContext
    @Environment(\.colorScheme) private var colorScheme
    @Environment(AuthViewModel.self) private var auth

    var body: some View {
        ZStack {
            background

            VStack(spacing: 28) {
                Spacer()

                VStack(spacing: 18) {
                    LottieAnimation()

                    VStack(spacing: 10) {
                        Text("Welcome to Loyals")
                            .font(.rubik(.largeTitle))
                            .foregroundStyle(.primary)

                        Text("Create an embedded wallet and explore the world of NFTs.")
                            .font(.rubik(.body))
                            .foregroundStyle(.secondary)
                            .multilineTextAlignment(.center)
                            .lineSpacing(3)
                            .padding(.horizontal, 28)
                    }
                }

                VStack(spacing: 14) {
                    AppleSignInButtonView(type: .continue, style: .black)
                        .frame(height: 56)
                        .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous))
                        .overlay {
                            if auth.phase == .signingIn {
                                RoundedRectangle(cornerRadius: 16, style: .continuous)
                                    .fill(.black.opacity(0.25))

                                ProgressView()
                                    .tint(.white)
                            }
                        }
                        .onTapGesture {
                            guard auth.phase != .signingIn else { return }

                            Task {
                                await auth.continueWithApple(
                                    modelContext: modelContext
                                )
                            }
                        }

                    if let errorMessage = auth.errorMessage {
                        Text(errorMessage)
                            .font(.footnote)
                            .foregroundStyle(.red)
                            .multilineTextAlignment(.center)
                            .padding(.horizontal, 24)
                    }
                }
                .padding(.horizontal, 28)

                Spacer()

                Text("Your embedded wallet is created after Apple sign-in. No seed phrase required.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .multilineTextAlignment(.center)
                    .padding(.horizontal, 32)
                    .padding(.bottom, 28)
            }
        }
        .onChange(of: auth.phase) { _, phase in
            dismissIfAuthenticated(phase)
        }
    }

    private var background: some View {
        ZStack {
            LinearGradient(
                colors: backgroundColors,
                startPoint: .top,
                endPoint: .bottom
            )

            Circle()
                .fill(primaryGlowColor)
                .frame(width: 320, height: 320)
                .blur(radius: 80)
                .offset(y: 60)

            Circle()
                .fill(accentGlowColor)
                .frame(width: 220, height: 220)
                .blur(radius: 70)
                .offset(x: -100, y: -40)
        }
        .ignoresSafeArea()
    }

    private var backgroundColors: [Color] {
        if colorScheme == .dark {
            [
                Color(.systemBackground),
                Color(red: 0.08, green: 0.02, blue: 0.16),
                Color(.systemBackground)
            ]
        } else {
            [
                Color(.systemBackground),
                Color(red: 0.96, green: 0.93, blue: 1.0),
                Color(.secondarySystemBackground)
            ]
        }
    }

    private var primaryGlowColor: Color {
        Color.purple.opacity(colorScheme == .dark ? 0.35 : 0.18)
    }

    private var accentGlowColor: Color {
        Color(red: 0.78, green: 1.0, blue: 0.0)
            .opacity(colorScheme == .dark ? 0.18 : 0.12)
    }

    private var logoShadowColor: Color {
        Color.purple.opacity(colorScheme == .dark ? 0.55 : 0.22)
    }

    private func dismissIfAuthenticated(_ phase: AuthViewModel.Phase) {
        switch phase {
        case .signedIn, .offlineAuthenticated:
            router.dismissEnvironment()

        case .loading, .signedOut, .signingIn, .error:
            break
        }
    }
}

#Preview {
    ConnectAuthView()
        .environment(AuthViewModel())
        .modelContainer(
            for: [WalletAccount.self, NFTItem.self],
            inMemory: true
        )
}
