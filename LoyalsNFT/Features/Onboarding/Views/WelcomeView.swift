//
//  WelcomeView.swift
//  Loyals
//
//  Created by Sylus Abel on 14/06/2026.
//

import SwiftUI
import SwiftData
import SwiftfulRouting
import UIKit

struct WelcomeView: View {
    @Environment(\.router) private var router
    @Environment(\.modelContext) private var modelContext
    @Environment(\.colorScheme) private var colorScheme
    @Environment(AuthViewModel.self) private var auth

    @State private var logoVisible = false
    @State private var textVisible = false
    @State private var glowPulse = false
    @State private var sparklesVisible = false

    var body: some View {
        ZStack(alignment: .bottom) {
            backgroundLayer

            glowLayer

            bottomLogo
                .zIndex(1)

            VStack(spacing: 0) {
                headerSection
                    .padding(.top, 78)

                Spacer(minLength: 260)

                SwipeToStartButton {
                    onGetStarted()
                }
                .padding(.horizontal, 28)
                .padding(.bottom, 34)
            }
            .zIndex(2)
        }
        .onAppear {
            runIntroAnimation()
        }
    }

    private var backgroundLayer: some View {
        LinearGradient(
            colors: backgroundColors,
            startPoint: .top,
            endPoint: .bottom
        )
        .ignoresSafeArea()
    }

    private var glowLayer: some View {
        ZStack {
            Circle()
                .fill(primaryGlowColor)
                .frame(width: 320, height: 320)
                .blur(radius: 80)
                .scaleEffect(glowPulse ? 1.15 : 0.9)
                .opacity(glowPulse ? 0.9 : 0.55)
                .offset(y: 110)

            Circle()
                .fill(accentGlowColor)
                .frame(width: 220, height: 220)
                .blur(radius: 90)
                .offset(x: -90, y: 40)
        }
        .ignoresSafeArea()
        .animation(
            .easeInOut(duration: 2.4).repeatForever(autoreverses: true),
            value: glowPulse
        )
    }

    private var headerSection: some View {
        VStack(spacing: 14) {
            Text("Your Avalanche\nNFT Gallery")
                .font(.rubik(.largeTitle))
                .foregroundStyle(.primary)
                .multilineTextAlignment(.center)
                .lineSpacing(2)

            Text("Connect your wallet to view, organize, and enjoy your NFTs, passes, badges, and memberships.")
                .font(.rubik(.body))
                .foregroundStyle(.secondary)
                .multilineTextAlignment(.center)
                .lineSpacing(3)
                .padding(.horizontal, 28)
        }
        .opacity(textVisible ? 1 : 0)
        .offset(y: textVisible ? 0 : 18)
        .animation(.spring(response: 0.7, dampingFraction: 0.85), value: textVisible)
    }

    private var bottomLogo: some View {
        ZStack {
            ForEach(0..<8, id: \.self) { index in
                sparkle(index)
            }

            Image("AppLogo")
                .resizable()
                .scaledToFit()
                .frame(maxWidth: .infinity)
                .scaleEffect(logoVisible ? 1 : 0.82)
                .opacity(logoVisible ? 1 : 0)
                .offset(y: logoVisible ? 0 : 28)
                .shadow(color: logoShadowColor, radius: 32, x: 0, y: 18)
                .animation(.spring(response: 0.8, dampingFraction: 0.72), value: logoVisible)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)
        .padding(.horizontal, 8)
        .ignoresSafeArea(edges: .bottom)
    }

    private func sparkle(_ index: Int) -> some View {
        let positions: [(CGFloat, CGFloat)] = [
            (-120, -90),
            (110, -105),
            (145, -20),
            (-150, 35),
            (95, 85),
            (-70, 120),
            (20, -135),
            (155, 70)
        ]

        let position = positions[index]

        return Image(systemName: index.isMultiple(of: 2) ? "sparkle" : "circle.fill")
            .font(.system(size: index.isMultiple(of: 2) ? 13 : 5))
            .foregroundStyle(index.isMultiple(of: 2) ? sparkleColor : accentColor)
            .opacity(sparklesVisible ? 0.85 : 0.15)
            .scaleEffect(sparklesVisible ? 1.15 : 0.7)
            .offset(x: position.0, y: position.1)
            .animation(
                .easeInOut(duration: Double.random(in: 1.4...2.4))
                .repeatForever(autoreverses: true)
                .delay(Double(index) * 0.12),
                value: sparklesVisible
            )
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
        accentColor.opacity(colorScheme == .dark ? 0.18 : 0.12)
    }

    private var accentColor: Color {
        Color(red: 0.78, green: 1.0, blue: 0.0)
    }

    private var sparkleColor: Color {
        Color.purple.opacity(colorScheme == .dark ? 1 : 0.72)
    }

    private var logoShadowColor: Color {
        Color.purple.opacity(colorScheme == .dark ? 0.55 : 0.22)
    }

    private func runIntroAnimation() {
        glowPulse = true

        withAnimation(.easeOut(duration: 0.45).delay(0.1)) {
            textVisible = true
        }

        withAnimation(.spring(response: 0.8, dampingFraction: 0.72).delay(0.28)) {
            logoVisible = true
        }

        withAnimation(.easeInOut(duration: 1.2).delay(0.7)) {
            sparklesVisible = true
        }
    }

    private func onGetStarted() {
        router.showScreen(.fullScreenCover) { _ in
            ConnectAuthView()
                .environment(auth)
                .modelContext(modelContext)
                .interactiveDismissDisabled(true)
        }
    }
}

#Preview {
    RouterView { _ in
        WelcomeView()
            .environment(AuthViewModel())
            .modelContainer(
                for: [WalletAccount.self, NFTItem.self],
                inMemory: true
            )
    }
}
