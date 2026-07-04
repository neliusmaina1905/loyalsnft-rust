//
//  SplashLoadingView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import SwiftUI

struct SplashLoadingView: View {
    @Environment(\.colorScheme) private var colorScheme
    
    var body: some View {
        ZStack {
            LinearGradient(
                colors: backgroundColors,
                startPoint: .top,
                endPoint: .bottom
            )
            .ignoresSafeArea()

            VStack(spacing: 18) {
                LottieAnimation()

                ProgressView()
                    .tint(.white)

                Text("Preparing your gallery")
                    .font(.rubik(.footnote))
                    .fontWeight(.medium)
                    .foregroundStyle(.gray.opacity(0.6))
            }
        }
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
}

#Preview {
    SplashLoadingView()
}
