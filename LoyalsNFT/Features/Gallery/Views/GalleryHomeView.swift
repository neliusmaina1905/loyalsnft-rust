//
//  GalleryHomeView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 14/06/2026.
//

import SwiftUI
import SwiftData
import SwiftfulUI
import SwiftfulRouting

struct GalleryHomeView: View {
    @Environment(\.router) private var router
    @Environment(AuthViewModel.self) private var auth: AuthViewModel?
    
    @Query(sort: \WalletAccount.lastSeenAt, order: .reverse)
    private var wallets: [WalletAccount]

    @Query(sort: \NFTItem.cachedAt, order: .reverse)
    private var nfts: [NFTItem]
    
    let columns: [GridItem] = [
        GridItem(.flexible()),
        GridItem(.flexible())
    ]

    var body: some View {
        GalleryView {
            StretchyHeaderView()
        } collapsedHeader: { isVisible in
            collapsedHeader(isVisible: isVisible)
        } content: {
            VStack {
                profileStats
                personalCollection
            }
            .padding(.horizontal)
        }
        .navigationBarBackButtonHidden(true)
    }
    
    private func collapsedHeader(isVisible: Bool) -> some View {
        ZStack {
            Text("Sylus A.")
                .font(.headline)
                .padding(.vertical, 20)
                .frame(maxWidth: .infinity)
                .background(.thinMaterial)
                .offset(y: isVisible ? 0 : -40)
                .opacity(isVisible ? 1 : 0)
            
            Image(systemName: "info.circle")
                .foregroundStyle(isVisible ? .accent : .white)
                .font(.title3)
                .padding(10)
                .background(isVisible ? .clear : .gray.opacity(0.7))
                .clipShape(Circle())
                .onTapGesture {
                }
                .padding(.leading, 16)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
    }
    
    private var profileStats: some View {
        HStack(spacing: 12) {
            VStack (spacing: 4){
                Text("17")
                    .font(.rubik(.headline))
                    .lineLimit(1)
                Text("Items")
                    .font(.rubik(.subheadline))
                    .foregroundStyle(.gray.opacity(0.9))
            }
            
            Spacer()
            Rectangle()
                .fill(.gray.opacity(0.3))
                .frame(maxHeight: .infinity)
                .frame(width: 0.9)
            Spacer()
            
            VStack (spacing: 4){
                Text("$17.46")
                    .font(.rubik(.headline))
                    .lineLimit(1)
                Text("Value")
                    .font(.rubik(.subheadline))
                    .foregroundStyle(.gray.opacity(0.9))
            }
            Spacer()
            Rectangle()
                .fill(.gray.opacity(0.3))
                .frame(maxHeight: .infinity)
                .frame(width: 0.9)
            Spacer()
            
            VStack (spacing: 4){
                Text("175")
                    .font(.rubik(.headline))
                    .lineLimit(1)
                Text("AVAX")
                    .font(.rubik(.subheadline))
                    .foregroundStyle(.gray.opacity(0.9))
            }
            Spacer()
            Rectangle()
                .fill(.gray.opacity(0.3))
                .frame(maxHeight: .infinity)
                .frame(width: 0.9)
            Spacer()
            VStack (spacing: 4) {
                Text("0.175")
                    .font(.rubik(.headline))
                    .lineLimit(1)
                Text("ETH")
                    .font(.rubik(.subheadline))
                    .foregroundStyle(.gray.opacity(0.9))
            }
        }
    }
    
    private func openNFT(name: String, collection: String, imageName: String, identifier: String) {
        router.showScreen(.push) { _ in
            NFTDetailView(
                nft: OpenSeaNFT.mockNFT(
                    identifier: identifier,
                    name: name,
                    collection: collection,
                    imageName: imageName
                )
            )
        }
    }
    
    private var personalCollection: some View {
        ScrollView {
            Text("My Gallery")
                .font(.rubik(.title3))
                .padding(.bottom, 8)
                .frame(maxWidth: .infinity, alignment: .leading)
            
            LazyVGrid(columns: columns) {
                ForEach(TopCollectionModel.mockCollections()) { item in
                    SearchedNFTItem(name: item.name, description: item.description, imageName: item.imageName) {
                        openNFT(
                            name: item.name,
                            collection: "My Gallery",
                            imageName: item.imageName,
                            identifier: item.id
                        )
                    }
                }
            }
        }
        .padding(.vertical)
        .scrollIndicators(.hidden)
        .transition(
            .asymmetric(
                insertion: .move(edge: .trailing).combined(with: .opacity),
                removal: .move(edge: .trailing).combined(with: .opacity)
            )
        )
    }

}

#Preview {
    RouterView { _ in
        GalleryHomeView()
            .modelContainer(for: [WalletAccount.self, NFTItem.self], inMemory: true)
    }
}
