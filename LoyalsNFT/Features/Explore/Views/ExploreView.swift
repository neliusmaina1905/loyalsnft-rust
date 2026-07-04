//
//  ExploreView.swift
//  LoyalsNFT
//
//  Created by Sylus Abel on 21/06/2026.
//

import SwiftUI
import SwiftfulRouting

struct ExploreView: View {
    @Environment(\.router) private var router
    @State private var searchText: String = ""
    @State private var selectedCategory: SearchCategory = .all
    
    let columns: [GridItem] = [
        GridItem(.flexible()),
        GridItem(.flexible())
    ]
    
    var body: some View {
        ZStack {
            ScrollView(.vertical) {
                LazyVStack(pinnedViews: [.sectionHeaders]) {
                    Section {
                        VStack(spacing: Layout.sectionSpacing) {
                            searchSection
                                    .padding(.horizontal, 16)
                            searchedItemsGrid
                        }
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
        }
    }
    
    var header: some View {
        VStack {
            HStack(alignment: .center) {
                HStack {
                    Image("avax")
                        .resizable()
                        .frame(width: 25, height: 25)
                        .scaledToFill()
                    HStack(alignment: .bottom, spacing: 0) {
                        Text("6,894.")
                            .font(.rubik(.headline))
                        
                        Text("48")
                            .font(.rubik(.footnote))
                    }
                }
                
                Spacer()
                
                HStack {
                    Image(systemName: "plus.app.fill")
                        .font(.title2)
                        .foregroundStyle(.gray.opacity(0.9))
                    
                    Image("AppLogo")
                        .resizable()
                        .frame(width: 25, height: 25)
                        .clipShape(Circle())
                        .overlay(
                               Circle()
                                .stroke(Color.accentColor, lineWidth: 1)
                           )
                }
            }
            .padding(.horizontal, 16)
            
            searchCategories
        }
        .padding(.vertical, Layout.screenPadding)
        .background(Color(.systemBackground))
       
    }
    
    var searchSection: some View {
        VStack {
            HStack {
                HStack {
                    Image(systemName: "magnifyingglass")
                        .foregroundStyle(.gray.opacity(0.9))
                        .padding(.leading, 16)
                    
                    TextField(text: $searchText) {
                        Text("Find NFT")
                            .font(.rubik(.body))
                    }
                }
                .frame(height: 48)
                .background(.gray.opacity(0.1))
                .clipShape(RoundedRectangle(cornerRadius: 32))
            }
        }
        .padding(.top, 4)
    }
    
    var searchCategories: some View {
        ScrollView(.horizontal) {
            HStackLayout(spacing: 8) {
                ForEach(SearchCategory.allCases) { category in
                    CategoryItemView(
                        name: category.rawValue,
                        isSelected: selectedCategory == category
                    )
                    .onTapGesture {
                        selectedCategory = category
                    }
                }
            }
            .padding(.leading, 16)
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
    
    var searchedItemsGrid: some View {
        ScrollView {
            LazyVGrid(columns: columns) {
                ForEach(TopCollectionModel.mockCollections()) { item in
                    SearchedNFTItem(name: item.name, description: item.description, imageName: item.imageName) {
                        openNFT(
                            name: item.name,
                            collection: "Explore",
                            imageName: item.imageName,
                            identifier: item.id
                        )
                    }
                }
            }
        }
        .scrollIndicators(.hidden)
    }
}

#Preview {
    RouterView { _ in
        ExploreView()
    }
}
