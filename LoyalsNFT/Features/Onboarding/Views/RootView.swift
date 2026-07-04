//
//  RootView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import SwiftUI
import SwiftData
import SwiftfulRouting

struct RootView: View {
    @Environment(\.modelContext) private var modelContext
    @State private var authViewModel = AuthViewModel()

    var body: some View {
        Group {
            switch authViewModel.phase {
            case .loading:
                SplashLoadingView()

            case .signedOut, .signingIn, .error:
                WelcomeView()

            case .signedIn, .offlineAuthenticated:
                RootTabBarView()
            }
        }
        .environment(authViewModel)
        .task {
            await authViewModel.bootstrap(modelContext: modelContext)
        }
    }
}

#Preview {
    RouterView { _ in
        RootView()
    }
}
