//
//  RootTabBarView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import SwiftUI
import SwiftData

struct RootTabBarView: View {
    @State private var selectedTab: TabViewItem = .home

    var body: some View {
        TabView(selection: $selectedTab) {
            HomeView()
                .tabItem {
                    tabLabel(for: .home)
                }
                .tag(TabViewItem.home)

            ExploreView()
                .tabItem {
                    tabLabel(for: .explore)
                }
                .tag(TabViewItem.explore)
            
            BuyView()
                .tabItem {
                    tabLabel(for: .get)
                }
                .tag(TabViewItem.get)

            GalleryHomeView()
                .tabItem {
                    tabLabel(for: .gallery)
                }
                .tag(TabViewItem.gallery)

            ProfileView()
                .tabItem {
                    tabLabel(for: .profile)
                }
                .tag(TabViewItem.profile)
        }
        .tint(.accentColor)
    }

    @ViewBuilder
    private func tabLabel(for item: TabViewItem) -> some View {
        Label(
            item.title,
            systemImage: selectedTab == item ? item.selectedSystemImageName : item.systemImageName
        )
    }
}

#Preview {
    RootTabBarView()
        .modelContainer(for: [WalletAccount.self, NFTItem.self], inMemory: true)
}
