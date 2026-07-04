//
//  HomeView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 15/06/2026.
//

import SwiftUI
import SwiftfulRouting

struct HomeView: View {
    @Environment(\.router) private var router
    @State private var isNotificationPresented: Bool = false
    private let notifications: [String] = []

    var body: some View {
        ZStack {
            ScrollView(.vertical) {
                LazyVStack(pinnedViews: [.sectionHeaders]) {
                    Section {
                        VStack(spacing: Layout.sectionSpacing) {
                            myNFTs
                            topSellers
                            trendingCollections
                            topCollections
                                .padding(.bottom, Layout.bottomPadding)
                        }
                        .padding(.top, Layout.sectionContentSpacing)
                    } header: {
                        header
                    }
                }
            }
            .scrollIndicators(.hidden)
            .ignoresSafeArea(.container, edges: .bottom)
            .mask {
                GeometryReader { geo in
                    Rectangle()
                        .frame(
                            width: geo.size.width,
                            height: geo.size.height + geo.safeAreaInsets.bottom
                        )
                }
            }
            .safeAreaInset(edge: .bottom) {
                Color.clear.frame(height: 0)
            }
            .sheet(isPresented: $isNotificationPresented) {
                NotificationView(notifications: notifications)
                    .presentationDetents(notifications.isEmpty ? [.medium] : [.large])
            }
        }
    }

    private var header: some View {
        HStack {
            HStack(spacing: 8) {
                Image("AppLogo")
                    .resizable()
                    .frame(width: 45, height: 45)
                    .clipShape(Circle())

                VStack(alignment: .leading, spacing: 2) {
                    Text("0x35d...68b")
                        .font(.rubik(.caption))
                        .foregroundStyle(.secondary)
                        .padding(.leading, 4)
                        .padding(.bottom, 2)

                    HStack(spacing: 4) {
                        Image("avax")
                            .resizable()
                            .frame(width: 16, height: 16)
                            .clipShape(Circle())

                        Text("6,983.78 AVAX")
                            .font(.rubik(.footnote))
                            .bold()
                    }
                }
            }

            Spacer()

            Image(systemName: "bell")
                .font(.title)
                .foregroundStyle(.secondary)
                .onTapGesture {
                    isNotificationPresented.toggle()
                }
        }
        .padding(.vertical, Layout.headerVerticalPadding)
        .padding(.horizontal, Layout.screenPadding)
        .background(Color(.systemBackground))
    }

    private var liveSection: some View {
        sectionContainer(title: "Live Bids") {
            ScrollView(.horizontal) {
                LazyHStack(spacing: Layout.horizontalItemSpacing) {
                    ForEach(LiveBidModel.mockLiveBids()) { bid in
                        LiveBidCard(
                            imageName: bid.image
                        )
                    }
                }
                .padding(.horizontal, Layout.screenPadding)
            }
            .scrollIndicators(.hidden)
        }
    }

    private var topSellers: some View {
        sectionContainer(title: "Top Sellers") {
            ScrollView(.horizontal) {
                HStack(spacing: Layout.horizontalItemSpacing) {
                    ForEach(TopSellerModel.mockSellers()) { topSeller in
                        ProfileBriefCard(
                            title: topSeller.name,
                            imageName: topSeller.imageURL,
                            description: topSeller.shortOwner,
                            isVerified: topSeller.isVerified
                        ) {
                            router.showScreen(.push) { _ in
                                TopSellerView(seller: topSeller)
                            }
                        }
                    }
                }
                .padding(.horizontal, Layout.screenPadding)
            }
            .scrollIndicators(.hidden)
        }
    }

    private var topCollections: some View {
        sectionContainer(title: "Top Collections") {
            VStack(spacing: Layout.collectionRowSpacing) {
                ForEach(Array(OpenSeaCollection.mockTopCollections.enumerated()), id: \.element.id) { index, collection in
                    TopCollection(
                        name: collection.name,
                        itemIndex: index + 1,
                        imageName: collection.imageURL,
                        currency: collection.listingCurrencySymbol,
                        price: collection.floorPrice,
                        isSaved: collection.isVerified
                    ) {
                        openCollection(collection)
                    }
                }
            }
            .padding(.horizontal, Layout.screenPadding)
        }
    }
    
    private var trendingCollections: some View {
        sectionContainer(title: "Trending Collections") {
            TrendingNFTStackView { collection in
                openCollection(collection)
            }
            .padding(.horizontal, Layout.screenPadding)
        }
        
    }

    private func openCollection(_ collection: OpenSeaCollection) {
        router.showScreen(.push) { _ in
            CollectionDetailView(collection: collection)
        }
    }
    
    private func sectionContainer<Content: View>(
        title: String,
        @ViewBuilder content: () -> Content
    ) -> some View {
        VStack(alignment: .leading, spacing: Layout.sectionContentSpacing) {
            Text(title)
                .font(.rubik(.headline))
                .fontWeight(.medium)
                .padding(.horizontal, Layout.screenPadding)

            content()
        }
        .frame(maxWidth: .infinity)
    }
    
    private var myNFTs: some View {
        sectionContainer(title: "My Collections") {
            EmptyView()
        }
    }
}

#Preview {
    RouterView { _ in
        HomeView()
    }
}
